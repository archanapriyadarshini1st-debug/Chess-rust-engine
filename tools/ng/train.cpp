// NG trainer (Agent NG): (KB*768 -> H)x2 -> 8 output buckets, SCReLU. Native CPU SIMD, OpenMP.
// Factorised input: the forward pass uses C[b] = W[b] + F; grad F = sum_b grad C[b] (exact, free).
// Data: 28-byte records of tools/nnue (occ u64 | 32 nibbles | stm u8 | score_stm i16 | wdl u8).
// Loss: (sigmoid(out) - sigmoid(cp/400))^2.  Usage: train out.nnue H KB minutes files...
#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <omp.h>
#include <random>
#include <vector>

#pragma pack(push, 1)
struct Rec { uint64_t occ; uint8_t pcs[16]; uint8_t stm; int16_t score; uint8_t wdl; };
#pragma pack(pop)
static_assert(sizeof(Rec) == 28, "record size");

static const int OB = 8;
static int H, KB;

// Must match src/nnue.rs: king square after vertical flip and horizontal mirror.
static int king_bucket(int ksq) {
    if (KB == 1) return 0;
    int r = ksq >> 3, f = ksq & 7;
    if (r == 0) return f < 2 ? 0 : 1;
    if (r == 1) return 2;
    return 3;
}

struct Sample { int n; int us[32], th[32]; int bucket; float target; };

static void decode(const Rec& r, Sample& s) {
    int sq[32], pc[32], n = 0, king[2] = {0, 0};
    uint64_t occ = r.occ;
    while (occ && n < 32) {
        int q = __builtin_ctzll(occ); occ &= occ - 1;
        int p = (r.pcs[n >> 1] >> ((n & 1) * 4)) & 15;
        sq[n] = q; pc[n] = p;
        if (p % 6 == 5) king[p / 6] = q;
        n++;
    }
    for (int side = 0; side < 2; side++) {
        int persp = side == 0 ? r.stm : 1 - r.stm;
        int flip = 56 * persp;
        int k = king[persp] ^ flip;
        if ((k & 7) >= 4) { flip ^= 7; k ^= 7; }
        int base = king_bucket(k) * 768;
        int* out = side == 0 ? s.us : s.th;
        for (int i = 0; i < n; i++) {
            int c = pc[i] / 6, t = pc[i] % 6;
            out[i] = base + ((c != persp) * 6 + t) * 64 + (sq[i] ^ flip);
        }
    }
    s.n = n;
    s.bucket = std::min(std::max(n - 2, 0) / 4, OB - 1);
    s.target = 1.f / (1.f + std::exp(-(float)r.score / 400.f));
}

static uint64_t rhash(const Rec& r) {
    uint64_t a, b; memcpy(&a, r.pcs, 8); memcpy(&b, r.pcs + 8, 8);
    uint64_t h = r.occ * 0x9E3779B97F4A7C15ULL ^ a * 0xC2B2AE3D27D4EB4FULL ^ b * 0x165667B19E3779F9ULL ^ r.stm * 0x27D4EB2F165667C5ULL;
    h ^= h >> 31; h *= 0xBF58476D1CE4E5B9ULL; h ^= h >> 29; return h;
}

// Parameter vector layout: C/W rows | ft_b | out_w | out_b | F
struct Layout { size_t ftw, ftb, outw, outb, fac, total; };

static float forward_backward(const float* __restrict C, const float* __restrict P, const Layout& L,
                              const Sample& s, float* __restrict G, float* __restrict buf) {
    float *au = buf, *at = buf + H, *du = buf + 2 * H, *dt = buf + 3 * H;
    const float* bias = P + L.ftb;
#pragma omp simd
    for (int i = 0; i < H; i++) { au[i] = bias[i]; at[i] = bias[i]; }
    for (int k = 0; k < s.n; k++) {
        const float* ru = C + (size_t)s.us[k] * H;
        const float* rt = C + (size_t)s.th[k] * H;
#pragma omp simd
        for (int i = 0; i < H; i++) { au[i] += ru[i]; at[i] += rt[i]; }
    }
    const float* wu = P + L.outw + (size_t)s.bucket * 2 * H;
    const float* wt = wu + H;
    float out = P[L.outb + s.bucket];
#pragma omp simd reduction(+ : out)
    for (int i = 0; i < H; i++) {
        float cu = std::min(std::max(au[i], 0.f), 1.f), ct = std::min(std::max(at[i], 0.f), 1.f);
        out += wu[i] * cu * cu + wt[i] * ct * ct;
    }
    float p = 1.f / (1.f + std::exp(-out));
    float err = p - s.target;
    if (!G) return err * err;
    float d = 2.f * err * p * (1.f - p);
    float* gwu = G + L.outw + (size_t)s.bucket * 2 * H;
    float* gwt = gwu + H;
    float* gb = G + L.ftb;
#pragma omp simd
    for (int i = 0; i < H; i++) {
        float cu = std::min(std::max(au[i], 0.f), 1.f), ct = std::min(std::max(at[i], 0.f), 1.f);
        gwu[i] += d * cu * cu;
        gwt[i] += d * ct * ct;
        du[i] = (au[i] > 0.f && au[i] < 1.f) ? d * wu[i] * 2.f * au[i] : 0.f;
        dt[i] = (at[i] > 0.f && at[i] < 1.f) ? d * wt[i] * 2.f * at[i] : 0.f;
        gb[i] += du[i] + dt[i];
    }
    G[L.outb + s.bucket] += d;
    for (int k = 0; k < s.n; k++) {
        float* gu = G + (size_t)s.us[k] * H;
#pragma omp simd
        for (int i = 0; i < H; i++) gu[i] += du[i];
        float* gt = G + (size_t)s.th[k] * H;
#pragma omp simd
        for (int i = 0; i < H; i++) gt[i] += dt[i];
    }
    return err * err;
}

int main(int argc, char** argv) {
    if (argc < 6) { fprintf(stderr, "usage: train out H KB minutes files...\n"); return 2; }
    const char* outpath = argv[1];
    H = atoi(argv[2]); KB = atoi(argv[3]);
    double minutes = atof(argv[4]);
    size_t total_recs = 0;
    for (int i = 5; i < argc; i++) {
        FILE* f = fopen(argv[i], "rb"); if (!f) { perror(argv[i]); return 1; }
        fseek(f, 0, SEEK_END); total_recs += ftell(f) / sizeof(Rec); fclose(f);
    }
    std::vector<Rec> train, val;
    train.reserve(total_recs);
    for (int i = 5; i < argc; i++) {
        FILE* f = fopen(argv[i], "rb");
        std::vector<Rec> buf(1 << 16);
        size_t got;
        while ((got = fread(buf.data(), sizeof(Rec), buf.size(), f)) > 0)
            for (size_t k = 0; k < got; k++) {
                if (rhash(buf[k]) % 128 == 0 && val.size() < 400000) val.push_back(buf[k]);
                else if (rhash(buf[k]) % 128 != 0) train.push_back(buf[k]);
            }
        fclose(f);
    }
    std::mt19937_64 rng(1);
    for (size_t i = train.size(); i > 1; i--) std::swap(train[i - 1], train[rng() % i]);
    printf("train=%zu val=%zu H=%d KB=%d threads=%d\n", train.size(), val.size(), H, KB, omp_get_max_threads());
    fflush(stdout);
    if (train.size() < 100000 || val.size() < 500) { fprintf(stderr, "not enough data\n"); return 1; }

    Layout L;
    size_t rows = (size_t)KB * 768;
    L.ftw = 0; L.ftb = rows * H; L.outw = L.ftb + H; L.outb = L.outw + (size_t)OB * 2 * H;
    L.fac = L.outb + OB; L.total = L.fac + (size_t)768 * H;
    std::vector<float> P(L.total, 0.f), M(L.total, 0.f), V(L.total, 0.f), C(rows * H);
    std::normal_distribution<float> nf(0.f, 0.08f), no(0.f, 0.05f);
    for (size_t i = 0; i < (size_t)768 * H; i++) P[L.fac + i] = nf(rng);
    for (size_t i = 0; i < (size_t)OB * 2 * H; i++) P[L.outw + i] = no(rng);

    auto compose = [&]() {
#pragma omp parallel for schedule(static)
        for (size_t r = 0; r < rows; r++) {
            const float* w = &P[r * H]; const float* fac = &P[L.fac + (r % 768) * H]; float* c = &C[r * H];
            for (int i = 0; i < H; i++) c[i] = w[i] + fac[i];
        }
    };
    int nt = omp_get_max_threads();
    std::vector<std::vector<float>> grads(nt, std::vector<float>(L.total, 0.f));

    auto export_net = [&]() {
        compose();
        FILE* f = fopen(outpath, "wb");
        uint32_t hdr[4] = {2, (uint32_t)H, (uint32_t)OB, (uint32_t)KB};
        fwrite("CRN2", 1, 4, f); fwrite(hdr, 4, 4, f);
        auto q = [&](const float* a, size_t n, float s, float lim) {
            std::vector<int16_t> o(n);
            for (size_t i = 0; i < n; i++) o[i] = (int16_t)std::lround(std::min(std::max(a[i] * s, -lim), lim));
            fwrite(o.data(), 2, n, f);
        };
        q(C.data(), rows * H, 255.f, 505.f);
        q(&P[L.ftb], H, 255.f, 505.f);
        q(&P[L.outw], (size_t)OB * 2 * H, 64.f, 127.f);
        for (int b = 0; b < OB; b++) { int32_t v = (int32_t)std::lround(P[L.outb + b] * 255.f * 64.f); fwrite(&v, 4, 1, f); }
        fclose(f);
    };
    auto validate = [&]() {
        compose();
        double sum = 0;
#pragma omp parallel reduction(+ : sum)
        {
            std::vector<float> buf(4 * H); Sample s;
#pragma omp for
            for (size_t i = 0; i < val.size(); i++) { decode(val[i], s); sum += forward_backward(C.data(), P.data(), L, s, nullptr, buf.data()); }
        }
        return sum / val.size();
    };

    const size_t BATCH = 16384;
    const float LR = 1.5e-3f, B1 = 0.9f, B2 = 0.999f;
    auto t0 = std::chrono::steady_clock::now();
    auto elapsed = [&]() { return std::chrono::duration<double>(std::chrono::steady_clock::now() - t0).count(); };
    double budget = minutes * 60, last_report = 0, best = 1e9, run = 0, b1t = 1, b2t = 1;
    size_t pos = 0, steps = 0, run_n = 0;
    while (true) {
        double frac = elapsed() / budget;
        if (frac >= 1.0) break;
        float lr = LR * (0.5f * (1.f + std::cos(3.14159265f * (float)frac)) * 0.98f + 0.02f);
        if (steps < 200) lr *= (steps + 1) / 200.f;
        compose();
        if (pos + BATCH > train.size()) pos = 0;
        double loss = 0;
#pragma omp parallel reduction(+ : loss)
        {
            int t = omp_get_thread_num();
            float* G = grads[t].data();
            std::vector<float> buf(4 * H); Sample s, nx;
#pragma omp for schedule(static)
            for (size_t i = 0; i < BATCH; i++) {
                decode(train[pos + i], s);
                loss += forward_backward(C.data(), P.data(), L, s, G, buf.data());
            }
        }
        pos += BATCH; steps++;
        run += loss / BATCH; run_n++;
        b1t *= B1; b2t *= B2;
        float c1 = (float)(1.0 / (1.0 - b1t)), c2 = (float)(1.0 / (1.0 - b2t));
        // Reduce thread gradients into grads[0].
#pragma omp parallel for schedule(static)
        for (size_t i = 0; i < L.total; i++)
            for (int t = 1; t < nt; t++) { grads[0][i] += grads[t][i]; grads[t][i] = 0.f; }
        float* G = grads[0].data();
        // Factor gradient = sum over king buckets of composed-row gradients.
#pragma omp parallel for schedule(static)
        for (size_t r = 0; r < 768; r++)
            for (int b = 0; b < KB; b++) {
                const float* g = G + (b * 768 + r) * H; float* gf = G + L.fac + r * H;
                for (int i = 0; i < H; i++) gf[i] += g[i];
            }
        float inv = 1.f / BATCH;
#pragma omp parallel for simd schedule(static)
        for (size_t i = 0; i < L.total; i++) {
            float g = G[i] * inv; G[i] = 0.f;
            M[i] = B1 * M[i] + (1 - B1) * g;
            V[i] = B2 * V[i] + (1 - B2) * g * g;
            P[i] -= lr * (M[i] * c1) / (std::sqrt(V[i] * c2) + 1e-8f);
        }
        // Keep composed input weights, bias and output weights inside the quantisation range.
#pragma omp parallel for schedule(static)
        for (size_t r = 0; r < rows; r++) {
            float* w = &P[r * H]; const float* fac = &P[L.fac + (r % 768) * H];
            for (int i = 0; i < H; i++) w[i] = std::min(std::max(w[i] + fac[i], -1.98f), 1.98f) - fac[i];
        }
        for (size_t i = L.ftb; i < L.outb; i++) P[i] = std::min(std::max(P[i], -1.98f), 1.98f);
        double now = elapsed();
        if (now - last_report > 90 || steps == 100) {
            last_report = now;
            double v = validate();
            printf("== t=%.1fm samples=%.0fM epochs=%.2f train=%.5f val=%.5f\n", now / 60, steps * BATCH / 1e6,
                   (double)steps * BATCH / train.size(), run / run_n, v);
            fflush(stdout);
            run = 0; run_n = 0;
            if (v < best) { best = v; export_net(); }
        }
    }
    double v = validate();
    if (v < best) { best = v; export_net(); }
    printf("== final val=%.5f best=%.5f samples=%.0fM\n", v, best, steps * BATCH / 1e6);
    return 0;
}

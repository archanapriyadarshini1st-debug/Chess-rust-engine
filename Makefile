# OpenBench / native build. `make EXE=chess-rust-engine-<hash>` is what
# OpenBench invokes; see https://github.com/AndyGrant/OpenBench/wiki
ifndef EXE
	EXE := chess-rust-engine
endif

RUSTFLAGS_NATIVE := -C target-cpu=native

.PHONY: all native openbench release debug test perft clean

all: native

native:
	RUSTFLAGS="$(RUSTFLAGS_NATIVE)" cargo rustc --release --bin chess-rust-engine -- --emit link=$(EXE)

openbench:
	cargo rustc --release --bin chess-rust-engine -- -C target-cpu=native --emit link=$(EXE)

release:
	cargo build --release

debug:
	cargo build

test:
	cargo test --release

perft:
	cargo run --release -- perft 6

bench:
	cargo run --release -- bench 10

clean:
	cargo clean
	rm -f $(EXE) $(EXE).exe

# Profile-guided build: instrument, run bench, rebuild with the profile.
# Needs `rustup component add llvm-tools-preview`. Node counts are unchanged.
PROFDATA = $(shell find $$(rustc --print sysroot) -name llvm-profdata | head -1)
.PHONY: pgo
pgo:
	rm -rf target/pgo-data
	RUSTFLAGS="$(RUSTFLAGS_NATIVE) -Cprofile-generate=$(CURDIR)/target/pgo-data" cargo build --release --target-dir target/pgo-gen
	./target/pgo-gen/release/chess-rust-engine bench 12
	$(PROFDATA) merge -o target/pgo.profdata target/pgo-data
	RUSTFLAGS="$(RUSTFLAGS_NATIVE) -Cprofile-use=$(CURDIR)/target/pgo.profdata" cargo build --release --target-dir target/pgo-use
	cp target/pgo-use/release/chess-rust-engine $(EXE)

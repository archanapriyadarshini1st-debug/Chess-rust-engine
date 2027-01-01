import sys
p='src/search.rs'; s=open(p).read()
def sub(a,b,c=1):
    global s
    assert s.count(a)==c,(a,s.count(a)); s=s.replace(a,b)
n=sys.argv[1]
if n=='badcap':
    sub("""                r = r.clamp(0, new_depth - 1);
            }""","""                r = r.clamp(0, new_depth - 1);
            } else if is_bad_capture(order) && depth >= 3 && legal >= 2 {
                // A capture that loses material is a late move in all but name.
                r = (1 + (!is_pv) as i32 + cut_node as i32 - gives_check as i32).clamp(0, new_depth - 1);
            }""")
elif n=='deeper':
    sub("""            if r > 0 && score > alpha {
                score = -search(&np, td, -alpha - 1, -alpha, new_depth, ply + 1, false, !cut_node, Move::NONE);
            }""","""            if r > 0 && score > alpha {
                // Re-search a ply deeper when the reduced result is far above the
                // best score, a ply shallower when it only barely beats it.
                let d = new_depth + (score > best + 60) as i32 - (score < best + 8) as i32;
                if d > new_depth - r {
                    score = -search(&np, td, -alpha - 1, -alpha, d, ply + 1, false, !cut_node, Move::NONE);
                }
            }""")
elif n=='matscale':
    sub("""    let raw = td.eval_cache.get_or_insert_with(pos.hash, || evaluate(pos));""","""    let raw = td.eval_cache.get_or_insert_with(pos.hash, || material_scaled(pos, evaluate(pos)));""")
    sub("""fn update_corr(""","""/// Trust the network's advantage less as pieces leave the board.
#[inline]
fn material_scaled(pos: &Position, v: i32) -> i32 {
    let p = &pos.pieces;
    let npm = 450 * (p[1] | p[2]).count_ones() as i32 + 650 * p[3].count_ones() as i32 + 1250 * p[4].count_ones() as i32;
    v * (17000 + npm) / 22000
}

fn update_corr(""")
elif n=='singular':
    sub("""        if s < rbeta {
            se_ext = 1;
        } else if !is_pv && s >= beta {
            return s;
        }""","""        if s < rbeta {
            // Far below the singular bound: extend two plies, but never let a
            // line grow past twice the nominal depth.
            se_ext = if !is_pv && s < rbeta - 20 && ply < 2 * td.root_depth { 2 } else { 1 };
        } else if !is_pv && s >= beta {
            return s;
        } else if tt_score >= beta || cut_node {
            se_ext = -1;
        }""")
elif n=='failfirm':
    sub("""        return eval;
    }

    // Null move pruning""","""        return (eval + beta) / 2;
    }

    // Null move pruning""")
    sub("""        if stand >= beta {
            return stand;
        }""","""        if stand >= beta {
            return if stand < MATE_IN_MAX_LOCAL { (stand + beta) / 2 } else { stand };
        }""")
    sub("""    // learn the eval error""","""    // A fail-high from a shallow search is noisy: pull it toward beta.
    if bound == BOUND_LOWER && best.abs() < MATE_IN_MAX_LOCAL && beta.abs() < MATE_IN_MAX_LOCAL {
        best = (best * depth + beta) / (depth + 1);
    }

    // learn the eval error""")
elif n=='lmrorder':
    sub("""                r -= mv_hist / params::lmr_hist_div();""","""                r -= mv_hist / params::lmr_hist_div();
                // Killers and the counter move earned their place; quiets are
                // less likely to matter when the hash move is a capture.
                r -= (order >= 800_000 && order <= 900_000) as i32;
                r += tt_move.is_capture() as i32;""")
open(p,'w').write(s)

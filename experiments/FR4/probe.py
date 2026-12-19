"""Run from repo root with python-chess (chess 1.11.2), passing UCI binary path."""
import json, sys, chess, chess.engine as uci

# First sole legal reply per seeded random game; no engine-based filtering.
import random
rng = random.Random(415)
forced = []
while len(forced)<5:
    b=chess.Board()
    for ply in range(80):
        moves=list(b.legal_moves)
        if len(moves)==1:
            forced.append(b.copy())
            break
        if not moves: break
        b.push(rng.choice(moves))
for fen in ['7k/8/5K2/6Q1/8/8/8/8 b - - 0 1','7k/8/5K1R/8/8/8/8/8 b - - 0 1', '7k/8/5K2/8/8/8/8/6R1 b - - 0 1']:
    b = chess.Board(fen)
    if b.is_valid() and b.legal_moves.count() == 1: forced.extend([b,b.mirror()])
assert len(forced) == 11
clock = uci.Limit(white_clock=10, black_clock=10, white_inc=.1, black_inc=.1)
engine = uci.SimpleEngine.popen_uci(sys.argv[1])
try:
    engine.configure({'Hash':16})
    def run(board, limit, mode):
        r = engine.play(board, limit, game=object(), info=uci.INFO_ALL)
        assert r.move in board.legal_moves
        if not r.info.get("score"):
            print(json.dumps(dict(mode="book",move=r.move.uci())))
            return
        print(json.dumps(dict(mode=mode,fen=board.fen(),move=r.move.uci(),score=str(r.info['score'].relative),depth=r.info['depth'],nodes=r.info['nodes'],ms=round(1000*r.info['time']))))
    for b in forced + [chess.Board(),chess.Board(open("tools/openings.epd").readline().strip()+" 0 1")]: run(b,clock,'clock')
    for b in forced + [chess.Board(s.strip()+' 0 1') for s in open('tools/openings.epd').readlines()[:20]]: run(b,uci.Limit(nodes=100000),'nodes')
    b = chess.Board('7k/8/5K2/6Q1/8/8/8/8 w - - 1 2')
    for m in 'f6f7 h8h7 f7f6'.split(): b.push_uci(m)
    run(b,uci.Limit(depth=6),'RH5')
finally: engine.quit()

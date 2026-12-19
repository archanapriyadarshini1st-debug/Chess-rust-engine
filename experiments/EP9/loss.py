import chess,chess.engine,chess.pgn,json
from pathlib import Path
g=chess.pgn.read_game(open('ladder-0-ep9-0.pgn'));b=g.board()
for i,m in enumerate(g.mainline_moves()):
 if i==63:break
 b.push(m)
print(b.fen(),b.san(m),b.san(chess.Move.from_uci('f4f6')),flush=True)
for name in ['g4','ep9']:
 with chess.engine.SimpleEngine.popen_uci('../'+name) as e:
  for n in [200000,1000000,5000000]:
   r=e.play(b,chess.engine.Limit(nodes=n),game=object(),info=chess.engine.INFO_ALL);print(name,n,r.move,r.info['score'],r.info['depth'],r.info['nodes'],flush=True)

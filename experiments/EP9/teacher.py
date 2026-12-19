import chess,chess.engine,chess.pgn,json
from pathlib import Path
book=Path('../engine/tools/openings_book.epd').read_text().splitlines()
x,y=[[json.loads(l) for l in open(a+'.ndjson')] for a in ['g4','ep9']]
with chess.engine.SimpleEngine.popen_uci('../stockfish/stockfish-linux-x86-64-universal') as sf,open('teacher.ndjson','w') as out:
 sf.configure({'Skill Level':20,'UCI_LimitStrength':False,'Threads':1,'Hash':16})
 def analyze(b,moves,tag):
  def pack(r):return dict(cp=r['score'].pov(b.turn).score(),mate=r['score'].pov(b.turn).mate(),pv=[m.uci() for m in r['pv']],depth=r['depth'],nodes=r['nodes'])
  pvs=[pack(r) for r in sf.analyse(b,chess.engine.Limit(nodes=3000000),multipv=3,game=object())]
  forced=[pack(sf.analyse(b,chess.engine.Limit(nodes=1500000),root_moves=[chess.Move.from_uci(m)],game=object())) for m in moves]
  print(json.dumps(dict(id=tag,fen=b.fen(),start=b.root().fen(),moves=[m.uci() for m in b.move_stack],perspective='white' if b.turn else 'black',candidates=pvs,forced=forced)),file=out,flush=True)
 for a,c in zip(x,y):
  if a[1]!=c[1]:analyze(chess.Board(book[a[0]]+' 0 1'),[a[1],c[1]],'book-'+str(a[0]))
 g=chess.pgn.read_game(open('ladder-0-ep9-0.pgn'));b=g.board()
 for i,m in enumerate(g.mainline_moves()):
  if i in [49,51,53,55,57,59,61,63]:analyze(b,[m.uci()],'ladder-0-ep9-0-ply-'+str(i))
  b.push(m)

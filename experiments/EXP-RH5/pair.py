import pathlib,json,chess,chess.engine as u
out=pathlib.Path(__file__).parent
x=json.loads((out/'heldout.jsonl').read_text().splitlines()[0]); b=chess.Board(x['initial'])
for m in x['moves']:b.push_uci(m)
with u.SimpleEngine.popen_uci('/tmp/sf/stockfish-linux-x86-64-universal') as e:
 e.configure({'Threads':1,'Hash':64,'Skill Level':20,'UCI_LimitStrength':False})
 r=e.analyse(b,u.Limit(nodes=12000000),multipv=2,root_moves=[chess.Move.from_uci(s) for s in ['g5g3','e3e2']]);
 print(b.fen())
 for v in r:print(v['score'],v['nodes'],v['depth'],b.variation_san(v['pv']))

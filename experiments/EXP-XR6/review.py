import chess,chess.pgn,chess.engine as ce,json,pathlib
out=pathlib.Path(__file__).resolve().parent
f=open(out/'games.pgn');chess.pgn.read_game(f);g=chess.pgn.read_game(f)
nodes=list(g.mainline());i=min(range(2,len(nodes)-1,2),key=lambda i:nodes[i+1].eval().white().score(mate_score=10000)-nodes[i-1].eval().white().score(mate_score=10000));root=nodes[i].parent.board();print('Review',i,root.fen(),nodes[i].move,flush=True)
t=ce.SimpleEngine.popen_uci('/tmp/sf/stockfish/stockfish-linux-x86-64-universal');t.configure({'Hash':16,'Threads':1,'UCI_LimitStrength':False,'Skill Level':20});data=[]
for j,b in enumerate([root]+[chess.Board(open('tools/openings.epd').read().splitlines()[k]) for k in [11,14,19]]):
 r={'fen':b.fen(),'start':b.root().fen(),'moves':[m.uci() for m in b.move_stack]}
 if not j:r['played']=nodes[i].move.uci()
 for name in ['base','xr6']:
  e=ce.SimpleEngine.popen_uci('/tmp/'+name);a=e.analyse(b,ce.Limit(nodes=1000000));r[name]=[a['pv'][0].uci(),a['score'].relative.score(mate_score=100000),a['depth'],a['nodes']];e.quit()
 def probe(moves=None):
  lines=t.analyse(b,ce.Limit(nodes=3000000),multipv=3 if moves is None else len(moves),root_moves=moves,game=object());return [dict(score=str(a['score'].relative),depth=a['depth'],nodes=a['nodes'],pv=[m.uci() for m in a['pv']]) for a in lines]
 r['sf']=probe();r['restricted']=probe([chess.Move.from_uci(m) for m in (['g4d1','g4h4'] if j==1 else ['h3h4','g1f3'] if j==2 else ['d2d4','b1c3'] if j==3 else list(dict.fromkeys([r['played'],r['sf'][0]['pv'][0]])))])
 print(j,r['base'],r['xr6'],[(a['pv'][0],a['score']) for a in r['restricted']],flush=True);data.append(r);(out/'review.json').write_text(json.dumps(data,indent=2))
t.quit()

import chess,chess.engine as u, pathlib,json
out=pathlib.Path(__file__).parent
book=pathlib.Path('tools/openings_book.epd').read_text().splitlines()[:32]
engines=[u.SimpleEngine.popen_uci(p) for p in ['/tmp/base','/tmp/rh5','/tmp/sf/stockfish-linux-x86-64-universal']]
for e in engines:e.configure({'Threads':1,'Hash':16})
engines[2].configure({'UCI_LimitStrength':False,'Skill Level':20})
def analyse(i,b,**kwargs):
    info=engines[i].analyse(b,u.Limit(nodes=200000 if i<2 else 3000000),game=object(),**kwargs)
    def report(r):return {'pv':[m.uci() for m in r['pv']],'scoreSTM':str(r['score'].relative),'depth':r['depth'],'nodes':r['nodes']}
    return list(map(report,info)) if isinstance(info,list) else report(info)
with (out/'fixed.jsonl').open('w') as f:
 for n,fen in enumerate(book):
    b=chess.Board(fen+' 0 1'); rows=[analyse(i,b) for i in range(2)]; moves=[chess.Move.from_uci(r['pv'][0]) for r in rows]; diff=moves[0]!=moves[1]
    if diff: rows.append(analyse(2,b,root_moves=moves,multipv=2))
    print(json.dumps([n,b.fen(),*rows]),file=f,flush=True)
for e in engines:e.quit()

"""Run from repository root with paths to G4, FR4 and verified SF19, respectively."""
import sys,json,hashlib,chess.pgn,chess.engine as uci
with open('max.pgn') as f: game=chess.pgn.read_game(f)
b=game.board()
moves=list(game.mainline_moves())
for m in moves[:24]: b.push(m)
played=moves[24]
for name,path in zip(['G4','FR4','SF19'],sys.argv[1:]):
    e=uci.SimpleEngine.popen_uci(path)
    try:
        opts={'Threads':1,'Hash':16}
        if name=='SF19':opts['UCI_LimitStrength']=False
        e.configure(opts)
        for nodes,k,restrict in ([(12000000,3,False),(4000000,1,True)] if name=='SF19' else [(250000,1,False),(2000000,1,False)]):
            info=e.analyse(b,uci.Limit(nodes=nodes),game=object(),multipv=k if k>1 else None,root_moves=[played] if restrict else None)
            out=dict(split='diagnostic-only',source='FR4/max.pgn#1',start=game.headers['FEN'],history=[m.uci() for m in moves[:24]],fen=b.fen(),perspective='white to move',played=played.uci(),engine=name,version=e.id['name'],sha256=hashlib.sha256(open(path,'rb').read()).hexdigest(),options=opts,budget=nodes,restricted=restrict,lines=[])
            for x in (info if k>1 else [info]):
                score=x['score'].white()
                out['lines'].append(dict(cp=score.score(),mate=score.mate(),depth=x['depth'],nodes=x['nodes'],pv=[m.uci() for m in x['pv']]))
            print(json.dumps(out),flush=True)
    finally:e.quit()

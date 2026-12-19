"""Pass G4 path and SF19 path. Keep all rows diagnostic-only."""
import sys, json, chess, chess.engine as uci
with open('experiments/FR4/diagnostic.jsonl') as f: src=json.loads(next(f))
b=chess.Board(src['start'])
for m in src['history']: b.push_uci(m)
assert b.fen()==src['fen']
for evaluator in ['NNUE','HCE','SF19']:
    sf=evaluator=='SF19'
    e=uci.SimpleEngine.popen_uci(sys.argv[2 if sf else 1])
    try:
        e.configure({'Threads':1,'Hash':16,**({'UCI_LimitStrength':False} if sf else {'UseNNUE':evaluator=='NNUE'})})
        for target in (['h2h3','c2b3'] if sf else [None]):
            x=e.analyse(b,uci.Limit(nodes=10000000),game=object(),root_moves=[chess.Move.from_uci(target)] if target else None)
            print(json.dumps(dict(source='diagnostic.jsonl#1',evaluator=evaluator,forced=target,cp_white=x['score'].white().score(),depth=x['depth'],nodes=x['nodes'],pv=[m.uci() for m in x['pv']])),flush=True)
    finally:e.quit()

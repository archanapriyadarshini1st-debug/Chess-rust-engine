import chess,chess.engine as u,chess.pgn,json,pathlib,re,hashlib
out=pathlib.Path(__file__).parent
sf=pathlib.Path('/tmp/sf/stockfish-linux-x86-64-universal');sha=hashlib.sha256(sf.read_bytes()).hexdigest()
assert sha=='0f83d24cc46d2c66c60f16001af5444873bc112b7d028594513426894c12da19'
e=u.SimpleEngine.popen_uci(sf);e.configure({'Threads':1,'Hash':64,'Skill Level':20,'UCI_LimitStrength':False})
seen=set()
with (out/'heldout.jsonl').open('w') as f:
 for p in sorted(out.glob('RH5-SF19-*.pgn')):
    if '3000' in p.name:continue
    game=chess.pgn.read_game(p.open()); side=game.headers['White']=='RH5';result=game.headers['Result']
    if result!=('0-1' if side else '1-0'):continue
    lines=p.with_suffix('.log').read_text().splitlines(); scores={}
    for i,l in enumerate(lines):
        v=re.search(r'PovScore\(Cp\(([+-]?\d+)\)',l)
        if v and (i%2==0)!=side:scores[i]=int(v[1])
    swings=sorted(((v-scores[i-2],i-1) for i,v in scores.items() if i-2 in scores and scores[i-2]<250),reverse=True)
    for swing,ply in swings[:2]:
        b=game.board(); moves=list(game.mainline_moves())
        for m in moves[:ply]:b.push(m)
        key=' '.join(b.fen().split()[:4]);assert b.is_valid() and b.turn==side
        if key in seen:continue
        seen.add(key); played=moves[ply]; analysis=e.analyse(b,u.Limit(nodes=4000000),multipv=3,game=object())
        def label(r):return dict(pv=[m.uci() for m in r['pv']],score=str(r['score'].relative),nodes=r['nodes'],depth=r['depth'])
        targets=[label(r) for r in analysis]; actual=next((r for r in targets if r['pv'][0]==played.uci()),None)
        if not actual:actual=label(e.analyse(b,u.Limit(nodes=4000000),root_moves=[played],game=object()))
        print(json.dumps(dict(split='heldout-diagnostic-only',game=p.stem,source='RH5 local UCI match',initial=game.board().fen(),moves=[m.uci() for m in moves[:ply]],fen=b.fen(),side='w' if side else 'b',teacher='Stockfish 19',sha256=sha,threads=1,hashMB=64,limitStrength=False,nodesBudget=4000000,perspective='side to move, cp or #mate',top3=targets,played=actual,playedRestricted=actual not in targets,gameResultWhite=result)),file=f,flush=True)
e.quit()

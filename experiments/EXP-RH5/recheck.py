import pathlib,json,chess,chess.engine as u,time
out=pathlib.Path(__file__).parent
engines=[u.SimpleEngine.popen_uci(p) for p in ['/tmp/base','/tmp/rh5']]
for e in engines:e.configure({'Threads':1,'Hash':16})
seen=set()
with (out/'recheck.jsonl').open('w') as f:
 for _ in range(120):
    for l in (out/'heldout.jsonl').read_text().splitlines():
        x=json.loads(l);b=chess.Board(x['initial']);
        if x['fen'] in seen:continue
        seen.add(x['fen'])
        for m in x['moves']:b.push_uci(m)
        assert b.fen()==x['fen'] and b.is_valid()
        for k in x['top3']+[x['played']]:
            c=b.copy()
            for m in k['pv']:c.push_uci(m)
        row=[x['game'],len(x['moves']),x['played']['pv'][0],x['played']['score'],x['top3'][0]['pv'][0],x['top3'][0]['score']]
        for budget in [250000,2000000]:
            for e in engines:
                info=e.analyse(b,u.Limit(nodes=budget),game=object());row.append(info['pv'][0].uci())
        print(json.dumps(row),file=f,flush=True)
    if len(seen)>=6:break
    time.sleep(1)
for e in engines:e.quit()

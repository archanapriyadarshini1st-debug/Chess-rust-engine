import chess, chess.engine, json, random, subprocess,re
from pathlib import Path
book=Path('../engine/tools/openings_book.epd').read_text().splitlines()
rng=random.Random(903);indices=rng.sample(range(len(book)),25)
for arm in ['g4','ep9']:
 with chess.engine.SimpleEngine.popen_uci('../'+arm) as e, open(arm+'.ndjson','w') as out:
  for i in indices:
   b=chess.Board(book[i]+' 0 1');r=e.play(b,chess.engine.Limit(nodes=200000),game=object(),info=chess.engine.INFO_ALL); assert r.move in b.legal_moves
   print(json.dumps([i,r.move.uci(),r.info['score'].white().score(mate_score=32000),r.info['depth'],r.info['nodes'],r.info['nps']]),file=out)
pos=[]
for i in range(100):
 b=chess.Board()
 for ply in range(100):
  if b.is_game_over():break
  b.push(rng.choice(list(b.legal_moves)))
  if b.ep_square is not None:pos.append((b.fen(en_passant='fen'),b.fen(en_passant='legal'),b.has_legal_en_passant()))
for arm in ['g4','ep9']:
 cmds=''.join(f'position fen {f}\nd\nposition fen {f.replace(" "+f.split()[3]+" "," - ")}\nd\n' for f,_,_ in pos)+'quit\n'
 keys=re.findall('key: ([0-9a-f]+)',subprocess.check_output(['../'+arm],input=cmds,text=True));assert len(keys)==len(pos)*2
 print(arm,len(pos),sum(e for _,_,e in pos),sum((keys[i*2]!=keys[i*2+1])!=e for i,(_,_,e) in enumerate(pos)))

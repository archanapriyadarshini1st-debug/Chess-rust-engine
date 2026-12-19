import chess,chess.engine,chess.pgn,random,time,concurrent.futures,json,pathlib
from pathlib import Path
book=Path('../engine/tools/openings_book.epd').read_text().splitlines()
ids=random.Random(903).sample(range(len(book)),5)
print(ids,flush=True)
def game(task):
 i,build,white,mode=task
 tag=f'{mode}-{i}-{build}-{int(white)}'
 b=chess.Board(book[ids[i]]+' 0 1'); g=chess.pgn.Game();g.setup(b);n=g
 sf=chess.engine.SimpleEngine.popen_uci('../stockfish/stockfish-linux-x86-64-universal'); ng=chess.engine.SimpleEngine.popen_uci('../'+build)
 try:
  for e in [sf,ng]:e.configure({'Threads':1,'Hash':16});e.ping()
  sf.configure({'Skill Level':20,'UCI_LimitStrength':mode=='ladder','UCI_Elo':3000});sf.ping()
  name='SF19 '+mode; g.headers.update(Event=tag,White=build if white else name,Black=name if white else build,TimeControl='10+0.1')
  clocks=[10.,10.]; result=None
  with open(tag+'.jsonl','w') as out:
   while not b.is_game_over(claim_draw=True):
    c=b.turn;e=ng if c==white else sf
    limit=chess.engine.Limit(white_clock=clocks[1],black_clock=clocks[0],white_inc=.1,black_inc=.1)
    start=time.monotonic();r=e.play(b,limit,info=chess.engine.INFO_ALL);elapsed=time.monotonic()-start;clocks[c]-=elapsed
    print(json.dumps(dict(fen=b.fen(),move=str(r.move),clock=clocks,elapsed=elapsed,info=str(r.info))),file=out,flush=True)
    if clocks[c]<0:result='0-1' if c else '1-0';g.headers['Termination']='time forfeit';break
    clocks[c]+=.1;assert r.move in b.legal_moves;b.push(r.move);n=n.add_variation(r.move);n.set_clock(clocks[c])
  g.headers['Result']=result or b.result(claim_draw=True);Path(tag+'.pgn').write_text(str(g)+'\n\n');print(tag,g.headers['Result'],len(b.move_stack),g.headers.get('Termination',''),flush=True)
 finally:sf.quit();ng.quit()
if __name__=='__main__':
 tasks=[(i,build,w,'ladder') for i in range(5) for w in [True,False] for build in (['g4','ep9'] if i%2==0 else ['ep9','g4'])]+[(0,build,w,'max') for w in [True,False] for build in ['g4','ep9']]
 with concurrent.futures.ThreadPoolExecutor(3) as pool:list(pool.map(game,tasks))

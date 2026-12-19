# Run from primary checkout with python-chess 1.999; binary paths below.
import chess,chess.engine as ce,chess.pgn,sys,time,json,pathlib
out=pathlib.Path(__file__).resolve().parent
sf='/tmp/sf/stockfish/stockfish-linux-x86-64-universal'
book=open('tools/openings_book.epd').read().splitlines()
def engine(path):
 e=ce.SimpleEngine.popen_uci(path);e.configure({'Hash':16,'Threads':1});return e
if sys.argv[1]=='match':
 for idx in [0,12]:
  for color in [True,False]:
   for name in (['base','xr6'] if color else ['xr6','base']):
    b=chess.Board(book[idx]);g=chess.pgn.Game();g.setup(b);n=g
    us=engine('/tmp/'+name);them=engine(sf);them.configure({'UCI_LimitStrength':True,'UCI_Elo':3000})
    engines={color:us,not color:them};clocks={True:10.,False:10.};result=None
    g.headers.update({'Event':'XR6 exploratory','Round':str(idx+1),'TimeControl':'10+0.1','White':name if color else 'SF19 3000','Black':'SF19 3000' if color else name})
    while not b.is_game_over(claim_draw=True):
     side=b.turn;start=time.monotonic();r=engines[side].play(b,ce.Limit(white_clock=clocks[True],black_clock=clocks[False],white_inc=.1,black_inc=.1),info=ce.INFO_ALL);clocks[side]-=time.monotonic()-start
     if clocks[side]<0:
      result='0-1' if side else '1-0';g.headers['Termination']='time forfeit';break
     clocks[side]+=.1;b.push(r.move);n=n.add_variation(r.move);n.set_clock(clocks[side]);n.set_eval(r.info.get('score'),r.info.get('depth'));n.comment+=' nodes '+str(r.info.get('nodes'))
    g.headers['Result']=result or b.result(claim_draw=True);print(idx,color,name,g.headers['Result'],len(b.move_stack),flush=True)
    with open(out/'games.pgn','a') as f:print(g,file=f,end='\n\n')
    us.quit();them.quit()
else:
 t=engine(sf);t.configure({'UCI_LimitStrength':False,'Skill Level':20});rows=[]
 for fen in open('tools/openings.epd').read().splitlines()[:20]+['7k/8/8/2P2n2/3p4/5N2/8/K7 w - - 0 1','k7/8/5n2/3P4/2p2N2/8/8/7K b - - 0 1']:
  b=chess.Board(fen);assert b.is_valid();row={'fen':b.fen()}
  for name in ['base','xr6']:
   e=engine('/tmp/'+name);a=e.analyse(b,ce.Limit(nodes=100000));row[name]=[a['pv'][0].uci(),a['score'].relative.score(mate_score=100000),a['depth'],a['nodes']];e.quit()
  lines=t.analyse(b,ce.Limit(nodes=1000000),multipv=3,game=object());row['sf']=[dict(score=str(a['score'].relative),depth=a['depth'],nodes=a['nodes'],pv=[m.uci() for m in a['pv']]) for a in lines];rows.append(row);print(len(rows),row['base'],row['xr6'],row['sf'][0]['pv'][0],flush=True);(out/'probes.json').write_text(json.dumps(rows,indent=2))
 t.quit()

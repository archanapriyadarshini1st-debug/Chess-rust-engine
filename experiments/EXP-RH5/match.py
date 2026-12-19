"""Run from G4 repository root with chess==1.11.2. Outputs beside this script."""
import chess, chess.engine as uci, chess.pgn, time, pathlib, concurrent.futures, hashlib
out = pathlib.Path(__file__).parent
paths = {'G4':'/tmp/base', 'RH5':'/tmp/rh5','SF19':'/tmp/sf/stockfish-linux-x86-64-universal'}
assert hashlib.sha256(pathlib.Path(paths['SF19']).read_bytes()).hexdigest() == '0f83d24cc46d2c66c60f16001af5444873bc112b7d028594513426894c12da19'
book = pathlib.Path('tools/openings_book.epd').read_text().splitlines()
def pair(job):
    a,b,mode,index=job
    for flip in range(2):
        names=[a,b][::1-2*flip]; id=f'{a}-{b}-{mode}-{index}-{flip}'
        board=chess.Board(book[index]+' 0 1'); game=chess.pgn.Game(); game.setup(board); node=game
        game.headers.update(Event=id, White=names[0], Black=names[1], TimeControl='10+0.1' if mode!='nodes' else '-', Round=str(index+1))
        engines=[]; clocks=[10.,10.]
        try:
            for name in names:
                e=uci.SimpleEngine.popen_uci(paths[name]); engines.append(e)
                e.configure({'Threads':1,'Hash':16})
                if name=='SF19':
                    e.configure({'Skill Level':20,'UCI_LimitStrength':mode=='3000'})
                    if mode=='3000': e.configure({'UCI_Elo':3000})
                e.ping()
            with (out/(id+'.log')).open('w') as log:
                while not (end:=board.outcome(claim_draw=True)):
                    i=int(not board.turn)
                    limit=uci.Limit(nodes=250000) if mode=='nodes' else uci.Limit(white_clock=clocks[0],black_clock=clocks[1],white_inc=.1,black_inc=.1)
                    t=time.monotonic(); r=engines[i].play(board,limit,info=uci.INFO_ALL); dt=time.monotonic()-t
                    print(board.ply(),r.move,round(dt,5),r.info,file=log,flush=True)
                    if mode!='nodes':
                        clocks[i]-=dt
                        if clocks[i]<0:
                            result=['0-1','1-0'][i]; reason='TIME'; break
                        clocks[i]+=.1
                    assert r.move in board.legal_moves
                    node=node.add_variation(r.move); board.push(r.move)
                else: result=end.result(); reason=end.termination.name
                game.headers.update(Result=result,Termination=reason)
                (out/(id+'.pgn')).write_text(str(game)+'\n'); print(id,names,result,reason,board.ply(),flush=True)
        finally:
            for e in engines: e.quit()
with concurrent.futures.ThreadPoolExecutor(2) as pool:
    list(pool.map(pair,[(a,'SF19',m,0) for m in ['3000','MAX','nodes'] for a in ['RH5','G4']]+[('RH5','G4','nodes',i) for i in range(5)]))

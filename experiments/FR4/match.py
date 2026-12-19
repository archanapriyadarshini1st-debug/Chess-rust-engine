"""From repo root: python match.py BASE FR4 SF19 MODE (ab, max, elo, nodes)."""
import json, sys, time, chess, chess.engine as uci, chess.pgn
base, candidate, sf, mode = sys.argv[1:]
assert mode in ('ab','max','elo','nodes')
book = open('tools/openings_book.epd').readlines()
for j in range(5 if mode=='ab' else 2):
    names = ['FR4','G4' if mode=='ab' else 'SF19']
    paths = [candidate,base if mode=='ab' else sf]
    if mode!='ab' and j==1: names[0], paths[0]='G4',base
    for rev in [0,1]:
        b = chess.Board(book[j if mode=='ab' else 0].strip()+' 0 1')
        game = chess.pgn.Game()
        game.setup(b)
        game.headers.update(Event='FR4 '+mode, White=names[rev], Black=names[1-rev], Round=str(j*2+rev+1),TimeControl='10+0.1' if mode!='nodes' else '-')
        engines=[]
        node=game
        clocks=[10.,10.]
        try:
            for name,path in zip(names,paths):
                e=uci.SimpleEngine.popen_uci(path)
                engines.append(e)
                opts={'Hash':16,'Threads':1}
                if name=='SF19':
                    assert e.id['name'].startswith('Stockfish 19')
                    opts.update(UCI_LimitStrength=mode=='elo', **({'UCI_Elo':3000} if mode=='elo' else {}))
                e.configure(opts)
                e.ping()
            while not b.is_game_over(claim_draw=True):
                side=int(not b.turn)
                i=side^rev
                limit=uci.Limit(nodes=250000) if mode=='nodes' else uci.Limit(white_clock=clocks[0],black_clock=clocks[1],white_inc=.1,black_inc=.1)
                forced=b.legal_moves.count()==1
                t=time.monotonic()
                r=engines[i].play(b,limit,info=uci.INFO_ALL)
                elapsed=time.monotonic()-t
                assert r.move in b.legal_moves
                print(json.dumps(dict(game=j*2+rev+1,ply=len(b.move_stack),engine=names[i],move=r.move.uci(),forced=forced,ms=round(elapsed*1000,2),depth=r.info.get('depth'),nodes=r.info.get('nodes'),score=str(r.info.get('score')))),flush=True)
                if mode!='nodes':
                    clocks[side]-=elapsed
                    if clocks[side]<=0:
                        game.headers['Termination']='time forfeit'
                        game.headers['Result']='1-0' if side else '0-1'
                        break
                    clocks[side]+=.1
                b.push(r.move)
                node=node.add_variation(r.move)
                if mode!='nodes': node.set_clock(clocks[side])
            else:
                game.headers['Result']=b.result(claim_draw=True)
                game.headers['Termination']=b.outcome(claim_draw=True).termination.name
            with open(mode+'.pgn','a') as out: print(game,file=out,end='\n\n')
        finally:
            for e in engines: e.quit()

import chess.pgn,statistics,math
from pathlib import Path
for mode,n in [('ladder',5),('max',1)]:
 arms=[]
 for arm in ['g4','ep9']:
  scores=[]
  for i in range(n):
   for white in [1,0]:
    g=chess.pgn.read_game(open(f'{mode}-{i}-{arm}-{white}.pgn'));assert not g.errors
    score={'1/2-1/2':.5,'1-0':1,'0-1':0}[g.headers['Result']];scores.append(score if white else 1-score)
  pairs=[(a+b)/2 for a,b in zip(scores[::2],scores[1::2])];arms.append(pairs);m=statistics.mean(scores);err=2.77645*statistics.stdev(pairs)/math.sqrt(n) if n>1 else None
  print(mode,arm,[scores.count(s) for s in [1,.5,0]],m,pairs,'approximate 95% pair t halfwidth',err)
 if n>1:
  diff=[b-a for a,b in zip(*arms)];print('EP9-G4',statistics.mean(diff),2.77645*statistics.stdev(diff)/math.sqrt(n))

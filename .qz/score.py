#!/usr/bin/env python3
"""Pentanomial logistic Elo of engine `test` from PGNs. Only complete colour-swapped pairs count."""
import re,sys,math,collections
def pairs(path):
    g=collections.defaultdict(list)
    for game in re.split(r'\n(?=\[Event )',open(path,errors='replace').read()):
        t=dict(re.findall(r'\[(\w+) "([^"]*)"\]',game))
        res=t.get('Result')
        if res not in('1-0','0-1','1/2-1/2'): continue
        s=0.5 if res=='1/2-1/2' else float((res=='1-0')==(t['White']=='test'))
        g[t.get('Round')].append((s,t['White'],t.get('FEN'),t.get('Termination','')))
    out=[];bad=0
    for v in g.values():
        bad+=sum(x[3] not in('','normal','adjudication') for x in v)
        if len(v)==2 and v[0][1]!=v[1][1] and v[0][2]==v[1][2]: out.append((v[0][0],v[1][0]))
    return out,bad
def elo(s): s=min(max(s,1e-6),1-1e-6); return -400*math.log10(1/s-1)
def report(P,bad=0):
    n=len(P)
    if not n: return 'no pairs'
    x=[(a+b)/2 for a,b in P]; m=sum(x)/n; v=sum((i-m)**2 for i in x)/n; se=math.sqrt(v/n)
    w=sum((a==1)+(b==1) for a,b in P); d=sum((a==.5)+(b==.5) for a,b in P)
    pen=[sum(a+b==k/2 for a,b in P) for k in range(5)]
    los=0.5*(1+math.erf((m-.5)/(se*math.sqrt(2)))) if se else float('nan')
    return f"games={2*n} W={w} D={d} L={2*n-w-d} score={100*m:.1f}% elo={elo(m):+.1f} CI95=[{elo(m-1.96*se):+.1f},{elo(m+1.96*se):+.1f}] LOS={100*los:.1f}% penta={pen} abnormal={bad}"
if __name__=='__main__':
    P=[];B=0
    for f in sys.argv[1:]:
        p,b=pairs(f);P+=p;B+=b
    print(report(P,B)); print('PAIRS',''.join(str(int((a+b)*2)) for a,b in P),B)

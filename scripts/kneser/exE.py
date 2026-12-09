import random, math
from collections import Counter
random.seed(5)
mono1=mono2=0; pair=Counter(); tot=0; mono2even=0
for s in range(20000):
    th=random.random(); al=random.random(); a=random.randrange(2)
    X=[int(5*((th+n*al-((n+a)%2)/4)%1.0)) for n in range(60)]
    for n in range(56):
        tot+=1
        if X[n]==X[n+1]==X[n+2]: mono1+=1
        if X[n]==X[n+2]==X[n+4]:
            mono2+=1
            if (n+a)%2==0: mono2even+=1
        pair[(X[n],X[n+3])]+=1
print("P(consecutive mono)",mono1/tot,"P(step-2 mono)",mono2/tot,"step-2 mono on clock-even",mono2even/tot)
v=[c/tot for c in pair.values()]; print("pair(0,3) min/max",min(v),max(v),"(1/25=0.04)")

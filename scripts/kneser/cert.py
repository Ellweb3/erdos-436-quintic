import sys
N=2*10**6
spf=list(range(N+3))
i=2
while i*i<=N+2:
    if spf[i]==i:
        for j in range(i*i,N+3,i):
            if spf[j]==j: spf[j]=i
    i+=1
z0=[2,5,7,11,13,17,23,59,223,239,503,563,761,823,983,1193,1201,2689,8677,8693,10289,11159,15647,43201,78919,122887,589159,861089,948533,1043201,6763657]
z2=[3109,4349,5987,19889,21019,124909,393739]
lab={p:0 for p in z0}; lab.update({p:2 for p in z2})
f=[0]*(N+3)
for n in range(2,N+3):
    p=spf[n]; f[n]=(f[n//p]+lab.get(p,1))%5
first={};cnt=[0]*5
for n in range(1,N+1):
    if f[n]==f[n+1]==f[n+2]:
        cnt[f[n]]+=1
        first.setdefault(f[n],n)
print("first mono triple by colour",first); print("counts up to",N,cnt)
print("colour counts",[f[1:N+1].count(j) for j in range(5)])

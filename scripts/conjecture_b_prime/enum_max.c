/* Enumerate ALL admissible cell sets E in Z/N with |E| = K (default K = floor(N/6)) and 0 in E,
   for every delta in 1..N/2, and classify each one.
   Admissible (docs/problem_b.md Thm B): no a,b,c in E (repetition allowed) with a+c-2b in {+-delta,+-2delta}+{-1,0,1}.
   Classification: t = minimal period of E (t | N, E+t = E); E mod t is tested for being a cyclic interval
   ("arc pull-back by z -> (N/t) z").  Anything else is printed in full.
   usage: ./enum_max Nmin Nmax [Koffset]   (K = floor(N/6) - Koffset)                                  */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef unsigned __int128 u128;
static int N,K; static int R[64],nR; static u128 M[128][128],FULL;
static int mod(int a){a%=N; return a<0?a+N:a;}
static int popc(u128 x){return __builtin_popcountll((unsigned long long)x)+__builtin_popcountll((unsigned long long)(x>>64));}
static int lowbit(u128 x){unsigned long long lo=(unsigned long long)x; if(lo) return __builtin_ctzll(lo); return 64+__builtin_ctzll((unsigned long long)(x>>64));}
static int setup(int delta){
  nR=0; int D[4]={delta,-delta,2*delta,-2*delta};
  for(int a=0;a<4;a++) for(int e=-1;e<=1;e++){int r=mod(D[a]+e),seen=0; for(int t=0;t<nR;t++) if(R[t]==r) seen=1; if(!seen) R[nR++]=r;}
  for(int t=0;t<nR;t++) if(R[t]==0) return 0;
  FULL=0; for(int i=0;i<N;i++) FULL|=((u128)1)<<i;
  for(int u=0;u<N;u++) for(int v=0;v<N;v++){ u128 m=0;
    for(int t=0;t<nR;t++){ m|=((u128)1)<<mod(2*v-u+R[t]); m|=((u128)1)<<mod(2*u-v+R[t]);
      for(int s=0;s<N;s++) if(mod(2*s)==mod(u+v-R[t])) m|=((u128)1)<<s; }
    M[u][v]=m; }
  return 1;
}
static int S[128]; static long long cnt, cntArc, cntOther, cntU1; static int curdelta;
static void classify(void){
  int in[128]={0}; for(int i=0;i<K;i++) in[S[i]]=1;
  int t=N;
  for(int p=1;p<N;p++) if(N%p==0){ int ok=1; for(int i=0;i<N&&ok;i++) if(in[i]!=in[(i+p)%N]) ok=0; if(ok){t=p;break;} }
  /* E mod t: interval test */
  int r[128]={0}; for(int i=0;i<t;i++) r[i]=in[i];
  int ones=0; for(int i=0;i<t;i++) ones+=r[i];
  cnt++;
  /* is u*(E mod t) a cyclic interval for some unit u of Z/t ?  (u=1: arc pull-back; u!=1: dilated arc) */
  for(int u=1;u<=t;u++){ int g=u,h=t; while(h){int q=g%h; g=h; h=q;} if(g!=1 && t>1) continue;
    int rr[128]={0}; for(int i=0;i<t;i++) if(r[i]) rr[(long)u*i%t]=1;
    int runs=0; for(int i=0;i<t;i++) if(rr[i]&&!rr[(i+t-1)%t]) runs++;
    if(ones==t || runs<=1){ cntArc++; if(u==1) cntU1++; return; } }
  cntOther++;
  if(cntOther<=20){ printf("  NON-ARC N=%d delta=%d period=%d E=",N,curdelta,t); for(int i=0;i<K;i++) printf("%d ",S[i]); printf("\n"); }
}
static long long cntExt; static int off;
static int extendable(void){ /* is there v with E+{v} admissible ? */
  u128 C=FULL; for(int i=0;i<K;i++) C&=~(((u128)1)<<S[i]);
  for(int i=0;i<K;i++) for(int j=0;j<K;j++) C&=~M[S[i]][S[j]];
  while(C){ int v=lowbit(C); C&=~(((u128)1)<<v); if(!((M[v][v]>>v)&1)) return 1; }
  return 0; }
static void rec(int sz,u128 C){
  if(sz==K){ if(off){ cnt++; if(extendable()) cntExt++; else { long long o=cntOther; classify(); cnt--; if(cntOther>o) cntArc+=0; } return; } if(0){ if(0){ printf("  NONEXT N=%d delta=%d E=",N,curdelta); for(int i=0;i<K;i++) printf("%d ",S[i]); printf("\n"); } return; } classify(); return; }
  if(sz+popc(C)<K) return;
  while(C){ if(sz+popc(C)<K) return;
    int v=lowbit(C); C&=~(((u128)1)<<v);
    u128 C2=C; for(int i=0;i<sz;i++) C2&=~M[S[i]][v]; C2&=~M[v][v];
    S[sz]=v; rec(sz+1,C2); }
}
int main(int argc,char**argv){
  int a=atoi(argv[1]),b=atoi(argv[2]); off=argc>3?atoi(argv[3]):0;
  for(N=a;N<=b;N++){ K=N/6-off; if(K<2) continue; cnt=cntArc=cntOther=cntU1=cntExt=0;
    for(int d=1;d<=N/2;d++){ curdelta=d; if(!setup(d)) continue; S[0]=0; u128 C=FULL&~(u128)1; C&=~M[0][0]; rec(1,C); }
    if(off) printf("N=%d K=%d sets=%lld extendable=%lld non-extendable-but-dilated-arc=%lld neither=%lld\n",N,K,cnt,cntExt,cntArc,cntOther); else printf("N=%d K=%d sets(with 0, all delta)=%lld dilated-arc-pullbacks=%lld (u=1: %lld) other=%lld\n",N,K,cnt,cntArc,cntU1,cntOther); fflush(stdout); }
  return 0;
}

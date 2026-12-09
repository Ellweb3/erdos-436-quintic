/* Problem B, cell colourings of T at resolution N (cells [i/N,(i+1)/N)), shift d = delta/N.
   Exact criterion (dp_axiom.md s.8): Delta in B_E  <=>  no cells i,j,k in E (repetition allowed)
   with i - 2j + k in {Delta*N-1, Delta*N, Delta*N+1} (mod N).  Here Delta in {+-d, +-2d}.
   Mode "alpha": maximum size of a single admissible cell set (branch and bound).
   Mode "col":   balanced 5-colouring (each class N/5 cells) by exact cover over admissible sets.
   usage: ./cells alpha Nmin Nmax   |   ./cells col N   */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
typedef unsigned __int128 u128;
static int N; static int R[64]; static int nR; static u128 M[128][128]; static u128 FULL;
static int popc(u128 x){return __builtin_popcountll((unsigned long long)x)+__builtin_popcountll((unsigned long long)(x>>64));}
static int lowbit(u128 x){unsigned long long lo=(unsigned long long)x; if(lo) return __builtin_ctzll(lo); return 64+__builtin_ctzll((unsigned long long)(x>>64));}
static int mod(int a){a%=N; return a<0?a+N:a;}
static int setup(int delta){
  nR=0; int D[4]={delta,-delta,2*delta,-2*delta};
  for(int a=0;a<4;a++) for(int e=-1;e<=1;e++){int r=mod(D[a]+e); int seen=0; for(int t=0;t<nR;t++) if(R[t]==r) seen=1; if(!seen) R[nR++]=r;}
  for(int t=0;t<nR;t++) if(R[t]==0) return 0;           /* a single cell is already bad */
  FULL=0; for(int i=0;i<N;i++) FULL|=((u128)1)<<i;
  for(int u=0;u<N;u++) for(int v=0;v<N;v++){
    u128 m=0;
    for(int t=0;t<nR;t++){
      m|=((u128)1)<<mod(2*v-u+R[t]);              /* x=u,y=v,w=t */
      m|=((u128)1)<<mod(2*u-v+R[t]);              /* x=v,y=u,w=t */
      for(int s=0;s<N;s++) if(mod(2*s)==mod(u+v-R[t])) m|=((u128)1)<<s;  /* x=u,w=v,y=t */
    }
    M[u][v]=m;
  }
  return 1;
}
/* ---- max admissible set ---- */
static int best; static int S[128]; static long long nodes;
static void bb(int sz, u128 C){
  nodes++;
  if(sz>best) best=sz;
  if(sz+popc(C)<=best) return;
  while(C){
    if(sz+popc(C)<=best) return;
    int v=lowbit(C); C&=~(((u128)1)<<v);
    u128 C2=C; for(int i=0;i<sz;i++) C2&=~M[S[i]][v]; C2&=~M[v][v];
    S[sz]=v; bb(sz+1,C2);
  }
}
static int alpha(int delta){
  if(!setup(delta)) return 0;
  best=1; S[0]=0; u128 C=FULL&~(u128)1; C&=~M[0][0];
  /* by translation invariance cell 0 is in an optimal set; by reflection (delta -> -delta, same R) nothing more */
  bb(1,C); return best;
}
/* ---- balanced 5-colouring: exact cover ---- */
static int K; static double tlim; static clock_t t0; static int timed_out; static int classes[5][128];
static int cover(u128 uncovered, int ncls);
static int buildset(int sz, int k, u128 C, u128 uncovered, int ncls){
  if((double)(clock()-t0)/CLOCKS_PER_SEC>tlim){timed_out=1; return 0;}
  if(sz==k){ memcpy(classes[ncls],S,sizeof(int)*k);
    u128 used=0; for(int i=0;i<k;i++) used|=((u128)1)<<S[i];
    return cover(uncovered&~used, ncls+1);}
  if(sz+popc(C)<k) return 0;
  while(C){
    if(sz+popc(C)<k) return 0;
    int v=lowbit(C); C&=~(((u128)1)<<v);
    u128 C2=C; for(int i=0;i<sz;i++) C2&=~M[S[i]][v]; C2&=~M[v][v];
    S[sz]=v; if(buildset(sz+1,k,C2,uncovered,ncls)) return 1; if(timed_out) return 0;
  }
  return 0;
}
static int cover(u128 uncovered, int ncls){
  if(!uncovered) return 1;
  int v=lowbit(uncovered);                /* lowest uncovered cell starts the next class */
  S[0]=v; u128 C=uncovered&~(((u128)1)<<v)&~M[v][v];
  /* save S since buildset overwrites: classes are stored at completion */
  int saveS[128]; memcpy(saveS,S,sizeof(S));
  int r=buildset(1,K,C,uncovered,ncls);
  memcpy(S,saveS,sizeof(S)); return r;
}
int main(int argc,char**argv){
  if(!strcmp(argv[1],"alpha")){
    int a=atoi(argv[2]), b=atoi(argv[3]);
    for(N=a;N<=b;N++){
      int bestall=0, bd=-1; clock_t c0=clock(); long long nd=0;
      for(int d=1; d<=N/2; d++){ nodes=0; int al=alpha(d); nd+=nodes; if(al>bestall){bestall=al;bd=d;} }
      printf("N=%d max_delta alpha=%d (delta=%d)  N/5=%.1f N/6=%.2f  %s  nodes=%lld t=%.1fs\n",N,bestall,bd,N/5.0,N/6.0,
             (5*bestall>=N)?"alpha>=N/5":"alpha<N/5", nd,(double)(clock()-c0)/CLOCKS_PER_SEC);
      fflush(stdout);
    }
  } else if(!strcmp(argv[1],"col")){
    N=atoi(argv[2]); K=N/5; tlim=argc>3?atof(argv[3]):60;
    for(int d=1; d<=N/2; d++){
      if(!setup(d)){printf("N=%d delta=%d trivial-infeasible\n",N,d); continue;}
      timed_out=0; t0=clock(); u128 un=FULL;
      int r=cover(un,0);
      printf("N=%d delta=%d %s\n",N,d, r?"SOLUTION":(timed_out?"timeout":"infeasible"));
      if(r){ for(int c=0;c<5;c++){printf("  class %d:",c); for(int i=0;i<K;i++) printf(" %d",classes[c][i]); printf("\n");} }
      fflush(stdout);
    }
  }
  return 0;
}

/* Problem B single-set version on T^2 with grid cells (1/N1 x 1/N2), shift d = (d1/N1, d2/N2).
   Exact criterion: no cells a,b,c in E (repetition allowed) with a - 2b + c in
   D + {-1,0,1}^2 (coordinatewise mod N1, N2), D in {+-d, +-2d}.
   Computes alpha = max |E| over all d (up to the symmetry d -> -d) by branch and bound.
   usage: ./cells2d N1 N2     (N1*N2 <= 64*W; compile with -DW=k for more) */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#ifndef W
#define W 4
#endif
typedef struct { unsigned long long w[W]; } bs;
static int N1,N2,NC; static bs *M; static int Rx[64],Ry[64],nR;
static int popc(const bs*a){int s=0; for(int i=0;i<W;i++) s+=__builtin_popcountll(a->w[i]); return s;}
static int empty(const bs*a){for(int i=0;i<W;i++) if(a->w[i]) return 0; return 1;}
static int low(const bs*a){for(int i=0;i<W;i++) if(a->w[i]) return 64*i+__builtin_ctzll(a->w[i]); return -1;}
static void setb(bs*a,int k){a->w[k>>6]|=1ULL<<(k&63);}
static void clrb(bs*a,int k){a->w[k>>6]&=~(1ULL<<(k&63));}
static void andnot(bs*a,const bs*b){for(int i=0;i<W;i++) a->w[i]&=~b->w[i];}
static int md(int a,int n){a%=n; return a<0?a+n:a;}
static int id(int x,int y){return md(x,N1)*N2+md(y,N2);}
static int setup(int d1,int d2){
  nR=0; int Dx[4]={d1,-d1,2*d1,-2*d1}, Dy[4]={d2,-d2,2*d2,-2*d2};
  for(int a=0;a<4;a++) for(int ex=-1;ex<=1;ex++) for(int ey=-1;ey<=1;ey++){
    int rx=md(Dx[a]+ex,N1), ry=md(Dy[a]+ey,N2); int s=0;
    for(int t=0;t<nR;t++) if(Rx[t]==rx&&Ry[t]==ry) s=1;
    if(!s){Rx[nR]=rx;Ry[nR]=ry;nR++;}
  }
  for(int t=0;t<nR;t++) if(Rx[t]==0&&Ry[t]==0) return 0;
  for(int u=0;u<NC;u++) for(int v=0;v<NC;v++){
    bs m; memset(&m,0,sizeof m);
    int ux=u/N2,uy=u%N2,vx=v/N2,vy=v%N2;
    for(int t=0;t<nR;t++){
      setb(&m,id(2*vx-ux+Rx[t],2*vy-uy+Ry[t]));
      setb(&m,id(2*ux-vx+Rx[t],2*uy-vy+Ry[t]));
      for(int sx=0;sx<N1;sx++) if(md(2*sx,N1)==md(ux+vx-Rx[t],N1))
        for(int sy=0;sy<N2;sy++) if(md(2*sy,N2)==md(uy+vy-Ry[t],N2)) setb(&m,id(sx,sy));
    }
    M[u*NC+v]=m;
  }
  return 1;
}
static int best,S[256]; static long long nodes;
static void bb(int sz,bs C){
  nodes++; if(sz>best) best=sz;
  while(!empty(&C)){
    if(sz+popc(&C)<=best) return;
    int v=low(&C); clrb(&C,v);
    bs C2=C; for(int i=0;i<sz;i++) andnot(&C2,&M[S[i]*NC+v]); andnot(&C2,&M[v*NC+v]);
    S[sz]=v; bb(sz+1,C2);
  }
}
int main(int argc,char**argv){
  N1=atoi(argv[1]); N2=atoi(argv[2]); NC=N1*N2; if(NC>64*W){printf("too big\n");return 1;}
  M=malloc(sizeof(bs)*NC*NC);
  int ball=0,b1=-1,b2=-1; clock_t c0=clock(); long long nd=0;
  for(int d1=0;d1<N1;d1++) for(int d2=0;d2<N2;d2++){
    if(d1>N1-d1 || (d1==N1-d1||d1==0) && d2>N2-d2) continue;   /* d ~ -d */
    if(!setup(d1,d2)) continue;
    best=1; S[0]=0; bs C; memset(&C,0,sizeof C); for(int k=1;k<NC;k++) setb(&C,k); andnot(&C,&M[0]);
    nodes=0; bb(1,C); nd+=nodes;
    if(best>ball){ball=best;b1=d1;b2=d2;}
  }
  printf("N1=%d N2=%d cells=%d alpha=%d at d=(%d,%d)  cells/5=%.2f cells/6=%.2f %s nodes=%lld t=%.1fs\n",
         N1,N2,NC,ball,b1,b2,NC/5.0,NC/6.0,(5*ball>=NC)?"ALPHA>=CELLS/5":"alpha<cells/5",nd,(double)(clock()-c0)/CLOCKS_PER_SEC);
  return 0;
}

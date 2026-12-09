/* Largest admissible cell set for an ARBITRARY (not necessarily symmetric) twist set T on the
   grid G = Z/N1 x Z/N2 (cells of side 1/N1 x 1/N2 of the 2-torus; N1=1 gives the circle).
   A set A of cells is admissible for T iff there are no a,b,c in A (repetition allowed) with
   a + c - 2b in t + {-1,0,1}^2 for some t in T   (exact criterion: problem_b.md, Theorem B).
   The masks are built by solving the linear equation for the third element in every one of the
   19 patterns (x,y,w) in {u,v,t}^3 that contain t, so no symmetry of T is assumed.
   usage:  ./alpha N1 N2 half            -> for every d in G\{0}: alpha for T={d,2d}; prints max
           ./alpha N1 N2 list t1x t1y t2x t2y ...   -> alpha for the given T
           ./alpha N1 N2 halfall         -> print alpha for every d (T={d,2d})            */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#ifndef W
#define W 4
#endif
typedef struct { unsigned long long w[W]; } bs;
static int N1,N2,NC; static bs *M; static int Rx[512],Ry[512],nR;
static int popc(const bs*a){int s=0; for(int i=0;i<W;i++) s+=__builtin_popcountll(a->w[i]); return s;}
static int empty(const bs*a){for(int i=0;i<W;i++) if(a->w[i]) return 0; return 1;}
static int low(const bs*a){for(int i=0;i<W;i++) if(a->w[i]) return 64*i+__builtin_ctzll(a->w[i]); return -1;}
static void setb(bs*a,int k){a->w[k>>6]|=1ULL<<(k&63);}
static void clrb(bs*a,int k){a->w[k>>6]&=~(1ULL<<(k&63));}
static void andnot(bs*a,const bs*b){for(int i=0;i<W;i++) a->w[i]&=~b->w[i];}
static int md(int a,int n){a%=n; return a<0?a+n:a;}
/* solutions of c*t = b mod n, c in {+-1,+-2}; returns count, fills out */
static int solve(int c,int b,int n,int*out){int k=0; for(int t=0;t<n;t++) if(md(c*t-b,n)==0) out[k++]=t; return k;}
static int setup(int *Tx,int *Ty,int nT){
  nR=0;
  for(int a=0;a<nT;a++) for(int ex=-1;ex<=1;ex++) for(int ey=-1;ey<=1;ey++){
    if(N1==1 && ex) continue;
    int rx=md(Tx[a]+ex,N1), ry=md(Ty[a]+ey,N2), s=0;
    for(int t=0;t<nR;t++) if(Rx[t]==rx&&Ry[t]==ry) s=1;
    if(!s){Rx[nR]=rx;Ry[nR]=ry;nR++;}
  }
  for(int t=0;t<nR;t++) if(Rx[t]==0&&Ry[t]==0) return 0;   /* single cell already bad */
  int sx[4],sy[4];
  for(int u=0;u<NC;u++) for(int v=0;v<NC;v++){
    bs m; memset(&m,0,sizeof m);
    int ux=u/N2,uy=u%N2,vx=v/N2,vy=v%N2;
    /* patterns: each of x,y,w is 0=u,1=v,2=t; at least one 2 */
    for(int px=0;px<3;px++) for(int py=0;py<3;py++) for(int pw=0;pw<3;pw++){
      if(px!=2&&py!=2&&pw!=2) continue;
      int c=(px==2)+(pw==2)-2*(py==2); if(c==0) continue;  /* t+t-2t: never (0 not in R) */
      int restx=0,resty=0;
      int X[3]={ux,vx,0},Y[3]={uy,vy,0};
      if(px!=2){restx+=X[px];resty+=Y[px];}
      if(pw!=2){restx+=X[pw];resty+=Y[pw];}
      if(py!=2){restx-=2*X[py];resty-=2*Y[py];}
      for(int t=0;t<nR;t++){
        int kx=solve(c,Rx[t]-restx,N1,sx), ky=solve(c,Ry[t]-resty,N2,sy);
        for(int i=0;i<kx;i++) for(int j=0;j<ky;j++) setb(&m,sx[i]*N2+sy[j]);
      }
    }
    M[u*NC+v]=m;
  }
  return 1;
}
static int best,S[64*W]; static long long nodes;
static void bb(int sz,bs C){
  nodes++; if(sz>best) best=sz;
  while(!empty(&C)){
    if(sz+popc(&C)<=best) return;
    int v=low(&C); clrb(&C,v);
    bs C2=C; for(int i=0;i<sz;i++){andnot(&C2,&M[S[i]*NC+v]); andnot(&C2,&M[v*NC+S[i]]);} andnot(&C2,&M[v*NC+v]);
    S[sz]=v; bb(sz+1,C2);
  }
}
static int alpha_T(int*Tx,int*Ty,int nT){
  if(!setup(Tx,Ty,nT)) return 0;
  best=1; S[0]=0; bs C; memset(&C,0,sizeof C); for(int k=1;k<NC;k++) setb(&C,k); andnot(&C,&M[0]);
  bb(1,C); return best;
}
int main(int argc,char**argv){
  N1=atoi(argv[1]); N2=atoi(argv[2]); NC=N1*N2; if(NC>64*W){printf("too big\n");return 1;}
  M=malloc(sizeof(bs)*NC*NC);
  if(!strcmp(argv[3],"half")||!strcmp(argv[3],"halfall")){
    int all=!strcmp(argv[3],"halfall"); int ball=0,b1=-1,b2=-1; clock_t c0=clock();
    for(int d1=0;d1<N1;d1++) for(int d2=0;d2<N2;d2++){
      if(d1==0&&d2==0) continue;
      int Tx[2]={d1,2*d1},Ty[2]={d2,2*d2};
      int a=alpha_T(Tx,Ty,2);
      if(all) printf("d=(%d,%d) alpha=%d\n",d1,d2,a);
      if(a>ball){ball=a;b1=d1;b2=d2;}
    }
    printf("N1=%d N2=%d cells=%d half-twist alpha=%d at d=(%d,%d) cells/5=%.2f cells/6=%.2f %s t=%.1fs\n",
      N1,N2,NC,ball,b1,b2,NC/5.0,NC/6.0,(5*ball>=NC)?"ALPHA>=CELLS/5":"alpha<cells/5",(double)(clock()-c0)/CLOCKS_PER_SEC);
  } else {
    int nT=(argc-4)/2; int *Tx=malloc(sizeof(int)*nT),*Ty=malloc(sizeof(int)*nT);
    for(int i=0;i<nT;i++){Tx[i]=atoi(argv[4+2*i]);Ty[i]=atoi(argv[5+2*i]);}
    printf("%d\n",alpha_T(Tx,Ty,nT));
  }
  return 0;
}

/* maxadm.c -- branch and bound for admissible A in Z/p (exact twists).
 * Admissible: no x,y,w in A (repetitions allowed) with x+w-2y in T, T = {+-1,+-2}
 * (delta = 1 WLOG: dilation by delta^{-1} is an automorphism of Z/p preserving the
 * pattern x+w-2y).  Mode 1 ("one-sided"): T = {1,2} only.
 * WLOG 0 in A and all other elements added in increasing order.
 * usage: ./maxadm p [mode] [kmin]   (p < 128)
 *   prints max |A|; if kmin>0 also enumerates all admissible A (min elt 0) with |A|>=kmin
 *   and reports, per k, min over sets of:  |2A|-2k,  |2.A+T|-4k,  |2A|+|2.A+T|-6k,
 *   and |2A u (2.A+T)| (union; = sum since disjoint).  */
#include <stdio.h>
#include <stdlib.h>
typedef unsigned __int128 u128;
static int p, mode, kmin, best=0, h;
static int T[4], nT;
static u128 one=1, full;
static int A[64], k=0;
static long cnt[64]; static int mn_r[64], mn_g[64], mn_u[64];
static u128 bit(int x){ x%=p; if(x<0)x+=p; return one<<x; }
static int pc(u128 m){ return __builtin_popcountll((unsigned long long)m)+__builtin_popcountll((unsigned long long)(m>>64)); }
static void stats(void){
  u128 S=0,G=0; for(int i=0;i<k;i++) for(int j=i;j<k;j++) S|=bit(A[i]+A[j]);
  for(int i=0;i<k;i++) for(int t=0;t<nT;t++) G|=bit(2*A[i]+T[t]);
  int s=pc(S), g=pc(G);
  if((S&G)!=0){ printf("BUG: not disjoint\n"); exit(1); }
  cnt[k]++; if(s-2*k<mn_r[k]) mn_r[k]=s-2*k; if(g-4*k<mn_g[k]) mn_g[k]=g-4*k; if(s+g-6*k<mn_u[k]) mn_u[k]=s+g-6*k;
}
static int check(void){ for(int i=0;i<k;i++)for(int j=0;j<k;j++)for(int l=0;l<k;l++){int v=((A[i]+A[j]-2*A[l])%p+2*p)%p; for(int t=0;t<nT;t++) if(v==((T[t]%p)+p)%p) return 0;} return 1; }
static void rec(u128 C, int last){
  if(!check()){ printf("BUG: inadmissible set\n"); exit(1); }
  if(k>best) best=k;
  if(kmin>0 && k>=kmin) stats();
  for(int z=last+1; z<p; z++){
    if(!((C>>z)&1)) continue;
    /* bound */
    u128 Cz = C>>(z); int rem = pc(Cz);
    if(kmin==0 && k+rem<=best) return;
    if(kmin>0 && k+rem<kmin) return;
    /* add z */
    u128 N=C;
    A[k++]=z;
    for(int i=0;i<k;i++){ int a=A[i];
      for(int t=0;t<nT;t++){
        N&=~bit(T[t]+2*z-a); N&=~bit(T[t]+2*a-z);      /* new elt as x */
        N&=~bit((long)h*(z+a-T[t])%p + 0);            /* new elt as y: 2u = z+a-t */
        N&=~bit(z+T[t]); N&=~bit(z-T[t]);              /* new elt as x,y */
      }
    }
    for(int t=0;t<nT;t++){ N&=~bit((long)h*(((T[t]%p)+p)%p)%p + z); } /* 2u-2z = t */
    N&=~bit(z);
    rec(N, z);
    k--;
  }
}
int main(int argc,char**argv){
  p=atoi(argv[1]); mode=argc>2?atoi(argv[2]):0; kmin=argc>3?atoi(argv[3]):0;
  h=(p+1)/2; full=(one<<p)-1;
  if(mode==0){ T[0]=1;T[1]=2;T[2]=-1;T[3]=-2;nT=4;} else {T[0]=1;T[1]=2;nT=2;}
  for(int i=0;i<64;i++){mn_r[i]=mn_g[i]=mn_u[i]=1<<20;}
  /* start with A={0} */
  u128 C=0; A[k++]=0; for(int z=1;z<p;z++){ A[k++]=z; if(check()) C|=one<<z; k--; }
  if(0){
  for(int t=0;t<nT;t++){ C&=~bit(T[t]); C&=~bit(-T[t]); C&=~bit((long)h*(((T[t]%p)+p)%p)%p); C&=~bit(-(long)h*(((T[t]%p)+p)%p)%p); C&=~bit((long)h*((p-T[t]%p)%p)%p); }
  }
  rec(C,0);
  printf("p=%d mode=%d max|A|=%d  floor((p+3)/6)=%d  p/5=%.2f\n",p,mode,best,(p+3)/6,p/5.0);
  if(kmin>0) for(int i=kmin;i<=best;i++) printf("  k=%d sets(x k)=%ld  min(|2A|-2k)=%d  min(|2.A+T|-%dk)=%d  min(|2A|+|2.A+T|-%dk)=%d\n",
     i,cnt[i],mn_r[i],nT,mn_g[i],nT+2,mn_u[i]);
  return 0;
}

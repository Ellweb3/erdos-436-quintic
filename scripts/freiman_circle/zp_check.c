/* zp_check.c -- exhaustive checks in Z/p (p < 64), stdlib only.
 * Enumerates all A subset Z/p with |A| = k and {0,1} in A (every set with |A|>=2
 * is affinely equivalent to one of these; all properties tested are affine-invariant).
 *  conj : counts sets with |2A| = 2k+r <= min(3k-4, p-r-4), 2A != Z/p, that FAIL the
 *         3k-4 conclusion "exists q: q^{-1}A in an interval of length <= k+r+1 and
 *         q^{-1}(2A) contains an interval of length >= 2k-1" (CGG Conjecture 1.2).
 *  adm  : sets admissible for some delta != 0 (no a+c-2b in {delta, 2delta}); reports
 *         max admissible k, and among admissible sets with 6k > p+3 counts those with
 *         |2A| <= 3k-4 that SATISFY the 3k-4 conclusion (Lemma 3.1 predicts 0).
 * usage: ./zp_check p k
 */
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
typedef uint64_t u64;
static int p, k;
static u64 full;
static u64 rot(u64 m, int s){ s%=p; if(s<0)s+=p; if(!s) return m; return ((m<<s)|(m>>(p-s)))&full; }
static int inv(int a){ for(int x=1;x<p;x++) if((long)a*x%p==1) return x; return -1; }
static u64 dil(u64 m,int u){ u64 r=0; for(int i=0;i<p;i++) if(m>>i&1) r|=1ULL<<((long)i*u%p); return r; }
/* shortest cyclic interval covering m */
static int cover(u64 m){ int best=p; int pts[64],n=0; for(int i=0;i<p;i++) if(m>>i&1) pts[n++]=i;
  if(n==0) return 0; int maxgap=0; for(int i=0;i<n;i++){int g=(i+1<n?pts[i+1]:pts[0]+p)-pts[i]; if(g>maxgap)maxgap=g;}
  best=p-maxgap+1; return best; }
static int longest_run(u64 m){ if(m==full) return p; int best=0,cur=0; for(int t=0;t<2*p;t++){ if(m>>(t%p)&1){cur++; if(cur>best)best=cur;} else cur=0;} return best>p?p:best; }
static int conclusion(u64 A,u64 S2,int r){
  for(int q=1;q<p;q++){ int u=inv(q); u64 Ad=dil(A,u), Sd=dil(S2,u);
    if(cover(Ad)<=k+r+1 && longest_run(Sd)>=2*k-1) return 1; }
  return 0; }
int main(int argc,char**argv){
  p=atoi(argv[1]); k=atoi(argv[2]); full=(p==64)?~0ULL:((1ULL<<p)-1);
  int idx[64]; long nsets=0, conj_hyp=0, conj_fail=0, adm=0, adm_big=0, adm_big_3k4=0, adm_big_concl=0;
  int m=k-2; for(int i=0;i<m;i++) idx[i]=2+i;
  while(1){
    u64 A=3ULL; for(int i=0;i<m;i++) A|=1ULL<<idx[i];
    nsets++;
    u64 S2=0; for(int i=0;i<p;i++) if(A>>i&1) S2|=rot(A,i);
    int s2=__builtin_popcountll(S2), r=s2-2*k;
    if(S2!=full && s2<=3*k-4 && s2<=p-r-4){ conj_hyp++; if(!conclusion(A,S2,r)) conj_fail++; }
    /* Sigma = 2A - 2.A */
    u64 Sig=0; for(int b=0;b<p;b++) if(A>>b&1) Sig|=rot(S2,-(2*b)%p);
    int ok=0; for(int d=1;d<p && !ok;d++) if(!(Sig>>d&1) && !(Sig>>((2*d)%p)&1)) ok=1;
    if(ok){ adm++; if(6*k>p+3){ adm_big++; if(s2<=3*k-4){ adm_big_3k4++; if(conclusion(A,S2,r)) adm_big_concl++; } } }
    int i=m-1; while(i>=0 && idx[i]==p-m+i) i--; if(i<0) break; idx[i]++; for(int j=i+1;j<m;j++) idx[j]=idx[j-1]+1;
    if(m==0) break;
  }
  printf("p=%d k=%d sets=%ld | conj: hyp=%ld FAIL=%ld | adm=%ld adm(6k>p+3)=%ld of which |2A|<=3k-4: %ld, satisfying 3k-4 conclusion: %ld\n",
    p,k,nsets,conj_hyp,conj_fail,adm,adm_big,adm_big_3k4,adm_big_concl);
  return 0; }

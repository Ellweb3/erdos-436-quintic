/* wcover.c -- for admissible A in Z/p (exact twists T={+-1,+-2}, delta=1 WLOG, 0 in A, |A|>=kmin):
 * W := A+A-2.A (never contains T). Let t(A) := max over q in [1,(p-1)/2] of the largest t with
 * q*[-t,t] contained in W.  Lemma 3.1's mechanism is "t(A) >= 2k-2" (then 1 = q*j, |j|>2k-2 ... gives 6k<=p+3).
 * Reports per k: number of sets (x k translates), min t(A), and min (t(A) - (2k-2)).
 * usage: ./wcover p kmin */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static int p,kmin,A[64],k=0; static char forb[256];
static long cnt[64]; static int mint[64];
static int ok_add(int z){ A[k]=z; int n=k+1;
  for(int i=0;i<n;i++) for(int j=i;j<n;j++){ int s=A[i]+A[j];
    for(int l=0;l<n;l++){ if(i!=k&&j!=k&&l!=k) continue; if(forb[((s-2*A[l])%p+2*p)%p]) return 0; } }
  return 1; }
static void stats(void){
  static char W[256]; memset(W,0,p);
  for(int i=0;i<k;i++) for(int j=0;j<k;j++) for(int l=0;l<k;l++) W[((A[i]+A[j]-2*A[l])%p+2*p)%p]=1;
  int best=0; for(int q=1;q<=(p-1)/2;q++){ int t=0; while(t<p/2 && W[(long)q*(t+1)%p] && W[((p-(long)q*(t+1)%p))%p]) t++; if(t>best) best=t; }
  cnt[k]++; if(best<mint[k]) mint[k]=best; }
static void rec(int *C,int nc){
  if(k>=kmin) stats();
  for(int t=0;t<nc;t++){ if(k+(nc-t)<kmin) return; int z=C[t]; A[k++]=z;
    int *N=malloc(sizeof(int)*nc),nn=0; for(int u=t+1;u<nc;u++) if(ok_add(C[u])) N[nn++]=C[u];
    rec(N,nn); free(N); k--; } }
int main(int c,char**v){ p=atoi(v[1]); kmin=atoi(v[2]); forb[1]=forb[2]=forb[p-1]=forb[p-2]=1;
  for(int i=0;i<64;i++) mint[i]=1<<20;
  A[k++]=0; int *C=malloc(sizeof(int)*p),nc=0; for(int z=1;z<p;z++) if(ok_add(z)) C[nc++]=z;
  rec(C,nc);
  for(int i=kmin;i<64;i++) if(cnt[i]) printf("p=%d k=%d sets=%ld min t(A)=%d  2k-2=%d  min(t-(2k-2))=%d\n",p,i,cnt[i],mint[i],2*i-2,mint[i]-(2*i-2));
  return 0; }

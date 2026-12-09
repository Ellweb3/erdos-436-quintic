/* maxadm_big.c -- max admissible |A| in Z/p, exact twists T={+-1,+-2} (delta=1 WLOG), p < 512.
 * Same branch and bound as maxadm.c but candidates are recomputed by direct admissibility
 * test of A u {z} (no incremental formulas), and the bound is k + #candidates.
 * usage: ./maxadm_big p */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static int p, best=0, A[128], k=0;
static char forb[512]; /* forb[v]=1 iff v in T mod p */
static int ok_add(int z){ /* is A u {z} admissible, given A admissible */
  A[k]=z; int n=k+1;
  for(int i=0;i<n;i++) for(int j=i;j<n;j++){ int s=A[i]+A[j];
    for(int l=0;l<n;l++){ if(i!=k && j!=k && l!=k) continue; int v=((s-2*A[l])%p+2*p)%p; if(forb[v]) return 0; } }
  return 1; }
static void rec(int *C,int nc){
  if(k>best){ best=k; }
  for(int t=0;t<nc;t++){
    if(k+(nc-t)<=best) return;
    int z=C[t]; A[k++]=z;
    int *N=malloc(sizeof(int)*nc), nn=0;
    for(int u=t+1;u<nc;u++) if(ok_add(C[u])) N[nn++]=C[u];
    rec(N,nn); free(N); k--;
  }
}
int main(int c,char**v){ p=atoi(v[1]); memset(forb,0,sizeof forb);
  forb[1%p]=forb[2%p]=forb[p-1]=forb[p-2]=1;
  A[k++]=0; int *C=malloc(sizeof(int)*p), nc=0; for(int z=1;z<p;z++) if(ok_add(z)) C[nc++]=z;
  rec(C,nc);
  printf("p=%d max|A|=%d floor((p+3)/6)=%d %s\n",p,best,(p+3)/6, best==(p+3)/6?"":"  <-- DIFFERS");
  return 0; }

/* enum_near.c -- enumerate admissible A in Z/p (exact twists T={+-1,+-2}, delta=1 WLOG),
 * containing 0, of size >= kmin; classify each: s=|A+A|, L=min over q of the length of the
 * shortest AP of difference q covering A, and also beta2 := max_u |A ∩ (A+u)| (largest
 * self-overlap of a translate), and whether |A+A| <= 3k-4.
 * Output histogram lines:  k s L  count   (counts include the k translates placing each elt at 0)
 * usage: ./enum_near p kmin  (p < 128) */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef unsigned __int128 u128;
static int p,kmin,h,T[4]={1,2,-1,-2},nT=4; static u128 one=1;
static int A[64],k=0; static long hist[64][128][128];
static u128 bit(int x){ x%=p; if(x<0)x+=p; return one<<x; }
static int pc(u128 m){ return __builtin_popcountll((unsigned long long)m)+__builtin_popcountll((unsigned long long)(m>>64)); }
static int check(void){ for(int i=0;i<k;i++)for(int j=0;j<k;j++)for(int l=0;l<k;l++){int v=((A[i]+A[j]-2*A[l])%p+2*p)%p; for(int t=0;t<nT;t++) if(v==((T[t]%p)+p)%p) return 0;} return 1; }
static int coverlen(int q){ /* shortest AP diff q covering A: map a -> a*q^{-1}, cyclic cover */
  int inv=1; while((long)inv*q%p!=1) inv++;
  static char m[128]; memset(m,0,p); for(int i=0;i<k;i++) m[(long)A[i]*inv%p]=1;
  int maxgap=0,first=-1,prev=-1; for(int i=0;i<p;i++) if(m[i]){ if(first<0) first=i; else if(i-prev>maxgap) maxgap=i-prev; prev=i; }
  int g=first+p-prev; if(g>maxgap) maxgap=g; return p-maxgap+1; }
static void stats(void){
  u128 S=0; for(int i=0;i<k;i++) for(int j=i;j<k;j++) S|=bit(A[i]+A[j]);
  int s=pc(S); int L=p; for(int q=1;q<=(p-1)/2;q++){ int c=coverlen(q); if(c<L)L=c; }
  hist[k][s][L]++;
}
static void rec(u128 C,int last){
  if(k>=kmin) stats();
  for(int z=last+1;z<p;z++){ if(!((C>>z)&1)) continue;
    A[k++]=z; if(!check()){k--; continue;}
    u128 N=0; for(int w=z+1;w<p;w++) if((C>>w)&1){ A[k++]=w; if(check()) N|=one<<w; k--; }
    if(k+pc(N)>=kmin) rec(N,z); k--; }
}
int main(int c,char**v){ p=atoi(v[1]); kmin=atoi(v[2]); h=(p+1)/2;
  u128 C=0; A[k++]=0; for(int z=1;z<p;z++){A[k++]=z; if(check()) C|=one<<z; k--;}
  rec(C,0);
  for(int kk=kmin;kk<64;kk++) for(int s=0;s<128;s++) for(int L=0;L<128;L++) if(hist[kk][s][L])
    printf("p=%d k=%d |2A|=%d (2k+r, r=%d) minAPcover=%d (k+r+1=%d) count=%ld%s\n",p,kk,s,s-2*kk,L,s-kk+1,hist[kk][s][L], s<=3*kk-4?"":"  [|2A|>3k-4]");
  return 0; }

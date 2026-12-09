/* Independent segmented sieve for the record certificate (Table 1), written separately from verify.c
   by an AI review agent; shares no code with verify.c or the Rust tools. Labels are hard-coded below.
   Usage: ./verify_independent LO HI   -> prints the first run in [LO,HI] or 'none'.  Example (split into chunks for speed):
   ./verify_independent 1 2770035194 */
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <string.h>
static unsigned z[]={2,5,7,11,13,17,23,59,223,239,503,563,761,823,983,1193,1201,2689,8677,8693,10289,11159,15647,43201,78919,122887,589159,861089,948533,1043201,6763657};
static unsigned t[]={3109,4349,5987,19889,21019,124909,393739};
static int lab(unsigned p){for(unsigned i=0;i<sizeof z/4;i++)if(z[i]==p)return 0;for(unsigned i=0;i<sizeof t/4;i++)if(t[i]==p)return 2;return 1;}
int main(int c,char**v){uint64_t lo=strtoull(v[1],0,10),hi=strtoull(v[2],0,10);
 int P=0; static unsigned pr[10000]; static char lp[10000]; char *s=calloc(60000,1);
 for(int i=2;i<60000;i++)if(!s[i]){ if((uint64_t)i*i<=hi+3){pr[P]=i;lp[P]=lab(i);P++;} for(int j=2*i;j<60000;j+=i)s[j]=1;}
 const uint64_t S=1<<22; uint32_t*rem=malloc(4*S); unsigned char*val=malloc(S);
 int prev2=-1,prev1=-1; // values at a-2,a-1
 for(uint64_t a=lo;a<hi+2;a+=S){uint64_t b=a+S; if(b>hi+2)b=hi+2; uint64_t L=b-a;
  for(uint64_t i=0;i<L;i++){rem[i]=(uint32_t)(a+i);val[i]=0;}
  for(int k=0;k<P;k++){uint64_t p=pr[k]; uint64_t st=((a+p-1)/p)*p; for(uint64_t m=st;m<b;m+=p){uint64_t i=m-a; uint32_t r=rem[i]; int e=0; do{r/=p;e++;}while(r%p==0); rem[i]=r; val[i]=(val[i]+e*lp[k])%5;}}
  for(uint64_t i=0;i<L;i++){int f=val[i]; if(rem[i]>1) f=(f+lab(rem[i]))%5;
   if(prev2==0&&prev1==0&&f==0){printf("run at %llu\n",(unsigned long long)(a+i-2));return 0;}
   prev2=prev1;prev1=f;}
 }
 printf("none in [%llu,%llu]\n",(unsigned long long)lo,(unsigned long long)hi);return 0;}

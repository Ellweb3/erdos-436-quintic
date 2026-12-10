/* Independent segmented sieve for the record certificate (Table 1), written separately from verify.c
   by an AI review agent; shares no code with verify.c or the Rust tools. Labels are hard-coded below.
   Usage: ./verify_independent LO HI   -> prints the first run in [LO,HI] or 'none'.  Example (split into chunks for speed):
   ./verify_independent 1 2770035194
   Optional third argument: a labels file (lines "p v", '#' comments; unlisted primes have label 1) that replaces the
   hard-coded table, e.g. ./verify_independent 1 HI verify/labels_record.txt. Arithmetic is 64-bit and the sieving primes
   are generated up to sqrt(HI+3), so ranges beyond 2^32 are handled. */
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <string.h>
static unsigned z[]={2,5,7,11,13,17,23,59,223,239,503,563,761,823,983,1193,1201,2689,8677,8693,10289,11159,15647,43201,78919,122887,589159,861089,948533,1043201,6763657};
static unsigned t[]={3109,4349,5987,19889,21019,124909,393739};
static uint64_t *fp; static int *fv; static size_t fn; /* labels from file, sorted by p */
static int lab(uint64_t p){
 if(fp){size_t a=0,b=fn;while(a<b){size_t m=(a+b)/2;if(fp[m]<p)a=m+1;else b=m;}return (a<fn&&fp[a]==p)?fv[a]:1;}
 for(unsigned i=0;i<sizeof z/4;i++)if(z[i]==p)return 0;for(unsigned i=0;i<sizeof t/4;i++)if(t[i]==p)return 2;return 1;}
static void load(const char*fname){FILE*f=fopen(fname,"r");if(!f){perror(fname);exit(2);}char ln[256];size_t cap=256;
 fp=malloc(cap*8);fv=malloc(cap*sizeof(int));
 while(fgets(ln,sizeof ln,f)){unsigned long long q;int v;if(ln[0]=='#')continue;if(sscanf(ln,"%llu %d",&q,&v)!=2)continue;
  if(fn==cap){cap*=2;fp=realloc(fp,cap*8);fv=realloc(fv,cap*sizeof(int));}
  size_t i=fn++;while(i>0&&fp[i-1]>q){fp[i]=fp[i-1];fv[i]=fv[i-1];i--;}fp[i]=q;fv[i]=((v%5)+5)%5;}
 fclose(f);}
int main(int c,char**v){uint64_t lo=strtoull(v[1],0,10),hi=strtoull(v[2],0,10); if(c>3)load(v[3]);
 uint64_t W=2; while(W*W<=hi+3)W++; W++;
 int P=0; unsigned *pr=malloc(4*W); char *lp=malloc(W); char *s=calloc(W,1);
 for(uint64_t i=2;i<W;i++)if(!s[i]){ if(i*i<=hi+3){pr[P]=(unsigned)i;lp[P]=lab(i);P++;} for(uint64_t j=2*i;j<W;j+=i)s[j]=1;}
 const uint64_t S=1<<22; uint64_t*rem=malloc(8*S); unsigned char*val=malloc(S);
 int prev2=-1,prev1=-1; // values at a-2,a-1
 for(uint64_t a=lo;a<hi+2;a+=S){uint64_t b=a+S; if(b>hi+2)b=hi+2; uint64_t L=b-a;
  for(uint64_t i=0;i<L;i++){rem[i]=a+i;val[i]=0;}
  for(int k=0;k<P;k++){uint64_t p=pr[k]; uint64_t st=((a+p-1)/p)*p; for(uint64_t m=st;m<b;m+=p){uint64_t i=m-a; uint64_t r=rem[i]; int e=0; do{r/=p;e++;}while(r%p==0); rem[i]=r; val[i]=(val[i]+e*lp[k])%5;}}
  for(uint64_t i=0;i<L;i++){int f=val[i]; if(rem[i]>1) f=(f+lab(rem[i]))%5;
   if(prev2==0&&prev1==0&&f==0){printf("run at %llu\n",(unsigned long long)(a+i-2));return 0;}
   prev2=prev1;prev1=f;}
 }
 printf("none in [%llu,%llu]\n",(unsigned long long)lo,(unsigned long long)hi);return 0;}

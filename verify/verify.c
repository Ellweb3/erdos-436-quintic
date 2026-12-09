/* Independent verifier for the Erdős #436 lower bound certificate.
 * Reads a labeling of primes: lines "p v" (label v in Z/5); every prime not listed has label `default`.
 * label(n) = sum over prime powers p^e || n of e*label(p) mod 5 (completely additive).
 * Checks that the first r >= 1 with label(r)=label(r+1)=label(r+2)=0 is exactly R.
 * Usage: ./verify labels.txt R [default=1]
 * Independent of the Rust code: plain segmented sieve, single thread, 64-bit arithmetic. */
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <string.h>
#include <math.h>

typedef struct { uint64_t p; int v; } PL;
static PL *tab; static size_t ntab;
static int cmp(const void *a, const void *b) { uint64_t x = ((PL*)a)->p, y = ((PL*)b)->p; return x < y ? -1 : x > y; }
static int deflab = 1;
static int lab(uint64_t p) {
    size_t lo = 0, hi = ntab;
    while (lo < hi) { size_t mid = (lo + hi) / 2; if (tab[mid].p < p) lo = mid + 1; else hi = mid; }
    return (lo < ntab && tab[lo].p == p) ? tab[lo].v : deflab;
}
int main(int argc, char **argv) {
    if (argc < 3) { fprintf(stderr, "usage: verify labels.txt R [default]\n"); return 2; }
    FILE *f = fopen(argv[1], "r"); if (!f) { perror("labels"); return 2; }
    uint64_t R = strtoull(argv[2], 0, 10); if (argc > 3) deflab = atoi(argv[3]);
    size_t cap = 1024; tab = malloc(cap * sizeof(PL)); char line[256];
    while (fgets(line, sizeof line, f)) { if (line[0] == '#') continue; unsigned long long p; int v;
        if (sscanf(line, "%llu %d", &p, &v) == 2) { if (ntab == cap) { cap *= 2; tab = realloc(tab, cap * sizeof(PL)); } tab[ntab].p = p; tab[ntab].v = ((v % 5) + 5) % 5; ntab++; } }
    qsort(tab, ntab, sizeof(PL), cmp);
    uint64_t hi = R + 2, sq = (uint64_t)sqrtl((long double)hi) + 2;
    char *comp = calloc(sq + 1, 1); uint64_t *pr = malloc(sizeof(uint64_t) * (sq + 1)); int *pl = malloc(sizeof(int) * (sq + 1)); size_t np = 0;
    for (uint64_t i = 2; i <= sq; i++) if (!comp[i]) { pr[np] = i; pl[np] = lab(i); np++; for (uint64_t j = i * i; j <= sq; j += i) comp[j] = 1; }
    const uint64_t SEG = 1u << 22;
    uint64_t *rem = malloc(SEG * sizeof(uint64_t)); unsigned char *c = malloc(SEG);
    int run = 0; uint64_t found = 0;
    for (uint64_t lo = 1; lo <= hi && !found; lo += SEG) {
        uint64_t len = (hi - lo + 1 < SEG) ? hi - lo + 1 : SEG;
        for (uint64_t i = 0; i < len; i++) { rem[i] = lo + i; c[i] = 0; }
        for (size_t k = 0; k < np; k++) { uint64_t p = pr[k]; if (p * p > lo + len) break;
            uint64_t s = ((lo + p - 1) / p) * p;
            for (uint64_t x = s; x < lo + len; x += p) { uint64_t i = x - lo; int e = 0; while (rem[i] % p == 0) { rem[i] /= p; e++; } c[i] = (c[i] + e * pl[k]) % 5; } }
        for (uint64_t i = 0; i < len; i++) {
            int v = c[i]; if (rem[i] > 1) v = (v + lab(rem[i])) % 5;
            if (v == 0) { if (++run >= 3) { found = lo + i - 2; break; } } else run = 0;
        }
        if (((lo - 1) / SEG) % 64 == 0) { fprintf(stderr, "  checked up to %llu\n", (unsigned long long)(lo + len - 1)); }
    }
    if (found == R) { printf("OK: first run of three consecutive zero labels starts at r = %llu\n", (unsigned long long)found); return 0; }
    printf("MISMATCH: first run at %llu, expected %llu\n", (unsigned long long)found, (unsigned long long)R); return 1;
}

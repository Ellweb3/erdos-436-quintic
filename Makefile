# Erdős #436 — reproduce everything
.PHONY: all build verify reproduce lean paper clean rust-search search

all: build verify

build:            ## all Rust tools (release): Λ(5,3) search + exact searches (search/)
	cargo build --release --workspace

verify/verify: verify/verify.c
	cc -O3 -o verify/verify verify/verify.c -lm

verify: verify/verify   ## independent C check of both certificates (~1 min)
	./verify/verify verify/labels_base.txt   1093540437
	./verify/verify verify/labels_record_2770035192.txt 2770035192
	./verify/verify verify/labels_record.txt 3669607237

reproduce: build  ## reproduce classical values with the LLMS-style constraint search
	./target/release/csp k=3 m=3 P=1000 N=23532 | tail -1
	./target/release/csp k=5 m=2 P=1000 N=7888  | tail -1
	./target/release/csp k=4 m=2 P=1000 N=1224  | tail -1

search:           ## exact searches of docs/ (Rust, multithreaded): target/release/{cells,cells2d,alpha,maxadm,maxadm_big,wcover,enum_near,enum_max,zp_check}
	cargo build --release -p erdos436-search

rust-search: search  ## + quick bit-for-bit check against the C reference programs in scripts/
	scripts/rust_port/validate.sh quick

lean:             ## build and check the Lean proofs
	cd lean && lake exe cache get && lake build

paper:            ## compile the preprint (needs tectonic or latexmk)
	cd paper && (tectonic erdos436.tex || latexmk -pdf erdos436.tex)

clean:
	cargo clean; rm -f verify/verify paper/*.pdf paper/*.aux paper/*.log

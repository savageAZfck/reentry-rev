SHELL := /bin/bash
ROOT := $(CURDIR)
COYOTE ?= $(HOME)/coyote-apple/target/release/coyote-apple
FFMPEG ?= $(shell command -v ffmpeg 2>/dev/null)
ifeq ($(strip $(FFMPEG)),)
FFMPEG := $(firstword $(wildcard $(HOME)/Library/*/*/lib/*/site-packages/imageio_ffmpeg/binaries/ffmpeg-*))
endif

.PHONY: all build gen demo prove prove_hypersonic_entry prove_blackout_rewind prove_tps_revtrain \
        prove_range_verify prove_corridor_mesh prove_ane_latency prove_verilog \
        prove_operational prove_demo clean

all: prove

build:
	mkdir -p build artifacts/ane artifacts/verilog artifacts/logs artifacts/certs
	rustc -O tools/gen_reentry.rs -o build/gen_reentry
	rustc -O tools/reentry_witness.rs -o build/reentry_witness
	rustc -O --edition 2021 tools/hifi_entry.rs -o build/hifi_entry
	rustc -O demo/render.rs -o build/render
	cd tools/ane_reentry && cargo build --release --offline
	cd tools/verilog_export && cargo build --release --offline
	chmod +x tests/*.sh

gen: build
	./build/gen_reentry "$(ROOT)" > /dev/null

demo: build
	mkdir -p demo
	FFMPEG="$(FFMPEG)" ./build/render demo/reentry_rev_showcase.mp4
	@if [ -n "$(FFMPEG)" ]; then FFMPEG="$(FFMPEG)" bash tests/prove_demo.sh; else echo "ffmpeg not found; set FFMPEG"; exit 1; fi

prove_hypersonic_entry: build
	COYOTE="$(COYOTE)" bash tests/prove_hypersonic_entry.sh

prove_blackout_rewind: build
	COYOTE="$(COYOTE)" bash tests/prove_blackout_rewind.sh

prove_tps_revtrain: build
	COYOTE="$(COYOTE)" bash tests/prove_tps_revtrain.sh

prove_range_verify: build
	COYOTE="$(COYOTE)" bash tests/prove_range_verify.sh

prove_corridor_mesh: build
	COYOTE="$(COYOTE)" bash tests/prove_corridor_mesh.sh

prove_ane_latency: build
	COYOTE="$(COYOTE)" bash tests/prove_ane_latency.sh

prove_verilog: build
	COYOTE="$(COYOTE)" bash tests/prove_verilog.sh

prove_operational: build
	COYOTE="$(COYOTE)" bash tests/prove_operational.sh

prove_demo: build
	COYOTE="$(COYOTE)" bash tests/prove_demo.sh

prove: prove_hypersonic_entry prove_blackout_rewind prove_tps_revtrain prove_range_verify \
       prove_corridor_mesh prove_ane_latency prove_verilog prove_operational demo
	@echo "ALL REENTRY-REV HARNESSES PASS"

clean:
	rm -rf build artifacts

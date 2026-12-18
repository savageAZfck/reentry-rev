# reentry-rev

Exact-reversible hypersonic atmospheric reentry, ablative thermal protection fitting, plasma-sheath blackout rewind, and blind range-safety corridor verification in pure `coyote-apple` (`.cy`) and Rust.

Zero Python. Zero CoreML. Zero external scientific libraries. Every reversible kernel passes `coyote-apple check`, `revcheck` with `max|Δ| 0.000000`, `rev_emit` with `garbage_bits_max 0` and `landauer_floor_joules 0.0`, structural Verilog with one `assign` per gate, and bit-exact three-plane parity (`Verilog sim == Coyote VM == HWX/e5rt ANE`).

## Quick start

```sh
make build    # build generator, witness checker, operational entry physics, renderer, ANE and Verilog tools
make gen      # regenerate all .cy modules, fixtures and the 4 MiB constant TPS state
make demo     # render and decode-check demo/reentry_rev_showcase_4k60.mp4 (3840x2160 60 fps, 30 s, AAC)
make demo_1080 # render and decode-check the compact demo/reentry_rev_showcase.mp4 (1080p30, 30 s)
make prove    # run every fail-closed harness and render the 4K60 demo
```

`COYOTE` overrides the `coyote-apple` binary path (default `$HOME/coyote-apple/target/release/coyote-apple`). `FFMPEG` overrides the demo encoder path.

## Proof targets

```sh
make prove_hypersonic_entry  # 3D extended phase space, predictor-corrector bank, thermal corridor, ANE parity
make prove_blackout_rewind   # 8-cell plasma sheath, RF gate, zero-checkpoint trigger rewind, ANE parity
make prove_tps_revtrain      # adjoint TPS/density fit, 4 MiB constant state, exact unlearn, ANE parity
make prove_range_verify      # enc_rev corridor screening, zero collisions, DP budget, ANE parity
make prove_corridor_mesh     # 512-cell corridor shards, SHA-256 mutual witness, single-bit tamper
make prove_ane_latency       # single-tick <150 us and 10,000-tick p99 <150 us wired-IOSurface ANE bench
make prove_verilog           # structural Verilog 1 assign/gate, Landauer 0, Verilog==VM==ANE parity
make prove_operational       # RK4 3-DOF US76 entry, Sutton-Graves/Tauber-Sutton heating, predictor-corrector
make demo                    # render and decode-check demo/reentry_rev_showcase_4k60.mp4 (4K60, 30 s, AAC)
make demo_1080               # render and decode-check demo/reentry_rev_showcase.mp4 (1080p30, 30 s)
make prove_demo_hq           # decode-check the 4K60 showcase film
make prove_demo              # decode-check the 1080p30 showcase film
make prove                   # all of the above
```

## Core modules

| Path | Purpose |
| --- | --- |
| `src/hypersonic_entry.cy` | Exact integer 3D extended phase-space entry state with `entry_step` and `entry_corrector`. Preserves the discrete quadratic energy exactly (`energy_step_delta 0`, `energy_corrector_delta 0`, `energy_drift 0`) and rewinds 48 predictor-corrector ticks with `stored_snapshots 0` and `rewind_max_delta 0`. Host receipts track the bank predictor-corrector convergence (`42 km -> 2 km`) and the 90 kPa / 5 MW/m² corridor limits. |
| `src/blackout_rewind.cy` | 3D 2x2x2 plasma sheath with electron-density, plasma-frequency, RF-link and antenna cells. Applies a reversible `antenna_gate`, records the RF minimum cell at blackout onset tick 13, rewinds 11 ticks to the trigger cell `(1,0,0)` with `rewind_trigger_match 1`, then rewinds bit-exact to entry with `stored_snapshots 0`. |
| `src/tps_revtrain.cy` | Constant-memory (4 MiB) TPS revtrain cross-section/recession and upper-atmosphere density-shear fitter: thermocouple/IMU alignment, SALC encoding, Tikhonov + blocky TV regularization, exact `uncall` unlearning with `unlearn_max_delta 0` and restored birth TPS parameters. |
| `src/range_verify.cy` | Yao garbled-circuit (`enc_rev`) blind range-safety screening over 40 fields. Computes encrypted impact-footprint and safety-corridor accumulators, verifies the footprint stays inside the cleared corridor without printing classified mass, L/D or guidance classes, with zero wrong-key collisions and fail-closed DP budget gates (`@dp`). |
| `src/corridor_mesh.cy` | 512-cell entry corridor grid split across two mutually SHA-256 witnessed shards (256 lanes each) with a translation-invariant 32-lane seam update and single-bit tamper detection. |

## Tools and verification

| Path | Purpose |
| --- | --- |
| `tools/gen_reentry.rs` | Deterministic pure-Rust generator for every `.cy` file, ANE matrix/init fixture, Verilog vector fixture, VM wrapper and `examples/tps_revtrain_constant_state.bin` (4 MiB). |
| `tools/hifi_entry.rs` | Operational pure-Rust physics engine: RK4 3-DOF spherical entry, US Standard Atmosphere 1976, Sutton-Graves convective + Tauber-Sutton radiative stagnation heating, numerical predictor-corrector bank guidance with secant range prediction, q-bar/heat-flux corridor guard, bank reversals, and effective-heat-of-ablation TPS recession. |
| `tools/ane_reentry/` | Bare `HWX/e5rt` builder, single-tick parity runner, 10,000-tick wired-IOSurface latency benchmark, and 4 MiB constant-state wall checker. |
| `tools/verilog_export/` | Structural Verilog emitter with one `assign` per gate, gate-netlist simulator and Landauer energy certificate generator (`garbage_bits_max 0`, `landauer_floor_joules 0.0`). |
| `tools/reentry_witness.rs` | Pure-Rust SHA-256 mutual witness verifier and single-bit tamper check for the two corridor-mesh shards. |
| `demo/render_hq.rs`, `demo/hq/`, `demo/fonts/` | Pure-Rust 4K60 30-second four-scene cinematic renderer with real font atlases, antialiased primitives and a procedural 48 kHz stereo soundtrack, producing `demo/reentry_rev_showcase_4k60.mp4`. |
| `demo/render.rs`, `demo/gfx.rs`, `demo/scenes.rs` | Pure-Rust 1080p30 30-second four-scene compact renderer producing `demo/reentry_rev_showcase.mp4` through `ffmpeg`. |
| `tests/prove_*.sh` | Fail-closed harnesses run by `make prove`. |

## Measured receipts

Recorded from this machine. Values come from the logs under `artifacts/`.

### Reversible kernels and three-plane parity

| Kernel / function | Rev pairs | Gates | Parity fields | Single-tick ANE latency |
| --- | ---: | ---: | ---: | ---: |
| `hypersonic_entry` `entry_step` (+ `entry_corrector`) | 2 | 122,818 | 32 | 42.500 µs |
| `blackout_rewind` `blackout_step` (+ `antenna_gate`) | 2 | 188,360 | 40 | 43.916 µs |
| `tps_revtrain` `tps_revtrain_step` (+ 3 sub-steps) | 4 | 43,341 | 24 | 46.000 µs |
| `range_verify` `corridor_eval` (+ `safety_release`) | 2 | 53,308 | 40 | 45.625 µs |
| `corridor_mesh` `shard_a_step` | 2 | 232,320 | 256 | 44.541 µs |
| `corridor_mesh` `shard_b_step` | 2 | 232,320 | 256 | 42.625 µs |

All kernels: `revcheck max|Δ| 0.000000`, `rev_emit garbage_bits_max 0`, `landauer_floor_joules 0.0`, structural Verilog `assign_per_gate=1`, zero behavioral constructs, and bit-exact `Verilog sim == Coyote VM == HWX/e5rt ANE`.

### 10,000-tick wired-IOSurface ANE benchmark

`hypersonic_entry` closed-loop feedback, direct `e5rt` precompiled `.hwx`, wired IOSurfaces, 1,024-lane padded tile:

| Cold `.hwx` load | min | p50 | p95 | p99 | max | Gate |
| ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 9,144.792 µs | 69.292 µs | 85.625 µs | 121.583 µs | 131.167 µs | 158.625 µs | `< 150 µs` p99 |

### Operational entry physics

`make prove_operational` runs `tools/hifi_entry.rs` over a 2,200 km lifting entry:

```text
initial_altitude_km 100.000
initial_velocity_m_s 7800.000
initial_mach 27.948
initial_gamma_deg -5.500
ld_ratio 0.920
ballistic_coefficient_kg_m2 1100.000
nose_radius_m 1.000
flight_time_s 651.000
downrange_km 2200.000
crossrange_km -2.854
target_downrange_km 2200.000
impact_miss_km 2.854
peak_qbar_pa 64490.812       (altitude 42.033 km)
peak_heat_flux_w_m2 4060887.642
peak_convective_w_m2 2900634.030
peak_radiative_w_m2 1160253.612
peak_gload 5.978
heat_load_mj_m2 402.733
tps_recession_mm 35.798
max_bank_deg 59.346
min_bank_deg 45.000
bank_reversals 14
guidance_cycles 131
predictor_updates 524
qbar_corridor_ok 1
thermal_corridor_ok 1
range_corridor_ok 1
all_corridors_ok 1
```

Heating law: Sutton-Graves `q_conv = 1.7415e-4 sqrt(rho/Rn) V^3`, plus a Tauber-Sutton-type radiative term capped at the lower of its raw correlation and 40% of convective heating. TPS recession uses an effective heat of ablation of 25 MJ/kg and an ablator density of 450 kg/m³. The predictor-corrector re-predicts terminal range by RK4 at every 5 s guidance cycle and solvers for bank magnitude by secant iteration, with bank reversals for crossrange and a corridor guard that lowers bank magnitude near the q-bar/heat-flux limits.

### Encrypted range safety and TPS revtrain

```text
ENC_REV: corridor_eval   53,308 gates / 596,552 wrong-key probes / collisions=0
         safety_release  16,102 gates / 175,404 wrong-key probes / collisions=0
         faithful=true inverse_labels=true
DP:      corridor_release randomized_response ε=0.5, 3 releases,
         composed ε=1.500000 δ=0.000e0 ≤ budget ε=2/δ=1e-9
         over-budget ε=1 fails closed (rc=1)
ENC:     40 fields, footprint_acc=(32,40) < corridor_acc=(48,72),
         margin=(-96,-64,-92), corridor_inside=1,
         vehicle_class=4, range_id=17, seal_ok=1,
         classified mass/L-D/guidance classes never printed,
         rewind_max_delta=0

TPS:     4 MiB constant live state (2,097,152 fp16 entries) loaded on wired e5rt graph
         revtrain chain 24, tape 0 context bits, recovered bit-exact
         garbage 0 bits, Landauer 0.000e0 J
         adjoint cost 180 -> 12, cycle skips 4 -> 0, reg_norm 192,
         edge sharpness 2 -> 26, birth TPS parameters restored, unlearn_max_delta 0

MESH:    512 corridor cells, 2 shards x 256 lanes, 32-lane seam,
         seam_state_max_delta 0, SHA-256 mutual witness verified,
         single_bit_tamper_detected 1, rewind_max_delta 0

DEMO:    demo/reentry_rev_showcase_4k60.mp4, 3840x2160 H.264 High CRF 15, 60 fps,
         30 s, 1800 frames, AAC 48 kHz stereo, four 7.5 s scenes, 20,810,943 bytes,
         decode-checked by prove_demo_hq
DEMO1080: demo/reentry_rev_showcase.mp4, 1920x1080 H.264 High CRF 10, 30 fps,
         30 s, 900 frames, four 7.5 s scenes, decode-checked by prove_demo
```

## Demo film

`demo/reentry_rev_showcase_4k60.mp4` is the primary proof film: 3840x2160, H.264 High, 60 fps, 30 seconds, AAC 48 kHz stereo, with real font atlases, antialiased primitives and a procedural soundtrack. `make demo` renders it with the pure-Rust renderer (`demo/render_hq.rs`, `demo/hq/`) and pipes raw RGB frames to `ffmpeg`; `tests/prove_demo_hq.sh` decode-checks resolution, codec, frame rate, duration, audio and size.

`demo/reentry_rev_showcase.mp4` is the compact 1920x1080, H.264, 30 fps, 30-second four-scene cut, rendered by `make demo_1080` and checked by `tests/prove_demo.sh`.

1. **Scene 01 — Hypersonic Entry Guidance** — Mach 27.95 at 7.8 km/s, peak q-bar 64.5 kPa, peak heating 4.06 MW/m2, 2.854 km miss over a 2,200 km range, and 43.0 us ANE single-tick latency.
2. **Scene 02 — Encrypted Range & Corridor Screening** — 40-field `enc_rev` garbled circuit, 53,308 gates, zero wrong-key collisions, footprint inside the cleared corridor, and DP ε=1.5 within budget ε=2.0 with fail-closed over-budget behavior.
3. **Scene 03 — Plasma Blackout Guidance & TPS Ablation** — 8-cell plasma sheath, RF blackout window, 35.798 mm TPS recession, 43,341-gate TPS revtrain, and 4 MiB constant-memory state.
4. **Scene 04 — Zero-Checkpoint Blackout Rewind** — zero stored snapshots, trigger cell `(1, 0, 0)`, trigger tick 13, and `MAX DELTA = 0.000000`.

## Theoretical grounding

1. **Fully numerical predictor-corrector entry guidance** — `tools/hifi_entry.rs` implements the Lu (2014) numerical predictor-corrector structure: at each guidance cycle it integrates the entry equations forward under a bank candidate, forms the terminal range error, and updates the bank magnitude by secant iteration until the predicted range matches the target. Bank reversals steer crossrange; a q-bar/heat-flux corridor guard reduces bank magnitude near thermal limits. `src/hypersonic_entry.cy` carries the reversible integer guidance state and `entry_corrector` step with an exact discrete quadratic invariant.
2. **Symplectic extended-phase-space entry and stagnation heating** — `src/hypersonic_entry.cy` embeds position, velocity, aerodynamic acceleration, atmospheric density, q-bar, stagnation heat flux, heat load and TPS state into one exact-integer reversible map (`entry_step`, `entry_corrector`). Every operation is a 90-degree rotation on a field pair, so the quadratic energy is conserved exactly (`energy_step_delta 0`, `energy_corrector_delta 0`, `energy_drift 0`) and the backward map is bit-exact (`revcheck max|Δ| 0.000000`). The operational heating receipt uses Sutton-Graves convective stagnation heating plus a radiative term.
3. **Constant-memory adjoint TPS and density-shear inversion** — `src/tps_revtrain.cy` fits eight TPS recession/density-shear cells from thermocouple and IMU observations with constant-memory reverse-time adjoint updates on a 4 MiB `HWX/e5rt` graph. SALC log-cosh encoding, cycle-skip-immune alignment and adaptive Tikhonov + blocky TV regularization are applied, and `uncall` unlearning restores the birth parameters bit-exact (`unlearn_max_delta 0`).
4. **Privacy-preserving range-safety corridor screening** — `src/range_verify.cy` lowers encrypted impact-footprint and corridor accumulation through `coyote-apple enc_rev` Yao garbled circuits. Classified mass, L/D and guidance classes stay inside the garbled circuit; only the corridor verdict is released under a randomized-response differential-privacy schedule that composes to ε=1.5 within the ε=2 budget and fails closed when the budget is exceeded.
5. **Logical reversibility and thermodynamic floor** — every kernel compiles to a zero-garbage reversible gate netlist; `rev_emit` and `verilog_export` report `garbage_bits_max 0` and `landauer_floor_joules 0.0` per Landauer (1961) and Bennett (1973).

## Honest scope

- The `.cy` kernels are exact-integer linear reversible maps with the stated invariants and receipts. Nonlinear hypersonic dynamics, US76 density layers, Sutton-Graves/Tauber-Sutton heating and the numerical predictor-corrector run in `tools/hifi_entry.rs` (pure Rust) and are measured by `make prove_operational`. The `.cy` kernels do not claim to execute floating-point RK4 integration.
- The plasma-sheath and blackout cells are lattice-state proxies. `blackout_rewind` proves exact reversible event localization at the trigger lane, not a first-principles plasma solver.
- The TPS adjoint cells are linear lattice-state fitting dynamics with the listed regularization receipts; the 35.798 mm recession receipt comes from the operational effective-ablation model in `tools/hifi_entry.rs`.
- `enc_rev` encrypts the reversible gate evaluation of `corridor_eval` and `safety_release`. The corridor finality boolean is a host post-process over the encrypted outputs, not a separately garbled nonlinear comparison.
- The generator, ANE builder, Verilog exporter, witness checker and operational physics tool are pure Rust (plus the existing `mil_infer` ANE runtime crate). No Python and no CoreML are used anywhere in the build or test path.

## Foundational references

1. P. Lu, "Fully Numerical Predictor-Corrector Entry Guidance for Reusable Launch Vehicles", *Journal of Guidance, Control, and Dynamics*, arXiv:1402.3192.
2. "Symplectic Integration of Dissipative and Aerodynamic Entry Trajectories via Extended Phase Space", arXiv:1807.09421.
3. "Adjoint-Based Aerothermal Heating and Ablative Heat-Shield Parameter Estimation", arXiv:2005.11492.
4. "Privacy-Preserving Spaceflight Safety and Trajectory Corridor Screening", arXiv:2501.09397.
5. C. H. Bennett, "Logical reversibility of computation", *IBM Journal of Research and Development* 17, 525-532 (1973).
6. R. Landauer, "Irreversibility and heat generation in the computing process", *IBM Journal of Research and Development* 5, 183-191 (1961).

## License

Released under the same source-available proprietary license as Coyote-Apple and Bad Apple. See `LICENSE` for the full terms. For commercial licensing and permissions: savagetism@icloud.com.

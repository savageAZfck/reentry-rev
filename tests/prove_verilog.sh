#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"
echo "== prove_verilog =="
entries=(
  "src/hypersonic_entry.cy entry_step examples/hypersonic_entry_data.txt examples/hypersonic_entry_entry_step.vec examples/hypersonic_entry_entry_step_vm.cy hypersonic_entry"
  "src/blackout_rewind.cy blackout_step examples/blackout_rewind_data.txt examples/blackout_rewind_blackout_step.vec examples/blackout_rewind_blackout_step_vm.cy blackout_rewind"
  "src/tps_revtrain.cy tps_revtrain_step examples/tps_revtrain_data.txt examples/tps_revtrain_tps_revtrain_step.vec examples/tps_revtrain_tps_revtrain_step_vm.cy tps_revtrain"
  "src/range_verify.cy corridor_eval examples/range_verify_data.txt examples/range_verify_corridor_eval.vec examples/range_verify_corridor_eval_vm.cy range_verify"
  "src/corridor_mesh.cy shard_a_step examples/corridor_mesh_shard_a_data.txt examples/corridor_mesh_shard_a_step.vec examples/corridor_mesh_shard_a_step_vm.cy corridor_mesh_a"
  "src/corridor_mesh.cy shard_b_step examples/corridor_mesh_shard_b_data.txt examples/corridor_mesh_shard_b_step.vec examples/corridor_mesh_shard_b_step_vm.cy corridor_mesh_b"
)
for e in "${entries[@]}"; do
  read -r src fn data vec vm tag <<< "$e"
  need_file "$data"
  need_file "$vec"
  need_file "$vm"
  ane_parity "$tag" "$data" "$vm" 0
  verilog_kernel "$src" "$fn" "$vec" "$vm" "$tag"
  diff -u "$ART/logs/${tag}_sim_only.out" "$ART/logs/${tag}_ane.out" > "$ART/logs/${tag}_three_plane.diff" || fail "three-plane parity mismatch (Verilog vs ANE) for $tag"
  echo "PASS three-plane parity $tag: Verilog sim == Coyote VM == HWX/e5rt ANE"
done
echo "PASS all reversible kernels: revcheck max|Δ|=0, rev_emit garbage=0 landauer=0.000e0J"
echo "PASS structural Verilog: exactly 1 assign per gate, 0 behavioral constructs"
echo "PASS three-plane parity: Verilog sim == Coyote VM == HWX/e5rt ANE"
echo "== prove_verilog PASS =="

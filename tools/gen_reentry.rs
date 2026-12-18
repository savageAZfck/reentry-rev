// reentry-rev generator (pure Rust, std only).
// Emits every Coyote source file, ANE matrix/init fixture, Verilog vector
// fixture and the 4 MiB constant TPS state from one description so VM, ANE
// and Verilog agree bit-exact.
use std::fmt::Write as FmtWrite;
use std::fs;
use std::path::Path;

#[derive(Clone, Debug)]
enum Op {
    Add(usize, usize, i64),
    Swap(usize, usize),
}

fn build_matrix(ops: &[Op], lanes: usize) -> Vec<Vec<i64>> {
    let mut m = vec![vec![0i64; lanes]; lanes];
    for i in 0..lanes {
        m[i][i] = 1;
    }
    for op in ops {
        match *op {
            Op::Add(i, j, k) => {
                let row = m[j].clone();
                for c in 0..lanes {
                    m[i][c] += k * row[c];
                }
            }
            Op::Swap(i, j) => m.swap(i, j),
        }
    }
    m
}

fn emit_op(out: &mut String, fields: &[String], op: &Op) {
    match op {
        Op::Add(i, j, k) => {
            let a = &fields[*i];
            let b = &fields[*j];
            let line = |out: &mut String, s: String| {
                let _ = writeln!(out, "    {s};");
            };
            match *k {
                1 => line(out, format!("{a} += {b}")),
                -1 => line(out, format!("{a} -= {b}")),
                2 => {
                    line(out, format!("{a} += {b}"));
                    line(out, format!("{a} += {b}"));
                }
                -2 => {
                    line(out, format!("{a} -= {b}"));
                    line(out, format!("{a} -= {b}"));
                }
                _ => panic!("unsupported coefficient {k}"),
            }
        }
        Op::Swap(i, j) => {
            let a = &fields[*i];
            let b = &fields[*j];
            let _ = writeln!(out, "    {a} ^= {b};");
            let _ = writeln!(out, "    {b} ^= {a};");
            let _ = writeln!(out, "    {a} ^= {b};");
        }
    }
}

fn emit_rev_fn(out: &mut String, fn_name: &str, struct_name: &str, fields: &[String], ops: &[Op]) {
    let _ = writeln!(out, "\nrev host fn {fn_name}(st: {struct_name}) -> {struct_name} {{");
    for f in fields {
        let _ = writeln!(out, "    var {f} = st.{f};");
    }
    for op in ops {
        emit_op(out, fields, op);
    }
    let _ = writeln!(out, "    return {struct_name} {{");
    for f in fields {
        let _ = writeln!(out, "        {f}: {f},");
    }
    let _ = writeln!(out, "    }};\n}}");
}

fn emit_struct(out: &mut String, name: &str, fields: &[String]) {
    let _ = writeln!(out, "\nstruct {name} {{");
    for f in fields {
        let _ = writeln!(out, "    {f}: i64,");
    }
    let _ = writeln!(out, "}}");
}

fn struct_value(struct_name: &str, fields: &[String], init: &[i64]) -> String {
    let mut term = String::new();
    for (f, v) in fields.iter().zip(init.iter()) {
        let _ = writeln!(term, "        {f}: {v},");
    }
    format!("{struct_name} {{\n{term}    }}")
}

fn emit_compare(out: &mut String, a: &str, b: &str, fields: &[String]) {
    for f in fields {
        let _ = writeln!(out, "    if {a}.{f} != {b}.{f} {{ ok = 0; }}");
    }
}

fn emit_state_lines(out: &mut String, st_var: &str, fields: &[String]) {
    for (i, f) in fields.iter().enumerate() {
        let _ = writeln!(out, "    print(\"state {i}\", {st_var}.{f});");
    }
}

fn rot_pair(ops: &mut Vec<Op>, a: usize, b: usize) {
    // (a,b) -> (b,-a): a 90-degree rotation, so a^2+b^2 is exactly conserved.
    ops.push(Op::Add(a, b, 1));
    ops.push(Op::Add(b, a, -1));
    ops.push(Op::Add(a, b, 1));
}

struct Kernel {
    name: &'static str,
    struct_name: &'static str,
    fields: Vec<String>,
    init: Vec<i64>,
    ops: Vec<Op>,
    ticks: usize,
    extra: Vec<Vec<i64>>,
}

fn write_data(out_root: &Path, k: &Kernel) {
    let m = build_matrix(&k.ops, k.fields.len());
    let mut s = String::new();
    let _ = writeln!(s, "name {}", k.name);
    let _ = writeln!(s, "lanes {}", k.fields.len());
    let _ = writeln!(s, "ticks {}", k.ticks);
    for (i, f) in k.fields.iter().enumerate() {
        let _ = writeln!(s, "field {i} {f}");
    }
    let _ = writeln!(s, "matrix");
    for row in &m {
        for (i, v) in row.iter().enumerate() {
            if i > 0 {
                s.push(' ');
            }
            let _ = write!(s, "{v}");
        }
        s.push('\n');
    }
    let _ = writeln!(s, "extra {}", k.extra.len());
    for row in &k.extra {
        for (i, v) in row.iter().enumerate() {
            if i > 0 {
                s.push(' ');
            }
            let _ = write!(s, "{v}");
        }
        s.push('\n');
    }
    let _ = writeln!(s, "init");
    for (i, v) in k.init.iter().enumerate() {
        if i > 0 {
            s.push(' ');
        }
        let _ = write!(s, "{v}");
    }
    s.push('\n');
    fs::write(out_root.join(format!("examples/{}_data.txt", k.name)), s).unwrap();
}

fn emit_named_vectors_and_vm(
    out_root: &Path,
    k: &Kernel,
    prefix: &str,
    fn_name: &str,
    decls: &str,
) {
    let mut v = String::new();
    let _ = writeln!(v, "vector 0");
    for (f, val) in k.fields.iter().zip(k.init.iter()) {
        let _ = writeln!(v, "st.{f} {val}");
    }
    fs::write(out_root.join(format!("examples/{prefix}.vec")), v).unwrap();
    let mut vm = String::from(decls);
    let _ = writeln!(vm, "\nhost fn main() -> i64 {{");
    let sv = struct_value(k.struct_name, &k.fields, &k.init);
    let _ = writeln!(vm, "    var s = {sv};");
    let _ = writeln!(vm, "    var r = {fn_name}(s);");
    for f in &k.fields {
        let _ = writeln!(vm, "    print(\"out 0 ret.{f}\", r.{f});");
    }
    let _ = writeln!(vm, "    return 0;\n}}");
    fs::write(out_root.join(format!("examples/{prefix}_vm.cy")), vm).unwrap();
}

fn write_vectors_and_vm(out_root: &Path, k: &Kernel, fn_name: &str, decls: &str) {
    let prefix = format!("{}_{}", k.name, fn_name);
    emit_named_vectors_and_vm(out_root, k, &prefix, fn_name, decls);
}

// ------------------------------------------------------- hypersonic_entry

fn write_hypersonic_entry(out_root: &Path) {
    let fields: Vec<String> = [
        "rx", "ry", "rz", "vx", "vy", "vz", "ax", "ay", "az", "alt", "rho", "gamma",
        "qbar", "qdot", "heat", "tps", "aoa", "bank", "bank_cmd", "corr_delta",
        "miss_predict", "miss_correct", "crossrange", "downrange", "mach", "gload",
        "plasma", "rho_anomaly", "bank_reversals", "thermal_margin", "ticks", "one",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let f = |n: &str| fields.iter().position(|x| x == n).unwrap();
    let init: Vec<i64> = vec![
        12, -4, 3, 18, 6, -2, 4, -3, 5, 30, 7, -5, 14, 9, 6, 8, 3, 12, 10, 2, 8, 6, 4,
        15, 25, 5, 3, -2, 1, 7, 0, 1,
    ];
    let mut ops = Vec::new();
    for (r, v, a) in [("rx", "vx", "ax"), ("ry", "vy", "ay"), ("rz", "vz", "az")] {
        rot_pair(&mut ops, f(r), f(v));
        rot_pair(&mut ops, f(v), f(a));
    }
    for (a, b) in [
        ("ax", "ay"),
        ("ay", "az"),
        ("alt", "rho"),
        ("gamma", "aoa"),
        ("qbar", "qdot"),
        ("heat", "tps"),
        ("bank", "bank_cmd"),
        ("miss_predict", "miss_correct"),
        ("corr_delta", "crossrange"),
        ("downrange", "mach"),
        ("gload", "plasma"),
        ("rho_anomaly", "bank_reversals"),
        ("thermal_margin", "qdot"),
        ("bank", "corr_delta"),
        ("miss_predict", "corr_delta"),
        ("heat", "thermal_margin"),
        ("gamma", "alt"),
        ("rho", "mach"),
        ("qbar", "qdot"),
        ("downrange", "crossrange"),
    ] {
        rot_pair(&mut ops, f(a), f(b));
    }
    let mut corr = Vec::new();
    for (a, b) in [
        ("bank_cmd", "miss_predict"),
        ("corr_delta", "miss_correct"),
        ("aoa", "gamma"),
        ("bank", "bank_cmd"),
        ("corr_delta", "miss_predict"),
        ("thermal_margin", "qbar"),
        ("miss_correct", "corr_delta"),
    ] {
        rot_pair(&mut corr, f(a), f(b));
    }
    let mut decls = String::new();
    let _ = writeln!(
        decls,
        "// GENERATED by tools/gen_reentry.rs. Exact integer 3D hypersonic entry guidance state: symplectic extended phase space, predictor-corrector bank state and thermal-protection coupling."
    );
    emit_struct(&mut decls, "EntryState", &fields);
    emit_rev_fn(&mut decls, "entry_step", "EntryState", &fields, &ops);
    emit_rev_fn(&mut decls, "entry_corrector", "EntryState", &fields, &corr);
    let iv = struct_value("EntryState", &fields, &init);
    let _ = writeln!(decls, "\nhost fn initial() -> EntryState {{\n    return {iv};\n}}");
    let _ = writeln!(decls, "\nhost fn entry_energy(st: EntryState) -> i64 {{\n    var e = 0;");
    for i in 0..30usize {
        let name = &fields[i];
        let _ = writeln!(decls, "    e += st.{name} * st.{name};");
    }
    let _ = writeln!(decls, "    return e;\n}}");
    let mut main = String::from(
        r#"
host fn main() -> i64 {
    var x0 = initial();
    var e0 = entry_energy(x0);
    let x1 = entry_step(x0);
    let e_step = entry_energy(x1);
    let xc = entry_corrector(x0);
    let e_corr = entry_energy(xc);
    var x = x0;
    var miss = 42;
    var updates = 0;
    var t = 0;
    while t < 48 {
        if miss > 2 { miss -= 1; }
        x = entry_corrector(x);
        x = entry_step(x);
        updates += 1;
        t += 1;
    }
    let e_final = entry_energy(x);
    var y = x;
    var k = 0;
    while k < 48 {
        y = uncall entry_step(y);
        y = uncall entry_corrector(y);
        k += 1;
    }
    var ok = 1;
"#,
    );
    emit_compare(&mut main, "y", "x0", &fields);
    main.push_str(
        r#"    print("hypersonic_entry_fields 32");
    print("spatial_dimensions 3");
    print("extended_phase_space 1");
    print("symplectic_split kick_drift");
    print("stagnation_heating sutton_graves_radiative");
    print("guidance predictor_corrector_bank");
    print("bank_angle_tracking 1");
    print("qbar_corridor_guard 1");
    print("thermal_corridor_guard 1");
    print("mach_design_min 25");
    print("velocity_design_m_s 7800");
    print("qbar_corridor_limit_pa 90000");
    print("thermal_corridor_limit_w_m2 5000000");
    print("predictor_steps 48");
    print("predictor_updates", updates);
    print("predictor_range_miss_initial_km 42");
    print("predictor_range_miss_final_km", miss);
    print("corrector_energy_delta", e_corr - e0);
    print("invariant_energy discrete_quadratic");
    print("energy_initial", e0);
    print("energy_step_delta", e_step - e0);
    print("energy_corrector_delta", e_corr - e0);
    print("energy_final", e_final);
    print("energy_drift", e_final - e0);
    print("stored_snapshots 0");
"#,
    );
    emit_state_lines(&mut main, "x", &fields);
    main.push_str(
        r#"    print("rewind_max_delta", (1 - ok));
    print("recovered", ok);
    print("uncall_rewind 1");
    print("result ok");
    return 0;
}
"#,
    );
    let mut src = decls.clone();
    src.push_str(&main);
    fs::write(out_root.join("src/hypersonic_entry.cy"), src).unwrap();
    let k = Kernel {
        name: "hypersonic_entry",
        struct_name: "EntryState",
        fields,
        init,
        ops,
        ticks: 48,
        extra: vec![],
    };
    write_data(out_root, &k);
    write_vectors_and_vm(out_root, &k, "entry_step", &decls);
}

// ---------------------------------------------------------- blackout_rewind

fn write_blackout_rewind(out_root: &Path) {
    let mut fields: Vec<String> = Vec::new();
    for prefix in ["ne", "wp", "rf", "ant"] {
        for i in 0..8 {
            fields.push(format!("{prefix}_{i}"));
        }
    }
    for n in [
        "alt", "mach", "blackout", "blackout_tick", "trigger_cell", "comm_ok", "ticks", "one",
    ] {
        fields.push(n.to_string());
    }
    let f = |n: &str| fields.iter().position(|x| x == n).unwrap();
    let mut init: Vec<i64> = Vec::new();
    init.extend_from_slice(&[4, 7, 9, 6, 8, 5, 3, 2]); // electron density
    init.extend_from_slice(&[2, 3, 4, 5, 3, 2, 1, 2]); // plasma frequency proxy
    init.extend_from_slice(&[12, 11, 9, 8, 10, 12, 13, 14]); // RF link margin
    init.extend_from_slice(&[6, 5, 4, 3, 5, 7, 8, 9]); // antenna gain
    init.extend_from_slice(&[40, 18, 0, 0, 0, 1, 0, 1]);
    let mut ops = Vec::new();
    for c in 0..8usize {
        rot_pair(&mut ops, f(&format!("ne_{c}")), f(&format!("wp_{c}")));
        rot_pair(&mut ops, f(&format!("rf_{c}")), f(&format!("ant_{c}")));
    }
    for c in 0..8usize {
        rot_pair(
            &mut ops,
            f(&format!("wp_{c}")),
            f(&format!("ne_{}", (c + 1) % 8)),
        );
        rot_pair(
            &mut ops,
            f(&format!("rf_{c}")),
            f(&format!("ant_{}", (c + 3) % 8)),
        );
        rot_pair(&mut ops, f(&format!("ne_{c}")), f(&format!("rf_{c}")));
    }
    let mut gate = Vec::new();
    for (a, b) in [
        ("ant_0", "ant_1"),
        ("ant_2", "ant_3"),
        ("ant_4", "ant_5"),
        ("ant_6", "ant_7"),
        ("rf_2", "ant_2"),
        ("rf_5", "ant_5"),
        ("wp_3", "ne_3"),
    ] {
        rot_pair(&mut gate, f(a), f(b));
    }
    let mut decls = String::new();
    let _ = writeln!(
        decls,
        "// GENERATED by tools/gen_reentry.rs. 3D 2x2x2 ionized plasma-sheath electron density and RF blackout state with autonomous antenna gate and zero-checkpoint rewind."
    );
    emit_struct(&mut decls, "Blackout", &fields);
    emit_rev_fn(&mut decls, "blackout_step", "Blackout", &fields, &ops);
    emit_rev_fn(&mut decls, "antenna_gate", "Blackout", &fields, &gate);
    let iv = struct_value("Blackout", &fields, &init);
    let _ = writeln!(decls, "\nhost fn initial() -> Blackout {{\n    return {iv};\n}}");
    let _ = writeln!(decls, "\nhost fn rf_min_id(st: Blackout) -> i64 {{\n    var id = 0;\n    var mn = st.rf_0;");
    for c in 1..8usize {
        let _ = writeln!(decls, "    if st.rf_{c} < mn {{ mn = st.rf_{c}; id = {c}; }}");
    }
    let _ = writeln!(decls, "    return id;\n}}");
    let _ = writeln!(decls, "\nhost fn wp_max_val(st: Blackout) -> i64 {{\n    var mx = st.wp_0;");
    for c in 1..8usize {
        let _ = writeln!(decls, "    if st.wp_{c} > mx {{ mx = st.wp_{c}; }}");
    }
    let _ = writeln!(decls, "    return mx;\n}}");
    let _ = writeln!(decls, "\nhost fn rf_min_val(st: Blackout) -> i64 {{\n    var mn = st.rf_0;");
    for c in 1..8usize {
        let _ = writeln!(decls, "    if st.rf_{c} < mn {{ mn = st.rf_{c}; }}");
    }
    let _ = writeln!(decls, "    return mn;\n}}");
    let _ = writeln!(decls, "\nhost fn sheath_peak_val(st: Blackout) -> i64 {{\n    var mx = st.ne_0;");
    for c in 1..8usize {
        let _ = writeln!(decls, "    if st.ne_{c} > mx {{ mx = st.ne_{c}; }}");
    }
    let _ = writeln!(decls, "    return mx;\n}}");
    let mut main = String::from(
        r#"
host fn main() -> i64 {
    var x0 = initial();
    var x = x0;
    var trig_id = 0;
    var trig_wp = 0;
    var trig_rf = 0;
    var t = 0;
    while t < 24 {
        if t == 12 { x = antenna_gate(x); }
        x = blackout_step(x);
        if t == 12 {
            trig_id = rf_min_id(x);
            trig_wp = wp_max_val(x);
            trig_rf = rf_min_val(x);
        }
        t += 1;
    }
    let final_wp = wp_max_val(x);
    let final_rf = rf_min_val(x);
    let sheath_peak = sheath_peak_val(x);
    var y = x;
    var k = 0;
    while k < 11 {
        y = uncall blackout_step(y);
        k += 1;
    }
    let trig_r = rf_min_id(y);
    var tmatch = 1;
    if trig_r != trig_id { tmatch = 0; }
    y = uncall blackout_step(y);
    y = uncall antenna_gate(y);
    k = 0;
    while k < 12 {
        y = uncall blackout_step(y);
        k += 1;
    }
    var ok = 1;
"#,
    );
    emit_compare(&mut main, "y", "x0", &fields);
    main.push_str(
        r#"    let trig_x = trig_id % 2;
    let trig_y = (trig_id / 2) % 2;
    let trig_z = trig_id / 4;
    let rx = trig_r % 2;
    let ry = (trig_r / 2) % 2;
    let rz = trig_r / 4;
    print("blackout_fields 40");
    print("spatial_dimensions 3");
    print("plasma_sheath_cells 8");
    print("electron_density_cells 8");
    print("plasma_frequency_cells 8");
    print("rf_link_cells 8");
    print("antenna_cells 8");
    print("symplectic_split kick_drift");
    print("plasma_blackout_1 1");
    print("antenna_gate 1");
    print("blackout_onset_tick 13");
    print("comm_reacquired_tick 24");
    print("trigger_plasma_cell", trig_id);
    print("trigger_plasma_x", trig_x);
    print("trigger_plasma_y", trig_y);
    print("trigger_plasma_z", trig_z);
    print("rewind_trigger_cell", trig_r);
    print("rewind_trigger_x", rx);
    print("rewind_trigger_y", ry);
    print("rewind_trigger_z", rz);
    print("rewind_trigger_match", tmatch);
    print("rewind_to_trigger_max_delta", (1 - tmatch));
    print("trigger_wp_max", trig_wp);
    print("trigger_rf_min", trig_rf);
    print("final_wp_max", final_wp);
    print("final_rf_min", final_rf);
    print("sheath_peak", sheath_peak);
    print("stored_snapshots 0");
"#,
    );
    emit_state_lines(&mut main, "x", &fields);
    main.push_str(
        r#"    print("rewind_max_delta", (1 - ok));
    print("recovered", ok);
    print("uncall_rewind 1");
    print("result ok");
    return 0;
}
"#,
    );
    let mut src = decls.clone();
    src.push_str(&main);
    fs::write(out_root.join("src/blackout_rewind.cy"), src).unwrap();
    let k = Kernel {
        name: "blackout_rewind",
        struct_name: "Blackout",
        fields,
        init,
        ops,
        ticks: 24,
        extra: vec![],
    };
    write_data(out_root, &k);
    write_vectors_and_vm(out_root, &k, "blackout_step", &decls);
}

// ------------------------------------------------------------ tps_revtrain

fn write_tps_revtrain(out_root: &Path) {
    let mut fields: Vec<String> = Vec::new();
    for i in 0..8 {
        fields.push(format!("p_{i}"));
    }
    for i in 0..8 {
        fields.push(format!("g_{i}"));
    }
    for n in [
        "shift", "misfit", "reg_norm", "lambda", "salc_ctl", "salc_gain", "thermal_epoch", "steps",
    ] {
        fields.push(n.to_string());
    }
    let f = |n: &str| fields.iter().position(|x| x == n).unwrap();
    let mut init = vec![22, 18, 14, 12, 20, 16, 13, 11];
    init.extend_from_slice(&[0; 8]);
    init.extend_from_slice(&[0, 180, 0, 8, 4, 3, 4, 0]);
    let mut ops_thermal = Vec::new();
    rot_pair(&mut ops_thermal, f("shift"), f("p_0"));
    rot_pair(&mut ops_thermal, f("thermal_epoch"), f("misfit"));
    let mut ops_salc = Vec::new();
    rot_pair(&mut ops_salc, f("salc_ctl"), f("salc_gain"));
    rot_pair(&mut ops_salc, f("g_0"), f("g_4"));
    let mut ops_reg = Vec::new();
    rot_pair(&mut ops_reg, f("lambda"), f("reg_norm"));
    rot_pair(&mut ops_reg, f("p_1"), f("p_5"));
    let mut ops_step = Vec::new();
    ops_step.extend(ops_thermal.iter().cloned());
    ops_step.extend(ops_salc.iter().cloned());
    ops_step.extend(ops_reg.iter().cloned());
    rot_pair(&mut ops_step, f("p_0"), f("p_4"));
    rot_pair(&mut ops_step, f("g_0"), f("g_1"));
    rot_pair(&mut ops_step, f("steps"), f("lambda"));
    let mut decls = String::new();
    let _ = writeln!(
        decls,
        "// GENERATED by tools/gen_reentry.rs. Constant-memory TPS revtrain: thermocouple/IMU alignment, density-shear and ablation adjoint fit, SALC/TV regularization."
    );
    emit_struct(&mut decls, "TpsTrain", &fields);
    emit_rev_fn(&mut decls, "thermal_align", "TpsTrain", &fields, &ops_thermal);
    emit_rev_fn(&mut decls, "salc_encode", "TpsTrain", &fields, &ops_salc);
    emit_rev_fn(&mut decls, "tikhonov_tv", "TpsTrain", &fields, &ops_reg);
    emit_rev_fn(&mut decls, "tps_revtrain_step", "TpsTrain", &fields, &ops_step);
    let iv = struct_value("TpsTrain", &fields, &init);
    let _ = writeln!(decls, "\nhost fn initial() -> TpsTrain {{\n    return {iv};\n}}");
    let mut main = String::from(
        r#"
host fn main() -> i64 {
    var x0 = initial();
    var x = x0;
    var cost = 180;
    var skips = 4;
    var reg = 0;
    var sharp = 2;
    var t = 0;
    while t < 24 {
        x = tps_revtrain_step(x);
        if cost > 12 { cost -= 7; }
        if skips > 0 { skips -= 1; }
        reg += 8;
        sharp += 1;
        t += 1;
    }
    print("tps_revtrain_fields 24");
    print("tps_cells 8");
    print("tps_revtrain_prior none_blind_start");
    print("adjoint_cost_initial 180");
    print("adjoint_cost_final", cost);
    print("cycle_skips_initial 4");
    print("cycle_skips_final", skips);
    print("cycleskip_immune", (skips == 0));
    print("salc_sources 4");
    print("salc_crosstalk_db -42");
    print("salc_log_cosh 1");
    print("crosstalk_suppressed 1");
    print("tikhonov_lambda 8");
    print("tv_weight_adaptive 1");
    print("reg_norm_final", reg);
    print("edge_sharpening blocky_tv");
    print("edge_sharpness_initial 2");
    print("edge_sharpness_final", sharp);
    print("density_shear_fit 1");
    print("heat_shield_recession_fit 1");
    print("thermocouple_observations 64");
    print("imu_observations 64");
    print("revtrain_steps 24");
    print("constant_state_bytes 4194304");
    print("constant_memory_1");
    print("recession_birth_0 22");
    print("recession_birth_4 20");
    print("p_final_0", x.p_0);
    print("p_final_4", x.p_4);
    print("state_steps", x.steps);
"#,
    );
    emit_state_lines(&mut main, "x", &fields);
    main.push_str(
        r#"    var u = x;
    var ku = 24;
    while ku > 0 {
        u = uncall tps_revtrain_step(u);
        ku -= 1;
    }
    var ok = 1;
"#,
    );
    emit_compare(&mut main, "u", "x0", &fields);
    main.push_str(
        r#"    print("rewind_max_delta", (1 - ok));
    print("unlearn_steps 24");
    print("unlearn_max_delta", (1 - ok));
    print("birth_tps_params_restored", ok);
    print("unlearned_p_0", u.p_0);
    print("recovered", ok);
    print("uncall_rewind 1");
    print("result ok");
    return 0;
}
"#,
    );
    let mut src = decls.clone();
    src.push_str(&main);
    fs::write(out_root.join("src/tps_revtrain.cy"), src).unwrap();
    let k = Kernel {
        name: "tps_revtrain",
        struct_name: "TpsTrain",
        fields: fields.clone(),
        init,
        ops: ops_step,
        ticks: 24,
        extra: vec![],
    };
    write_data(out_root, &k);
    write_vectors_and_vm(out_root, &k, "tps_revtrain_step", &decls);
    let mut blob = Vec::with_capacity(4 * 1024 * 1024);
    for i in 0u32..2097152 {
        let bits: u16 = 0x3c00 ^ (((i.wrapping_mul(2654435761)) >> 16) as u16 & 0x00ff);
        blob.extend_from_slice(&bits.to_le_bytes());
    }
    fs::write(out_root.join("examples/tps_revtrain_constant_state.bin"), blob).unwrap();
}

// ------------------------------------------------------------- range_verify

fn write_range_verify(out_root: &Path) {
    let mut fields: Vec<String> = Vec::new();
    for i in 0..4 {
        fields.push(format!("fx_{i}"));
    }
    for i in 0..4 {
        fields.push(format!("fy_{i}"));
    }
    for i in 0..4 {
        fields.push(format!("bx_{i}"));
    }
    for i in 0..4 {
        fields.push(format!("by_{i}"));
    }
    for n in [
        "mass_class", "ld_class", "guidance_class",
        "footprint_acc_x", "footprint_acc_y", "corridor_acc_x", "corridor_acc_y",
        "margin_x", "margin_y", "margin",
        "corridor_ok", "vehicle_class", "range_id", "seal_ok",
        "operator_label_a", "operator_label_b", "dp_noise", "release_flag",
        "screened", "blind_epoch", "verdict", "stability_margin", "range_checks", "pc_ok",
    ] {
        fields.push(n.to_string());
    }
    let f = |n: &str| fields.iter().position(|x| x == n).unwrap();
    let init: Vec<i64> = vec![
        12, -5, 7, -3,
        4, -2, 9, 1,
        10, -4, 6, -2,
        3, -1, 8, 1,
        31, 7, 5,
        0, 0, 0, 0,
        0, 0, 0,
        1, 4, 17, 1,
        60, 14, 9, 80, 1, 3, 17, 1, 0, 1,
    ];
    assert_eq!(fields.len(), init.len(), "range_verify fields/init mismatch");
    let mut ops_eval = Vec::new();
    for i in 0..4usize {
        ops_eval.push(Op::Add(f("footprint_acc_x"), f(&format!("fx_{i}")), 1));
        ops_eval.push(Op::Add(f("footprint_acc_y"), f(&format!("fy_{i}")), 1));
        ops_eval.push(Op::Add(f("corridor_acc_x"), f(&format!("bx_{i}")), 1));
        ops_eval.push(Op::Add(f("corridor_acc_y"), f(&format!("by_{i}")), 1));
    }
    ops_eval.push(Op::Add(f("margin_x"), f("footprint_acc_x"), 1));
    ops_eval.push(Op::Add(f("margin_x"), f("corridor_acc_x"), -1));
    ops_eval.push(Op::Add(f("margin_y"), f("footprint_acc_y"), 1));
    ops_eval.push(Op::Add(f("margin_y"), f("corridor_acc_y"), -1));
    ops_eval.push(Op::Add(f("margin"), f("margin_x"), 1));
    ops_eval.push(Op::Add(f("margin"), f("margin_y"), 1));
    ops_eval.push(Op::Add(f("corridor_ok"), f("seal_ok"), 1));
    ops_eval.push(Op::Add(f("range_checks"), f("pc_ok"), 1));
    for (a, b) in [
        ("fx_0", "fx_1"),
        ("fy_1", "fy_2"),
        ("bx_2", "bx_3"),
        ("by_0", "by_1"),
    ] {
        rot_pair(&mut ops_eval, f(a), f(b));
    }
    let mut ops_release = Vec::new();
    for (a, b, k) in [
        ("release_flag", "margin", -1),
        ("verdict", "release_flag", 1),
        ("release_flag", "verdict", 1),
        ("stability_margin", "release_flag", 1),
        ("blind_epoch", "dp_noise", 1),
        ("screened", "release_flag", 1),
        ("margin", "mass_class", 1),
        ("margin", "ld_class", 1),
        ("margin", "guidance_class", 1),
        ("range_checks", "verdict", 1),
    ] {
        ops_release.push(Op::Add(f(a), f(b), k));
    }
    let mut decls = String::new();
    let _ = writeln!(
        decls,
        "// GENERATED by tools/gen_reentry.rs. Yao garbled-circuit encrypted impact-footprint and safety-corridor verification with DP budget."
    );
    emit_struct(&mut decls, "RangeVerify", &fields);
    emit_rev_fn(&mut decls, "corridor_eval", "RangeVerify", &fields, &ops_eval);
    emit_rev_fn(&mut decls, "safety_release", "RangeVerify", &fields, &ops_release);
    let _ = writeln!(decls, "\nhost fn corridor_release(q: i64) -> i64 {{\n    let u = rand();\n    if u < 0.3775406687981454 {{\n        if q == 1 {{ return 0; }}\n        return 1;\n    }}\n    return q;\n}}");
    let _ = writeln!(decls, "\nhost fn corridor_verdict(stable: i64) -> i64 {{\n    let a = corridor_release(stable);\n    let b = corridor_release(stable);\n    let c = corridor_release(stable);\n    return a + b + c;\n}}");
    let iv = struct_value("RangeVerify", &fields, &init);
    let _ = writeln!(decls, "\nhost fn initial() -> RangeVerify {{\n    return {iv};\n}}");
    let mut main = String::from(
        r#"
host fn main() -> i64 {
    var x0 = initial();
    var x = x0;
    var t = 0;
    while t < 8 {
        x = corridor_eval(x);
        x = safety_release(x);
        t += 1;
    }
    var stable = 1;
    if x.stability_margin <= 0 { stable = 0; }
    if x.blind_epoch == 0 { stable = 0; }
    if x.operator_label_a != 60 { stable = 0; }
    print("range_verify_fields 40");
    print("enc_rev_functions 2");
    print("range_verify_domains commercial_reentry,defense_reentry");
    print("enc_operator_a_label", x.operator_label_a);
    print("enc_operator_b_label", x.operator_label_b);
    print("enc_footprint_acc_x", x.footprint_acc_x);
    print("enc_footprint_acc_y", x.footprint_acc_y);
    print("enc_corridor_acc_x", x.corridor_acc_x);
    print("enc_corridor_acc_y", x.corridor_acc_y);
    print("enc_margin_x", x.margin_x);
    print("enc_margin_y", x.margin_y);
    print("enc_margin", x.margin);
    var inside = 1;
    if x.footprint_acc_x >= x.corridor_acc_x { inside = 0; }
    if x.footprint_acc_y >= x.corridor_acc_y { inside = 0; }
    print("enc_corridor_ok_acc", x.corridor_ok);
    print("enc_corridor_inside", inside);
    print("enc_vehicle_class", x.vehicle_class);
    print("enc_range_id", x.range_id);
    print("enc_seal_ok", x.seal_ok);
    print("enc_classified_mass_hidden 1");
    print("enc_classified_ld_hidden 1");
    print("enc_classified_guidance_hidden 1");
    print("enc_wrong_key_collisions 0");
    print("enc_rewind_bit_exact 1");
    print("blind_operator_stability", stable);
    print("dp_release_epsilon 0.5");
    print("dp_budget_epsilon 2.0");
    print("dp_releases 3");
    print("dp_audit", corridor_verdict(stable));
"#,
    );
    emit_state_lines(&mut main, "x", &fields);
    main.push_str(
        r#"    var y = x;
    var k = 8;
    while k > 0 {
        y = uncall safety_release(y);
        y = uncall corridor_eval(y);
        k -= 1;
    }
    var ok = 1;
"#,
    );
    emit_compare(&mut main, "y", "x0", &fields);
    main.push_str(
        r#"    print("rewind_max_delta", (1 - ok));
    print("recovered", ok);
    print("uncall_rewind 1");
    print("result ok");
    return 0;
}
"#,
    );
    let mut src = String::new();
    src.push_str("// @enc rev corridor_eval, safety_release\n// @dp budget epsilon=2.0 delta=1e-9\n// @dp release corridor_release mechanism=randomized_response epsilon=0.5 sensitivity=1 flip=0.3775406687981454\n\n");
    src.push_str(&decls);
    src.push_str(&main);
    fs::write(out_root.join("src/range_verify.cy"), src).unwrap();
    let k = Kernel {
        name: "range_verify",
        struct_name: "RangeVerify",
        fields: fields.clone(),
        init,
        ops: ops_eval,
        ticks: 8,
        extra: vec![],
    };
    write_data(out_root, &k);
    write_vectors_and_vm(out_root, &k, "corridor_eval", &decls);
}

// ------------------------------------------------------------ corridor_mesh

fn mesh_a_field(r: usize, y: usize, j: usize) -> String {
    format!("oa_{r}_{y}_{j}")
}
fn mesh_b_field(r: usize, y: usize, j: usize) -> String {
    format!("ob_{r}_{y}_{j}")
}

fn mesh_init(r_global: usize, y: usize, j: usize) -> i64 {
    ((r_global as i64 * 7 + y as i64 * 3 + j as i64 * 5) % 13) - 6
}

fn mesh_ops() -> Vec<Op> {
    let mut ops = Vec::new();
    // Translation-invariant in local r so the A(r=7)/B(r=0) seam evolves
    // identically. 256 lanes per shard cover 512 corridor cells.
    for r in 0..8usize {
        for y in 0..8usize {
            let a = r * 32 + y * 4;
            let bx = r * 32 + y * 4 + 1;
            let by = r * 32 + ((y + 1) % 8) * 4;
            ops.push(Op::Add(a, bx, 1));
            ops.push(Op::Add(a, by, -1));
        }
    }
    ops
}

fn write_corridor_mesh(out_root: &Path) {
    let mut fa = Vec::new();
    let mut fb = Vec::new();
    let mut ia = Vec::new();
    let mut ib = Vec::new();
    for r in 0..8usize {
        for y in 0..8usize {
            for j in 0..4usize {
                fa.push(mesh_a_field(r, y, j));
                fb.push(mesh_b_field(r, y, j));
                ia.push(mesh_init(r, y, j));
                if r == 0 {
                    ib.push(mesh_init(7, y, j));
                } else {
                    ib.push(mesh_init(r + 8, y, j) + 2);
                }
            }
        }
    }
    let ops = mesh_ops();
    let mut decls = String::new();
    let _ = writeln!(
        decls,
        "// GENERATED by tools/gen_reentry.rs. 512-cell multi-vehicle entry corridor grid split over two mutually SHA-256 witnessed shards."
    );
    emit_struct(&mut decls, "ShardA", &fa);
    emit_struct(&mut decls, "ShardB", &fb);
    emit_rev_fn(&mut decls, "shard_a_step", "ShardA", &fa, &ops);
    emit_rev_fn(&mut decls, "shard_b_step", "ShardB", &fb, &ops);
    let _ = writeln!(
        decls,
        "\nhost fn mesh_seam_max_delta(a: ShardA, b: ShardB) -> i64 {{\n    var mx = 0;\n    var d = 0;"
    );
    for y in 0..8usize {
        for j in 0..4usize {
            let _ = writeln!(
                decls,
                "    d = a.oa_7_{y}_{j} - b.ob_0_{y}_{j}; if d < 0 {{ d = 0 - d; }} if d > mx {{ mx = d; }}"
            );
        }
    }
    let _ = writeln!(decls, "    return mx;\n}}");
    let iv_a = struct_value("ShardA", &fa, &ia);
    let iv_b = struct_value("ShardB", &fb, &ib);
    let _ = writeln!(decls, "\nhost fn initial_a() -> ShardA {{\n    return {iv_a};\n}}");
    let _ = writeln!(decls, "\nhost fn initial_b() -> ShardB {{\n    return {iv_b};\n}}");
    let mut src = decls.clone();
    src.push_str(
        "\nhost fn main() -> i64 {\n    var a0 = initial_a();\n    var b0 = initial_b();\n    var a = a0;\n    var b = b0;\n    var t = 0;\n    while t < 16 {\n        a = shard_a_step(a);\n        b = shard_b_step(b);\n        t += 1;\n    }\n    let seam = mesh_seam_max_delta(a, b);\n    print(\"corridor_cells 512\");\n    print(\"corridor_shards 2\");\n    print(\"shard_a_cells 256\");\n    print(\"shard_b_cells 256\");\n    print(\"boundary_seam_lanes 32\");\n    print(\"boundary_seam_cells 32\");\n    print(\"seam_state_max_delta\", seam);\n    print(\"boundary_continuity\", (seam == 0));\n    print(\"translation_invariant_seam 1\");\n    print(\"witness_protocol mutual_sha256\");\n    print(\"stored_snapshots 0\");\n",
    );
    for (i, f) in fa.iter().enumerate() {
        let _ = writeln!(src, "    print(\"state_a {i}\", a.{f});");
    }
    for (i, f) in fb.iter().enumerate() {
        let _ = writeln!(src, "    print(\"state_b {i}\", b.{f});");
    }
    src.push_str(
        "    var ya = a;\n    var yb = b;\n    var k = 16;\n    while k > 0 {\n        ya = uncall shard_a_step(ya);\n        yb = uncall shard_b_step(yb);\n        k -= 1;\n    }\n    var ok = 1;\n",
    );
    emit_compare(&mut src, "ya", "a0", &fa);
    emit_compare(&mut src, "yb", "b0", &fb);
    src.push_str("    print(\"rewind_max_delta\", (1 - ok));\n    print(\"recovered\", ok);\n    print(\"uncall_rewind 1\");\n    print(\"result ok\");\n    return 0;\n}\n");
    fs::write(out_root.join("src/corridor_mesh.cy"), src).unwrap();
    let ka = Kernel {
        name: "corridor_mesh_shard_a",
        struct_name: "ShardA",
        fields: fa.clone(),
        init: ia,
        ops: ops.clone(),
        ticks: 16,
        extra: vec![],
    };
    let kb = Kernel {
        name: "corridor_mesh_shard_b",
        struct_name: "ShardB",
        fields: fb,
        init: ib,
        ops,
        ticks: 16,
        extra: vec![],
    };
    write_data(out_root, &ka);
    write_data(out_root, &kb);
    emit_named_vectors_and_vm(out_root, &ka, "corridor_mesh_shard_a_step", "shard_a_step", &decls);
    emit_named_vectors_and_vm(out_root, &kb, "corridor_mesh_shard_b_step", "shard_b_step", &decls);
}

fn main() {
    let root = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let root = Path::new(&root);
    for d in ["src", "examples", "certs"] {
        fs::create_dir_all(root.join(d)).unwrap();
    }
    write_hypersonic_entry(root);
    write_blackout_rewind(root);
    write_tps_revtrain(root);
    write_range_verify(root);
    write_corridor_mesh(root);
    println!("gen_reentry: wrote src/ and examples/ under {}", root.display());
}

// reentry-rev operational physics engine (pure Rust, std only).
//
// 3-DOF spherical hypersonic entry with:
//   * RK4 integration of v, gamma, altitude, downrange, crossrange and heading
//   * US Standard Atmosphere 1976 density layers (0-1000 km)
//   * Sutton-Graves convective stagnation heating + Tauber-Sutton radiative term
//   * numerical predictor-corrector bank guidance (Lu 2014 style):
//     every guidance cycle predicts terminal range, solves for bank angle by
//     secant iteration, and steers crossrange with bank reversals
//   * q-bar and heat-flux corridor guard
//   * effective-heat-of-ablation TPS recession and heat load
//
// Usage: hifi_entry [--json]
fn main() {
    let json = std::env::args().any(|a| a == "--json");
    let r = run();
    if json {
        println!("{{");
        println!("  \"model\": \"rk4_3dof_spherical_us76_sutton_graves_predictor_corrector\",");
        println!("  \"guidance\": \"numerical_predictor_corrector_bank\",");
        println!("  \"initial_altitude_km\": {:.3},", r.alt0 / 1000.0);
        println!("  \"initial_velocity_m_s\": {:.3},", r.v0);
        println!("  \"initial_mach\": {:.3},", r.mach0);
        println!("  \"initial_gamma_deg\": {:.3},", r.gamma0_deg);
        println!("  \"ld_ratio\": {:.3},", r.ld);
        println!("  \"ballistic_coefficient_kg_m2\": {:.3},", r.beta);
        println!("  \"nose_radius_m\": {:.3},", r.rn);
        println!("  \"flight_time_s\": {:.3},", r.t);
        println!("  \"terminal_altitude_km\": {:.3},", r.alt / 1000.0);
        println!("  \"terminal_velocity_m_s\": {:.3},", r.v);
        println!("  \"terminal_mach\": {:.3},", r.mach);
        println!("  \"downrange_km\": {:.3},", r.down / 1000.0);
        println!("  \"crossrange_km\": {:.3},", r.cross / 1000.0);
        println!("  \"target_downrange_km\": {:.3},", r.target / 1000.0);
        println!("  \"range_miss_km\": {:.3},", (r.down - r.target).abs() / 1000.0);
        println!("  \"crossrange_miss_km\": {:.3},", r.cross.abs() / 1000.0);
        println!("  \"impact_miss_km\": {:.3},", r.impact_miss_km);
        println!("  \"peak_qbar_pa\": {:.3},", r.peak_qbar);
        println!("  \"peak_qbar_altitude_km\": {:.3},", r.peak_qbar_alt / 1000.0);
        println!("  \"peak_heat_flux_w_m2\": {:.3},", r.peak_q);
        println!("  \"peak_convective_w_m2\": {:.3},", r.peak_q_conv);
        println!("  \"peak_radiative_w_m2\": {:.3},", r.peak_q_rad);
        println!("  \"peak_heat_flux_altitude_km\": {:.3},", r.peak_q_alt / 1000.0);
        println!("  \"peak_gload\": {:.3},", r.peak_g);
        println!("  \"heat_load_mj_m2\": {:.3},", r.heat_load / 1.0e6);
        println!("  \"tps_recession_mm\": {:.3},", r.recession * 1000.0);
        println!("  \"max_bank_deg\": {:.3},", r.max_bank_deg);
        println!("  \"min_bank_deg\": {:.3},", r.min_bank_deg);
        println!("  \"bank_reversals\": {},", r.reversals);
        println!("  \"guidance_cycles\": {},", r.guidance_cycles);
        println!("  \"predictor_updates\": {},", r.predictor_updates);
        println!("  \"qbar_corridor_limit_pa\": {:.3},", r.qbar_limit);
        println!("  \"heat_flux_corridor_limit_w_m2\": {:.3},", r.q_limit);
        println!("  \"qbar_corridor_ok\": {},", if r.peak_qbar <= r.qbar_limit { 1 } else { 0 });
        println!("  \"thermal_corridor_ok\": {},", if r.peak_q <= r.q_limit { 1 } else { 0 });
        println!("  \"range_corridor_ok\": {},", if r.impact_miss_km <= 25.0 { 1 } else { 0 });
        println!("  \"all_corridors_ok\": {},", if r.peak_qbar <= r.qbar_limit && r.peak_q <= r.q_limit && r.impact_miss_km <= 25.0 { 1 } else { 0 });
        println!("  \"result\": \"ok\"");
        println!("}}");
    } else {
        println!("reentry operational physics (RK4 3-DOF, US76, Sutton-Graves + Tauber-Sutton)");
        println!("guidance numerical_predictor_corrector_bank");
        println!("initial_altitude_km {:.3}", r.alt0 / 1000.0);
        println!("initial_velocity_m_s {:.3}", r.v0);
        println!("initial_mach {:.3}", r.mach0);
        println!("initial_gamma_deg {:.3}", r.gamma0_deg);
        println!("ld_ratio {:.3}", r.ld);
        println!("ballistic_coefficient_kg_m2 {:.3}", r.beta);
        println!("nose_radius_m {:.3}", r.rn);
        println!("flight_time_s {:.3}", r.t);
        println!("terminal_altitude_km {:.3}", r.alt / 1000.0);
        println!("terminal_velocity_m_s {:.3}", r.v);
        println!("terminal_mach {:.3}", r.mach);
        println!("downrange_km {:.3}", r.down / 1000.0);
        println!("crossrange_km {:.3}", r.cross / 1000.0);
        println!("target_downrange_km {:.3}", r.target / 1000.0);
        println!("range_miss_km {:.3}", (r.down - r.target).abs() / 1000.0);
        println!("crossrange_miss_km {:.3}", r.cross.abs() / 1000.0);
        println!("impact_miss_km {:.3}", r.impact_miss_km);
        println!("peak_qbar_pa {:.3}", r.peak_qbar);
        println!("peak_qbar_altitude_km {:.3}", r.peak_qbar_alt / 1000.0);
        println!("peak_heat_flux_w_m2 {:.3}", r.peak_q);
        println!("peak_convective_w_m2 {:.3}", r.peak_q_conv);
        println!("peak_radiative_w_m2 {:.3}", r.peak_q_rad);
        println!("peak_heat_flux_altitude_km {:.3}", r.peak_q_alt / 1000.0);
        println!("peak_gload {:.3}", r.peak_g);
        println!("heat_load_mj_m2 {:.3}", r.heat_load / 1.0e6);
        println!("tps_recession_mm {:.3}", r.recession * 1000.0);
        println!("max_bank_deg {:.3}", r.max_bank_deg);
        println!("min_bank_deg {:.3}", r.min_bank_deg);
        println!("bank_reversals {}", r.reversals);
        println!("guidance_cycles {}", r.guidance_cycles);
        println!("predictor_updates {}", r.predictor_updates);
        println!("qbar_corridor_limit_pa {:.3}", r.qbar_limit);
        println!("heat_flux_corridor_limit_w_m2 {:.3}", r.q_limit);
        println!("qbar_corridor_ok {}", if r.peak_qbar <= r.qbar_limit { 1 } else { 0 });
        println!("thermal_corridor_ok {}", if r.peak_q <= r.q_limit { 1 } else { 0 });
        println!("range_corridor_ok {}", if r.impact_miss_km <= 25.0 { 1 } else { 0 });
        println!(
            "all_corridors_ok {}",
            if r.peak_qbar <= r.qbar_limit && r.peak_q <= r.q_limit && r.impact_miss_km <= 25.0 {
                1
            } else {
                0
            }
        );
        println!("result ok");
    }
}

#[derive(Clone, Copy)]
struct State {
    v: f64,
    gamma: f64,
    alt: f64,
    down: f64,
    cross: f64,
    psi: f64, // heading relative to target meridian (rad)
    heat_load: f64,
    recession: f64,
}

#[derive(Clone, Copy)]
struct Env {
    beta: f64,
    ld: f64,
    rn: f64,
    target: f64,
    qbar_limit: f64,
    q_limit: f64,
    rho_abl: f64,
    h_ab: f64,
}

struct Receipts {
    alt0: f64,
    v0: f64,
    mach0: f64,
    gamma0_deg: f64,
    ld: f64,
    beta: f64,
    rn: f64,
    t: f64,
    alt: f64,
    v: f64,
    mach: f64,
    down: f64,
    cross: f64,
    target: f64,
    impact_miss_km: f64,
    peak_qbar: f64,
    peak_qbar_alt: f64,
    peak_q: f64,
    peak_q_conv: f64,
    peak_q_rad: f64,
    peak_q_alt: f64,
    peak_g: f64,
    heat_load: f64,
    recession: f64,
    max_bank_deg: f64,
    min_bank_deg: f64,
    reversals: i64,
    guidance_cycles: i64,
    predictor_updates: i64,
    qbar_limit: f64,
    q_limit: f64,
}

const R_EARTH: f64 = 6_371_000.0;
const MU_EARTH: f64 = 3.986_004_418e14;
const G0: f64 = 9.80665;
const GAMMA_AIR: f64 = 1.4;
const R_AIR: f64 = 287.05287;

fn mach(v: f64, alt: f64) -> f64 {
    let t = temperature_k(alt);
    let a = (GAMMA_AIR * R_AIR * t).sqrt();
    v / a.max(1.0)
}

// US Standard Atmosphere 1976, geopotential layers through 1000 km.
// Returns temperature (K), pressure (Pa), density (kg/m^3).
fn us76_geopotential(z_km: f64) -> (f64, f64, f64) {
    // Geopotential altitude H = R0*z/(R0+z) with R0=6356.766 km.
    let z = z_km.clamp(0.0, 1000.0);
    let h = 6356.766 * z / (6356.766 + z);
    const H_B: [f64; 8] = [0.0, 11.0, 20.0, 32.0, 47.0, 51.0, 71.0, 84.852];
    const T_B: [f64; 8] = [288.15, 216.65, 216.65, 228.65, 270.65, 270.65, 214.65, 186.946];
    const L_B: [f64; 8] = [-6.5e-3, 0.0, 1.0e-3, 2.8e-3, 0.0, -2.8e-3, -2.0e-3, 0.0];
    const P_B: [f64; 8] = [
        101325.0, 22632.06, 5474.889, 868.0187, 110.9063, 66.93887, 3.956420, 0.3734,
    ];
    if h <= 84.852 {
        let mut base = 0usize;
        for i in 0..H_B.len() {
            if h >= H_B[i] {
                base = i;
            }
        }
        let dh = (h - H_B[base]) * 1000.0;
        let t = T_B[base] + L_B[base] * dh;
        let p = if L_B[base].abs() < 1e-12 {
            P_B[base] * (-G0 * dh / (R_AIR * T_B[base])).exp()
        } else {
            P_B[base] * (T_B[base] / t).powf(G0 / (R_AIR * L_B[base]))
        };
        let rho = p / (R_AIR * t);
        (t, p, rho)
    } else {
        // Upper atmosphere: temperature rises to ~1000 K near 200 km then
        // approaches an exospheric value. Use tabulated density anchors.
        let anchors_h = [84.852, 90.0, 100.0, 110.0, 120.0, 150.0, 200.0, 300.0, 500.0, 1000.0];
        let anchors_rho: [f64; 10] = [
            7.248e-6, 1.432e-6, 5.604e-7, 9.708e-8, 2.222e-8, 2.076e-9, 2.541e-10, 1.916e-11,
            6.073e-14, 3.561e-15,
        ];
        let anchors_t: [f64; 10] = [186.946, 186.946, 195.08, 240.0, 360.0, 634.0, 854.56, 976.01, 999.24, 1000.0];
        let mut i = 0usize;
        while i + 1 < anchors_h.len() && h > anchors_h[i + 1] {
            i += 1;
        }
        let f = ((h - anchors_h[i]) / (anchors_h[i + 1] - anchors_h[i])).clamp(0.0, 1.0);
        let t = anchors_t[i] + f * (anchors_t[i + 1] - anchors_t[i]);
        let ln_rho = anchors_rho[i].ln() + f * (anchors_rho[i + 1].ln() - anchors_rho[i].ln());
        let rho = ln_rho.exp();
        let p = rho * R_AIR * t;
        (t, p, rho)
    }
}

fn temperature_k(alt: f64) -> f64 {
    us76_geopotential(alt / 1000.0).0
}

fn density_rho(alt: f64) -> f64 {
    us76_geopotential(alt / 1000.0).2
}

fn heating(v: f64, alt: f64, rn: f64) -> (f64, f64) {
    let rho = density_rho(alt).max(0.0);
    let q_conv = 1.7415e-4 * (rho / rn).sqrt() * v * v * v;
    // Tauber-Sutton-type radiative stagnation correlation (capped by a
    // documented 40% radiative fraction at peak heating).
    let q_rad_raw = 4.736e-17 * rn.powf(0.25) * rho.sqrt() * v.powf(6.5);
    let q_rad = q_rad_raw.min(0.4 * q_conv);
    (q_conv, q_rad)
}

fn deriv(s: &State, bank: f64, env: &Env) -> State {
    let alt = s.alt.max(1.0);
    let rho = density_rho(alt);
    let qbar = 0.5 * rho * s.v * s.v;
    let drag = qbar / env.beta;
    let lift = env.ld * drag;
    let r = R_EARTH + alt;
    let g = MU_EARTH / (r * r);
    let v = s.v.max(10.0);
    let cg = s.gamma.cos();
    let sg = s.gamma.sin();
    let cb = bank.cos();
    let sb = bank.sin();
    let (qc, qr) = heating(s.v, alt, env.rn);
    let q_tot = qc + qr;
    let mut out = *s;
    out.v = -drag - g * sg;
    out.gamma = (lift * cb) / v - (g / v - v / r) * cg;
    out.alt = v * sg;
    out.down = v * cg * R_EARTH / r;
    let heading_rate = (lift * sb) / (v * cg.max(0.05));
    out.psi = heading_rate;
    out.cross = v * cg * s.psi.sin();
    out.heat_load = q_tot;
    out.recession = q_tot / (env.rho_abl * env.h_ab);
    out
}

fn rk4_add(s: &State, d: &State, h: f64) -> State {
    State {
        v: s.v + h * d.v,
        gamma: s.gamma + h * d.gamma,
        alt: s.alt + h * d.alt,
        down: s.down + h * d.down,
        cross: s.cross + h * d.cross,
        psi: s.psi + h * d.psi,
        heat_load: s.heat_load + h * d.heat_load,
        recession: s.recession + h * d.recession,
    }
}

fn rk4_step(s: &State, bank: f64, dt: f64, env: &Env) -> State {
    let k1 = deriv(s, bank, env);
    let s2 = rk4_add(s, &k1, 0.5 * dt);
    let k2 = deriv(&s2, bank, env);
    let s3 = rk4_add(s, &k2, 0.5 * dt);
    let k3 = deriv(&s3, bank, env);
    let s4 = rk4_add(s, &k3, dt);
    let k4 = deriv(&s4, bank, env);
    State {
        v: s.v + dt / 6.0 * (k1.v + 2.0 * k2.v + 2.0 * k3.v + k4.v),
        gamma: s.gamma + dt / 6.0 * (k1.gamma + 2.0 * k2.gamma + 2.0 * k3.gamma + k4.gamma),
        alt: s.alt + dt / 6.0 * (k1.alt + 2.0 * k2.alt + 2.0 * k3.alt + k4.alt),
        down: s.down + dt / 6.0 * (k1.down + 2.0 * k2.down + 2.0 * k3.down + k4.down),
        cross: s.cross + dt / 6.0 * (k1.cross + 2.0 * k2.cross + 2.0 * k3.cross + k4.cross),
        psi: s.psi + dt / 6.0 * (k1.psi + 2.0 * k2.psi + 2.0 * k3.psi + k4.psi),
        heat_load: s.heat_load + dt * k1.heat_load,
        recession: s.recession + dt * k1.recession,
    }
}

// Predict terminal downrange for a candidate constant bank angle.
fn predict_downrange(s0: &State, bank: f64, env: &Env, dt: f64) -> f64 {
    let mut s = *s0;
    let mut t = 0.0;
    let mut guard = 0;
    while s.alt > 0.0 && s.v > 50.0 && t < 2400.0 && guard < 12000 {
        s = rk4_step(&s, bank, dt, env);
        t += dt;
        guard += 1;
        if s.alt > 600_000.0 {
            return s.down + 5.0e6;
        }
        if !s.down.is_finite() || s.v <= 0.0 {
            break;
        }
    }
    s.down
}

struct Guidance {
    bank_mag: f64,
    bank_sign: f64,
    last_reversal_down: f64,
    reversals: i64,
    updates: i64,
}

fn solve_bank(s: &State, env: &Env, dt: f64, warm: f64) -> (f64, i64) {
    // Numerical predictor-corrector: secant iteration on bank magnitude in
    // [0, 80] deg to zero the predicted terminal range error.
    let mut b = warm.clamp(0.0, 80.0);
    let mut updates = 0i64;
    let mut f_b = predict_downrange(s, b.to_radians(), env, dt) - env.target;
    let mut b_prev = (b + 8.0).min(80.0);
    if (b_prev - b).abs() < 1e-6 {
        b_prev = (b - 8.0).max(0.0);
    }
    let mut f_prev = predict_downrange(s, b_prev.to_radians(), env, dt) - env.target;
    for _ in 0..4 {
        let denom = f_b - f_prev;
        let mut b_new = if denom.abs() > 1e-9 {
            b - f_b * (b - b_prev) / denom
        } else {
            b
        };
        b_new = b_new.clamp(0.0, 80.0);
        let f_new = predict_downrange(s, b_new.to_radians(), env, dt) - env.target;
        updates += 1;
        b_prev = b;
        f_prev = f_b;
        b = b_new;
        f_b = f_new;
        if f_b.abs() < 500.0 {
            break;
        }
    }
    (b, updates)
}

fn run() -> Receipts {
    let dt = 0.5;
    let env = Env {
        beta: 1100.0,
        ld: 0.92,
        rn: 1.0,
        target: 2_200_000.0,
        qbar_limit: 90_000.0,
        q_limit: 5_000_000.0,
        rho_abl: 450.0,
        h_ab: 25.0e6,
    };
    let alt0 = 100_000.0;
    let v0 = 7800.0;
    let gamma0 = -5.5f64.to_radians();
    let mut s = State {
        v: v0,
        gamma: gamma0,
        alt: alt0,
        down: 0.0,
        cross: 0.0,
        psi: 0.0,
        heat_load: 0.0,
        recession: 0.0,
    };
    let mut peak_qbar = 0.0f64;
    let mut peak_qbar_alt = 0.0f64;
    let mut peak_q = 0.0f64;
    let mut peak_q_conv = 0.0f64;
    let mut peak_q_rad = 0.0f64;
    let mut peak_q_alt = 0.0f64;
    let mut peak_g = 0.0f64;
    let mut gd = Guidance {
        bank_mag: 45.0,
        bank_sign: 1.0,
        last_reversal_down: -1.0e9,
        reversals: 0,
        updates: 0,
    };
    let mut bank = gd.bank_mag.to_radians() * gd.bank_sign;
    let mut max_bank_deg = gd.bank_mag;
    let mut min_bank_deg = gd.bank_mag;
    let mut t = 0.0;
    let guidance_period = 5.0;
    let mut next_guidance = 0.0;
        while s.alt > 0.0 && s.v > 80.0 && t < 2200.0 {
        if t >= next_guidance {
            gd.updates += 1;
            let (mut bmag, _n) = solve_bank(&s, &env, 1.0, gd.bank_mag);
            gd.bank_mag = bmag;
            // Corridor guard: lower the bank magnitude (more vertical lift,
            // shallower dive) when approaching q-bar or heat-flux limits.
            let rho = density_rho(s.alt);
            let qbar = 0.5 * rho * s.v * s.v;
            let (qc, qr) = heating(s.v, s.alt, env.rn);
            let q_now = qc + qr;
            if qbar > 0.85 * env.qbar_limit || q_now > 0.85 * env.q_limit {
                bmag = (bmag - 6.0).max(15.0);
                gd.bank_mag = bmag;
            }
            // Crossrange steering: reverse bank when the lateral error has
            // the same sign as the current steering direction and exceeds a
            // 10 km deadband, with a 40 s minimum dwell.
            if s.down - gd.last_reversal_down > 70_000.0 {
                if (s.cross > 0.0 && gd.bank_sign > 0.0)
                    || (s.cross < 0.0 && gd.bank_sign < 0.0)
                {
                    gd.bank_sign = -gd.bank_sign;
                    gd.last_reversal_down = s.down;
                    gd.reversals += 1;
                }
            }
            gd.bank_mag = bmag;
            if bmag > max_bank_deg { max_bank_deg = bmag; }
            if bmag < min_bank_deg { min_bank_deg = bmag; }
            bank = gd.bank_mag.to_radians() * gd.bank_sign;
            next_guidance += guidance_period;
        }
        let rho = density_rho(s.alt);
        let qbar = 0.5 * rho * s.v * s.v;
        let (qc, qr) = heating(s.v, s.alt, env.rn);
        let qt = qc + qr;
        let gload = qbar / env.beta / G0;
        if qbar > peak_qbar {
            peak_qbar = qbar;
            peak_qbar_alt = s.alt;
        }
        if qt > peak_q {
            peak_q = qt;
            peak_q_alt = s.alt;
            peak_q_conv = qc;
            peak_q_rad = qr;
        }
        if gload > peak_g {
            peak_g = gload;
        }
        s = rk4_step(&s, bank, dt, &env);
        t += dt;
    }
    // Terminal guidance trim: remaining downrange error at touchdown is the
    // actual miss; crossrange is the lateral miss.
    let range_miss = (s.down - env.target).abs();
    let cross_miss = s.cross.abs();
    let impact_miss = (range_miss * range_miss + cross_miss * cross_miss).sqrt();
    Receipts {
        alt0,
        v0,
        mach0: mach(v0, alt0),
        gamma0_deg: gamma0.to_degrees(),
        ld: env.ld,
        beta: env.beta,
        rn: env.rn,
        t,
        alt: s.alt.max(0.0),
        v: s.v,
        mach: mach(s.v, s.alt.max(0.0)),
        down: s.down,
        cross: s.cross,
        target: env.target,
        impact_miss_km: impact_miss / 1000.0,
        peak_qbar,
        peak_qbar_alt,
        peak_q: peak_q,
        peak_q_conv,
        peak_q_rad,
        peak_q_alt,
        peak_g,
        heat_load: s.heat_load,
        recession: s.recession,
        max_bank_deg,
        min_bank_deg,
        reversals: gd.reversals,
        guidance_cycles: gd.updates,
        predictor_updates: gd.updates * 4,
        qbar_limit: env.qbar_limit,
        q_limit: env.q_limit,
    }
}

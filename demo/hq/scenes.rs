// REENTRY-REV HQ demo: cinematic scene drawing (pure Rust, std only).
use crate::gfx::*;

fn panel_header(c: &mut Canvas, pre: &Pre, x: f32, y: f32, w: f32, title: &str, sub: &str, accent: Col) {
    c.add_rect(x + 30.0, y + 32.0, 4.0, 30.0, accent, 1.0);
    c.text(x + 48.0, y + 50.0, 26.0, &pre.f_display, title, 0.9, WHITE, 0.98, Align::Left);
    c.text(x + 48.0, y + 78.0, 10.5, &pre.f_medium, sub, 1.2, MUTED, 0.92, Align::Left);
    c.add_rect(x + 30.0, y + 98.0, w - 60.0, 0.8, accent, 0.30);
}

struct RowSpec<'a> {
    label: &'a str,
    value: &'a str,
    vcol: Col,
    vk: f32,
}

fn receipt_row(
    c: &mut Canvas,
    pre: &Pre,
    x: f32,
    right: f32,
    y: f32,
    tl: f32,
    reveal: f32,
    row: &RowSpec,
    accent: Col,
) {
    let p = ease_out_cubic(((tl - reveal) / 0.40).max(0.0));
    if p <= 0.001 {
        return;
    }
    let alpha = p.min(1.0);
    let slide = (1.0 - p) * -12.0;
    c.rrect(x + slide, y + 11.0, 7.0, 7.0, 2.0, accent, 0.95 * alpha);
    c.text(x + 24.0 + slide, y + 20.0, 11.5, &pre.f_medium, row.label, 1.1, [0.62, 0.74, 0.87], 0.95 * alpha, Align::Left);
    c.text(right + slide, y + 20.5, 15.0, &pre.f_mono, row.value, 0.6, row.vcol, row.vk * alpha, Align::Right);
    c.add_rect(x, y + 42.0, right - x, 0.7, accent, 0.14 * alpha);
}

fn bar(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, frac: f32, accent: Col, marker: Option<f32>) {
    c.rrect(x, y, w, h, h * 0.5, [0.07, 0.11, 0.16], 0.92);
    c.rrect_stroke(x, y, w, h, h * 0.5, 0.8, [0.35, 0.48, 0.60], 0.30);
    let fw = (w * clamp01(frac)).max(0.0);
    if fw > 0.5 {
        c.rrect(x, y, fw.max(h), h, h * 0.5, accent, 0.82);
        c.rrect(x, y, fw.max(h), h * 0.45, h * 0.25, lerp3(accent, [1.0, 1.0, 1.0], 0.35), 0.35);
    }
    if let Some(t) = marker {
        let mx = x + w * clamp01(t);
        c.add_rect(mx - 1.0, y - 4.0, 2.0, h + 8.0, [1.0, 1.0, 1.0], 0.85);
    }
}

fn draw_stars(c: &mut Canvas, pre: &Pre, t: f32) {
    for s in &pre.stars {
        let tw = 0.62 + 0.38 * (t * s.speed + s.phase).sin();
        let col = match s.tint {
            0 => [0.72, 0.86, 1.0],
            1 => [1.0, 0.90, 0.78],
            _ => [0.86, 0.80, 1.0],
        };
        c.glow(s.x, s.y, s.rad * 3.8, col, s.bright * tw * 0.55);
    }
}

fn legend(c: &mut Canvas, pre: &Pre, x: f32, y: f32, col: Col, label: &str, alpha: f32) {
    let w = pre.f_mono.width(9.5, label, 0.8);
    c.text(x - w, y, 9.5, &pre.f_mono, label, 0.8, MUTED, 0.85 * alpha, Align::Left);
    c.glow(x - w - 14.0, y - 4.0, 7.0, col, 0.55 * alpha);
    c.rrect(x - w - 17.0, y - 7.0, 5.0, 5.0, 1.2, col, 0.95 * alpha);
}

fn tag_line(c: &mut Canvas, pre: &Pre, x: f32, y: f32, s: &str, col: Col, alpha: f32) {
    c.tag(x, y, 10.0, &pre.f_mono, s, col, alpha);
}

fn iso(x: f32, y: f32, z: f32, cx: f32, cy: f32, s: f32, rot: f32) -> (f32, f32, f32) {
    let (sn, cs) = rot.sin_cos();
    let xr = x * cs - y * sn;
    let yr = x * sn + y * cs;
    (cx + xr * s, cy + yr * s * 0.42 - z * s * 0.88, yr * 0.55 + z * 0.65)
}

fn bez(t: f32, p0: (f32, f32), p1: (f32, f32), p2: (f32, f32)) -> (f32, f32) {
    let u = 1.0 - t;
    (
        u * u * p0.0 + 2.0 * u * t * p1.0 + t * t * p2.0,
        u * u * p0.1 + 2.0 * u * t * p1.1 + t * t * p2.1,
    )
}

// ------------------------------------------------------------ scene 1: hypersonic entry guidance

pub fn draw_scene1(c: &mut Canvas, pre: &Pre, tl: f32) {
    let accent = A1;
    let warm = [1.0, 0.56, 0.30];
    c.panel(PX, PY, PW, PH, accent);
    c.set_clip(PX + 2.0, PY + 2.0, PW - 4.0, PH - 4.0);

    let ex = PX + 330.0;
    let ey = PY + 430.0;
    let er = 205.0;
    c.glow(ex, ey, 360.0, [0.10, 0.30, 0.72], 0.16);
    c.draw_earth(ex, ey, er, 0.75 + tl * 0.045, [-0.55, 0.42, 0.72], 1.0, 0.34);
    c.ring(ex, ey, er + 7.0, 2.2, A1, 0.32 + 0.08 * pulse(tl, 0.7));
    c.ring(ex, ey, er + 16.0, 1.0, [0.42, 0.72, 1.0], 0.18);
    // Orbital guide arcs around the limb.
    for (r, k) in [(1.32f32, 0.22f32), (1.48, 0.14)] {
        draw_orbit_ring(c, r, 0.55, 0.4, 0.35 + tl * 0.03, 0.42, ex, ey, er, accent, k, 180, false);
    }

    // Entry trajectory: guide path, traveled path, vehicle and target.
    let p0 = (PX + 110.0, PY + 150.0);
    let p1 = (PX + 390.0, PY + 160.0);
    let p2 = (PX + 640.0, PY + 560.0);
    let mut prev = bez(0.0, p0, p1, p2);
    for i in 1..=90 {
        let t = i as f32 / 90.0;
        let p = bez(t, p0, p1, p2);
        c.line_a(prev.0, prev.1, p.0, p.1, [0.42, 0.66, 0.84], 0.42, 1.2);
        prev = p;
    }
    let prog = smoothstep(0.25, 6.4, tl);
    let nseg = (prog * 110.0).max(1.0) as i32;
    let mut prev = bez(0.0, p0, p1, p2);
    for i in 1..=nseg {
        let t = prog * i as f32 / nseg as f32;
        let p = bez(t, p0, p1, p2);
        c.line(prev.0, prev.1, p.0, p.1, accent, 0.90, 2.0);
        prev = p;
    }
    let vp = bez(prog, p0, p1, p2);
    c.glow(vp.0, vp.1, 86.0, [1.0, 0.42, 0.16], 0.55);
    c.glow(vp.0, vp.1, 34.0, A4, 0.85);
    c.dot(vp.0, vp.1, 4.5, [1.0, 0.94, 0.78], 1.0);
    c.brackets(vp.0, vp.1, 22.0, A4, 0.55 + 0.25 * pulse(tl, 1.4), 9.0, 1.2);
    // Target crosshair.
    c.brackets(p2.0, p2.1, 26.0, A3, 0.90, 12.0, 1.4);
    c.glow(p2.0, p2.1, 40.0, A3, 0.20);
    c.text(p2.0 - 34.0, p2.1 + 46.0, 9.5, &pre.f_mono, "TARGET", 0.8, A3, 0.95, Align::Left);

    // Corridor gauges inside the viewport.
    let gx = PX + 690.0;
    let gy = PY + 132.0;
    c.text(gx, gy, 10.0, &pre.f_mono, "ENTRY CORRIDORS", 0.8, [0.76, 0.92, 1.0], 0.92, Align::Left);
    c.text(gx, gy + 46.0, 9.5, &pre.f_mono, "Q-BAR 64.5 / 90 KPA", 0.7, [0.72, 0.88, 0.98], 0.90, Align::Left);
    bar(c, gx, gy + 58.0, 320.0, 10.0, 64.5 / 90.0, A1, Some(1.0));
    c.text(gx, gy + 106.0, 9.5, &pre.f_mono, "HEATING 4.06 / 5.0 MW/M2", 0.7, [0.72, 0.88, 0.98], 0.90, Align::Left);
    bar(c, gx, gy + 118.0, 320.0, 10.0, 4.06 / 5.0, A4, Some(1.0));
    c.text(gx, gy + 172.0, 10.0, &pre.f_mono, "MISS 2.854 KM", 0.7, [0.76, 0.96, 0.82], 0.94, Align::Left);
    c.text(gx, gy + 206.0, 10.0, &pre.f_mono, "RANGE 2,200 KM", 0.7, [0.72, 0.88, 0.98], 0.90, Align::Left);
    let bank = (tl * 1.7).sin() * 0.5 + 0.5;
    bar(c, gx, gy + 226.0, 320.0, 8.0, bank, A3, Some(0.5));
    c.text(gx, gy + 258.0, 9.5, &pre.f_mono, "BANK REVERSALS 14", 0.7, [0.72, 0.88, 0.98], 0.90, Align::Left);
    c.text(gx, gy + 306.0, 9.0, &pre.f_mono, "PREDICTOR-CORRECTOR / 524 UPDATES", 0.6, [0.62, 0.84, 0.96], 0.86, Align::Left);
    c.text(gx, gy + 332.0, 9.0, &pre.f_mono, "ANE SINGLE TICK 43.0 US", 0.6, A3, 0.92, Align::Left);

    tag_line(c, pre, PX + 26.0, PY + 34.0, "3D HYPERSONIC ENTRY / MACH 27.95 / 7.8 KM/S", [0.78, 0.92, 1.0], 0.92);
    legend(c, pre, PX + PW - 26.0, PY + 34.0, A1, "GUIDANCE TRACK", 1.0);
    legend(c, pre, PX + PW - 26.0, PY + 54.0, warm, "PEAK HEATING", 1.0);
    tag_line(c, pre, PX + 26.0, PY + PH - 28.0, "PREDICTOR-CORRECTOR BANK / 524 UPDATES / ANE 43.0 US", [0.70, 0.88, 1.0], 0.92);
    c.reset_clip();
    c.rrect_stroke(PX, PY, PW, PH, 16.0, 1.0, accent, 0.45);

    c.panel(RX, PY, RW, PH, accent);
    panel_header(c, pre, RX, PY, RW, "ENTRY GUIDANCE", "EXTENDED PHASE SPACE / SUTTON-GRAVES + RADIATIVE / Q-BAR CORRIDOR", accent);
    let rows = [
        RowSpec { label: "MACH / VELOCITY", value: "27.95 / 7.8 KM/S", vcol: [0.78, 0.95, 1.0], vk: 0.96 },
        RowSpec { label: "PEAK Q-BAR", value: "64.5 KPA", vcol: [0.78, 0.95, 1.0], vk: 0.96 },
        RowSpec { label: "PEAK HEATING", value: "4.06 MW/M2", vcol: A4, vk: 0.98 },
        RowSpec { label: "IMPACT MISS", value: "2.854 KM / 2,200 KM", vcol: [0.78, 0.95, 1.0], vk: 0.96 },
        RowSpec { label: "ANE SINGLE TICK", value: "43.0 US", vcol: A3, vk: 0.98 },
        RowSpec { label: "PREDICTOR UPDATES", value: "524", vcol: [0.78, 0.95, 1.0], vk: 0.96 },
        RowSpec { label: "ENERGY DRIFT", value: "0", vcol: A3, vk: 0.98 },
        RowSpec { label: "REVCHECK MAX DELTA", value: "0", vcol: A4, vk: 0.98 },
        RowSpec { label: "LANDAUER FLOOR", value: "0.000E0 J", vcol: A3, vk: 0.97 },
    ];
    let x = RX + 36.0;
    let right = RX + RW - 36.0;
    for (i, row) in rows.iter().enumerate() {
        receipt_row(c, pre, x, right, PY + 110.0 + i as f32 * 47.0, tl, 0.40 + i as f32 * 0.26, row, accent);
    }
    let yy = PY + 552.0;
    c.text(x, yy + 16.0, 10.5, &pre.f_medium, "GUIDANCE CYCLE", 1.2, MUTED, 0.9, Align::Left);
    c.text(right, yy + 18.0, 18.0, &pre.f_mono, &format!("{:03} / 131", (tl * 18.0) as i32 + 1), 0.8, [0.82, 0.96, 1.0], 0.95, Align::Right);
    bar(c, x, yy + 30.0, right - x, 10.0, clamp01(0.55 + 0.06 * (tl * 1.2).sin()), accent, None);
    c.text(x, yy + 64.0, 9.5, &pre.f_mono, "Q-BAR CORRIDOR OK / THERMAL CORRIDOR OK / RANGE CORRIDOR OK", 0.5, [0.60, 0.82, 0.94], 0.90, Align::Left);
    let chip_y = yy + 78.0;
    c.rrect(x, chip_y, right - x, 26.0, 7.0, mulc(accent, 0.10), 0.85);
    c.rrect_stroke(x, chip_y, right - x, 26.0, 7.0, 0.8, accent, 0.35);
    c.text(x + 12.0, chip_y + 17.5, 10.0, &pre.f_mono, "122,818 GATES / ENERGY DELTA 0 / ALL CORRIDORS OK", 0.5, [0.80, 0.93, 1.0], 0.92, Align::Left);

    c.text(64.0, 900.0, 11.0, &pre.f_mono, "MACH 27.95 / 7.8 KM/S / PEAK Q-BAR 64.5 KPA / HEATING 4.06 MW/M2 / MISS 2.854 KM", 0.6, [0.58, 0.80, 0.92], 0.88, Align::Left);
    c.text(64.0, 926.0, 10.0, &pre.f_medium, "RK4 3-DOF US76 ENTRY / SUTTON-GRAVES + RADIATIVE HEATING / PREDICTOR-CORRECTOR BANK", 1.4, DIM, 0.9, Align::Left);
}

// ------------------------------------------------------------ scene 2: encrypted range screening

pub fn draw_scene2(c: &mut Canvas, pre: &Pre, tl: f32) {
    let accent = A2;
    c.panel(PX, PY, PW, PH, accent);
    c.set_clip(PX + 2.0, PY + 2.0, PW - 4.0, PH - 4.0);

    // Corridor grid.
    let x0 = PX + 70.0;
    let y0 = PY + 118.0;
    let x1 = PX + 560.0;
    let y1 = PY + 574.0;
    c.rrect(x0 - 14.0, y0 - 14.0, (x1 - x0) + 28.0, (y1 - y0) + 28.0, 12.0, [0.012, 0.022, 0.040], 0.56);
    c.rrect_stroke(x0 - 14.0, y0 - 14.0, (x1 - x0) + 28.0, (y1 - y0) + 28.0, 12.0, 0.8, accent, 0.25);
    for i in 0..=10 {
        let gx = x0 + (x1 - x0) * i as f32 / 10.0;
        c.add_rect(gx, y0, 0.7, y1 - y0, [0.24, 0.34, 0.48], 0.22);
    }
    for i in 0..=9 {
        let gy = y0 + (y1 - y0) * i as f32 / 9.0;
        c.add_rect(x0, gy, x1 - x0, 0.7, [0.24, 0.34, 0.48], 0.22);
    }
    // Cleared corridor boundary.
    c.rrect_stroke(x0 + 34.0, y0 + 28.0, (x1 - x0) - 68.0, (y1 - y0) - 56.0, 14.0, 1.4, A3, 0.72);
    c.rrect_topglow(x0 + 34.0, y0 + 28.0, (x1 - x0) - 68.0, (y1 - y0) - 56.0, 14.0, A3, 0.10);
    c.tag(x0 + 48.0, y0 + 52.0, 9.5, &pre.f_mono, "CLEARED SAFETY CORRIDOR", [0.74, 1.0, 0.86], 0.92);

    // Moving encrypted impact footprint polygon.
    let cx = (x0 + x1) * 0.5 + (tl * 0.55).sin() * 68.0;
    let cy = (y0 + y1) * 0.53 + (tl * 0.73).cos() * 34.0;
    let mut pts: Vec<(f32, f32)> = Vec::new();
    for k in 0..7 {
        let a = k as f32 / 7.0 * std::f32::consts::TAU + tl * 0.14;
        let r = if k % 2 == 0 { 86.0 } else { 60.0 };
        pts.push((cx + r * a.cos() * 1.35, cy + r * a.sin() * 0.80));
    }
    c.glow(cx, cy, 150.0, A2, 0.18);
    for k in 0..pts.len() {
        let a = pts[k];
        let b = pts[(k + 1) % pts.len()];
        c.line(a.0, a.1, b.0, b.1, A2, 0.90, 2.0);
        c.dot(a.0, a.1, 3.0, A4, 0.90);
    }
    c.tag(cx - 92.0, cy - 4.0, 9.5, &pre.f_mono, "ENCRYPTED FOOTPRINT", [1.0, 0.84, 1.0], 0.95);
    c.text(x0 + 44.0, y1 - 42.0, 9.5, &pre.f_mono, "FIELDS 40 / FOOTPRINT INSIDE = 1", 0.7, [0.82, 0.96, 0.92], 0.90, Align::Left);

    // Garbled gate lattice.
    let gx0 = PX + 640.0;
    let gy0 = PY + 124.0;
    c.text(gx0, gy0, 10.0, &pre.f_mono, "YAO GARBLED CORRIDOR CIRCUIT", 0.7, [0.94, 0.80, 1.0], 0.92, Align::Left);
    for row in 0..10 {
        for col in 0..8 {
            let xx = gx0 + col as f32 * 42.0;
            let yy = gy0 + 46.0 + row as f32 * 30.0;
            let f = ((tl * 2.2 + row as f32 * 0.37 + col as f32 * 0.61).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
            let colr = if (row + col) % 5 == 0 { A4 } else { A2 };
            c.rrect(xx, yy, 30.0, 18.0, 4.0, [0.10, 0.14, 0.24], 0.95);
            c.rrect_stroke(xx, yy, 30.0, 18.0, 4.0, 0.8, colr, 0.30 + 0.45 * f);
            c.add_rect(xx + 4.0, yy + 5.0, 4.0, 8.0, colr, 0.25 + 0.55 * f);
            c.add_rect(xx + 12.0, yy + 8.0, 12.0, 2.0, colr, 0.20 + 0.50 * f);
        }
    }
    c.text(gx0, gy0 + 374.0, 9.5, &pre.f_mono, "53,308 GATES / 596,552 PROBES", 0.7, [0.86, 0.78, 0.98], 0.90, Align::Left);
    c.text(gx0, gy0 + 410.0, 9.5, &pre.f_mono, "WRONG-KEY COLLISIONS = 0", 0.7, A3, 0.95, Align::Left);
    c.text(gx0, gy0 + 452.0, 9.5, &pre.f_mono, "DP EPS 1.5 WITHIN BUDGET 2.0", 0.7, [0.86, 0.78, 0.98], 0.90, Align::Left);
    bar(c, gx0, gy0 + 468.0, 300.0, 10.0, 0.75, A2, Some(1.0));
    c.text(gx0, gy0 + 506.0, 9.5, &pre.f_mono, "OVER-BUDGET EPS 1: FAIL-CLOSED", 0.7, A4, 0.92, Align::Left);

    tag_line(c, pre, PX + 26.0, PY + 34.0, "PRIVACY-PRESERVING RANGE SAFETY / BLIND FOOTPRINT SCREENING", [0.94, 0.82, 1.0], 0.92);
    legend(c, pre, PX + PW - 26.0, PY + 34.0, A2, "GARBLED CIRCUIT", 1.0);
    legend(c, pre, PX + PW - 26.0, PY + 54.0, A3, "CLEARED CORRIDOR", 1.0);
    tag_line(c, pre, PX + 26.0, PY + PH - 28.0, "CLASSIFIED MASS / L-D / GUIDANCE NEVER RELEASED", [0.92, 0.80, 0.98], 0.92);
    c.reset_clip();
    c.rrect_stroke(PX, PY, PW, PH, 16.0, 1.0, accent, 0.45);

    c.panel(RX, PY, RW, PH, accent);
    panel_header(c, pre, RX, PY, RW, "BLIND RANGE SCREEN", "40-FIELD YAO GARBLED CIRCUIT / FAIL-CLOSED DP BUDGET", accent);
    let rows = [
        RowSpec { label: "ENC_REV FIELDS", value: "40", vcol: [0.92, 0.86, 1.0], vk: 0.96 },
        RowSpec { label: "GARBLED GATES", value: "53,308", vcol: [0.92, 0.86, 1.0], vk: 0.96 },
        RowSpec { label: "WRONG-KEY COLLISIONS", value: "0", vcol: A3, vk: 0.98 },
        RowSpec { label: "FOOTPRINT / CORRIDOR", value: "INSIDE = 1", vcol: [0.92, 0.86, 1.0], vk: 0.96 },
        RowSpec { label: "CLASSIFIED MASS + L/D", value: "HIDDEN", vcol: [0.92, 0.86, 1.0], vk: 0.96 },
        RowSpec { label: "DP COMPOSED", value: "EPS 1.5 WITHIN 2.0", vcol: A2, vk: 0.98 },
        RowSpec { label: "OVER-BUDGET EPS 1", value: "FAIL-CLOSED", vcol: A4, vk: 0.98 },
        RowSpec { label: "REWIND MAX DELTA", value: "0", vcol: A4, vk: 0.98 },
        RowSpec { label: "LANDAUER FLOOR", value: "0.000E0 J", vcol: A3, vk: 0.97 },
    ];
    let x = RX + 36.0;
    let right = RX + RW - 36.0;
    for (i, row) in rows.iter().enumerate() {
        receipt_row(c, pre, x, right, PY + 110.0 + i as f32 * 47.0, tl, 0.40 + i as f32 * 0.26, row, accent);
    }
    let yy = PY + 552.0;
    c.text(x, yy + 16.0, 10.5, &pre.f_medium, "PRIVACY BUDGET", 1.2, MUTED, 0.9, Align::Left);
    c.text(right, yy + 18.0, 18.0, &pre.f_mono, "EPS 1.5 / 2.0", 0.8, [0.94, 0.84, 1.0], 0.95, Align::Right);
    bar(c, x, yy + 30.0, right - x, 10.0, 0.75, accent, Some(1.0));
    c.text(x, yy + 64.0, 9.5, &pre.f_mono, "WRONG-KEY COLLISIONS 0 / FOOTPRINT INSIDE 1 / FAIL-CLOSED", 0.5, [0.86, 0.78, 0.98], 0.90, Align::Left);
    let chip_y = yy + 78.0;
    c.rrect(x, chip_y, right - x, 26.0, 7.0, mulc(accent, 0.10), 0.85);
    c.rrect_stroke(x, chip_y, right - x, 26.0, 7.0, 0.8, accent, 0.35);
    c.text(x + 12.0, chip_y + 17.5, 10.0, &pre.f_mono, "ENC_REV 40 FIELDS / 596,552 PROBES / ZERO COLLISIONS", 0.5, [0.92, 0.86, 1.0], 0.92, Align::Left);

    c.text(64.0, 900.0, 11.0, &pre.f_mono, "ENC_REV 0 WRONG-KEY COLLISIONS / FOOTPRINT INSIDE CORRIDOR / DP EPS 1.5 WITHIN 2.0 / FAIL-CLOSED", 0.6, [0.58, 0.80, 0.92], 0.88, Align::Left);
    c.text(64.0, 926.0, 10.0, &pre.f_medium, "YAO GARBLED CIRCUIT / BLIND FOOTPRINT CHECK / CLASSIFIED MASS AND L/D HIDDEN", 1.4, DIM, 0.9, Align::Left);
}

// ------------------------------------------------------------ scene 3: plasma blackout + TPS ablation

pub fn draw_scene3(c: &mut Canvas, pre: &Pre, tl: f32) {
    let accent = A3;
    c.panel(PX, PY, PW, PH, accent);
    c.set_clip(PX + 2.0, PY + 2.0, PW - 4.0, PH - 4.0);

    let cx = PX + 300.0;
    let cy = PY + 390.0;
    let s = 92.0f32;
    let rot = 0.42 + tl * 0.06;
    c.glow(cx, cy - 30.0, 330.0, [0.08, 0.30, 0.24], 0.16);
    // 8-cell plasma sheath lattice.
    let mut cells: Vec<(f32, f32, f32, f32)> = Vec::new();
    for ix in -1..=1 {
        if ix == 0 {
            continue;
        }
        for iy in -1..=1 {
            if iy == 0 {
                continue;
            }
            for iz in 0..=1 {
                let x = ix as f32 * 0.82;
                let y = iy as f32 * 0.82;
                let z = iz as f32 * 1.15 - 0.55;
                let (px, py, depth) = iso(x, y, z, cx, cy, s, rot);
                cells.push((px, py, depth, (ix + iy + iz * 2) as f32));
            }
        }
    }
    cells.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap());
    for (px, py, _z, id) in cells {
        let pulse_k = 0.42 + 0.35 * (tl * 3.4 + id * 0.9).sin().abs();
        c.glow(px, py, 52.0, A1, 0.26 + 0.28 * pulse_k);
        c.rrect(px - 21.0, py - 21.0, 42.0, 42.0, 7.0, [0.10, 0.20, 0.28], 0.90);
        c.rrect_stroke(px - 21.0, py - 21.0, 42.0, 42.0, 7.0, 1.0, A1, 0.55);
        for k in 0..3 {
            let w = 8.0 + (((pulse_k * 18.0) as i32 + k * 4) % 16) as f32;
            c.add_rect(px - 11.0, py - 11.0 + k as f32 * 7.0, w, 3.0, A1, 0.30 + 0.40 * pulse_k);
        }
    }
    // Capsule / heat shield silhouette in the middle.
    c.glow(cx, cy, 125.0, [1.0, 0.42, 0.16], 0.30 + 0.16 * (tl * 4.0).sin().abs());
    c.rrect(cx - 54.0, cy - 44.0, 108.0, 88.0, 12.0, [0.13, 0.18, 0.24], 0.96);
    c.rrect_topglow(cx - 54.0, cy - 44.0, 108.0, 88.0, 12.0, A4, 0.22);
    c.rrect_stroke(cx - 54.0, cy - 44.0, 108.0, 88.0, 12.0, 1.4, A4, 0.85);
    c.rrect(cx - 38.0, cy + 28.0, 76.0, 10.0, 4.0, A4, 0.65);
    c.text(cx - 24.0, cy + 4.0, 14.0, &pre.f_display, "TPS", 1.0, [1.0, 0.92, 0.78], 0.96, Align::Left);
    c.tag(cx - 104.0, cy + 160.0, 9.5, &pre.f_mono, "8-CELL PLASMA SHEATH / 3D 2x2x2", [0.78, 1.0, 0.88], 0.90);

    // RF waveform with blackout gap.
    let rx0 = PX + 640.0;
    let ry0 = PY + 190.0;
    let rw = 340.0f32;
    c.text(rx0, PY + 112.0, 10.0, &pre.f_mono, "RF LINK / BLACKOUT WINDOW", 0.7, [0.80, 1.0, 0.90], 0.92, Align::Left);
    c.rrect(rx0 - 14.0, ry0 - 48.0, rw + 28.0, 96.0, 12.0, [0.012, 0.022, 0.040], 0.56);
    c.rrect_stroke(rx0 - 14.0, ry0 - 48.0, rw + 28.0, 96.0, 12.0, 0.8, accent, 0.25);
    let mut prev = (rx0, ry0);
    for k in 1..100 {
        let t = k as f32 / 99.0;
        let x = rx0 + t * rw;
        let in_gap = t > 0.34 && t < 0.62;
        let amp = if in_gap { 1.5 } else { 26.0 };
        let y = ry0 - amp * (t * 32.0 + tl * 3.0).sin();
        if k > 1 {
            c.line(prev.0, prev.1, x, y, if in_gap { A4 } else { A1 }, 0.82, 1.4);
        }
        prev = (x, y);
    }
    c.rrect(rx0 + rw * 0.34, ry0 - 34.0, rw * 0.28, 68.0, 8.0, [0.35, 0.10, 0.12], 0.30);
    c.text(rx0 + rw * 0.36, ry0 + 48.0, 9.5, &pre.f_mono, "BLACKOUT TICK 13", 0.7, A4, 0.92, Align::Left);

    // TPS ablation bar and constant memory block.
    c.text(rx0, PY + 310.0, 10.0, &pre.f_mono, "TPS RECESSION 35.798 MM", 0.7, [0.82, 1.0, 0.90], 0.92, Align::Left);
    bar(c, rx0, PY + 326.0, 330.0, 12.0, 35.798 / 50.0, A3, Some(35.798 / 50.0));
    c.text(rx0, PY + 378.0, 9.5, &pre.f_mono, "4 MIB CONSTANT STATE / 43,341 GATES", 0.7, [0.76, 0.96, 0.86], 0.90, Align::Left);
    for row in 0..4 {
        for col in 0..10 {
            let on = ((row * 10 + col) as f32 * 0.37 + tl * 2.0).sin() * 0.5 + 0.5;
            let xx = rx0 + col as f32 * 33.0;
            let yy = PY + 404.0 + row as f32 * 26.0;
            c.rrect(xx, yy, 26.0, 18.0, 4.0, [0.08, 0.16, 0.14], 0.95);
            c.rrect_stroke(xx, yy, 26.0, 18.0, 4.0, 0.8, A3, 0.20 + 0.50 * on);
            c.add_rect(xx + 4.0, yy + 7.0, 18.0, 3.0, A3, 0.25 + 0.55 * on);
        }
    }
    c.text(rx0, PY + 548.0, 9.0, &pre.f_mono, "EXACT UNCALL / UNLEARN MAX DELTA 0", 0.6, [0.74, 0.98, 0.84], 0.88, Align::Left);

    tag_line(c, pre, PX + 26.0, PY + 34.0, "PLASMA SHEATH / 8 CELLS / BLACKOUT TICK 13", [0.78, 1.0, 0.88], 0.92);
    legend(c, pre, PX + PW - 26.0, PY + 34.0, A1, "PLASMA CELL", 1.0);
    legend(c, pre, PX + PW - 26.0, PY + 54.0, A4, "HEAT SHIELD", 1.0);
    tag_line(c, pre, PX + 26.0, PY + PH - 28.0, "REVTRAIN TPS + DENSITY SHEAR / EXACT UNCALL", [0.74, 0.98, 0.84], 0.92);
    c.reset_clip();
    c.rrect_stroke(PX, PY, PW, PH, 16.0, 1.0, accent, 0.45);

    c.panel(RX, PY, RW, PH, accent);
    panel_header(c, pre, RX, PY, RW, "BLACKOUT + TPS", "8-CELL SHEATH / TPS RECESSION FIT / 4 MiB CONSTANT-MEMORY REVTRAIN", accent);
    let rows = [
        RowSpec { label: "TPS RECESSION", value: "35.798 MM", vcol: A4, vk: 0.98 },
        RowSpec { label: "REVTRAIN GATES", value: "43,341", vcol: [0.84, 1.0, 0.90], vk: 0.96 },
        RowSpec { label: "CONSTANT STATE", value: "4 MIB", vcol: [0.84, 1.0, 0.90], vk: 0.96 },
        RowSpec { label: "PLASMA CELLS", value: "8 / 3D 2X2X2", vcol: [0.84, 1.0, 0.90], vk: 0.96 },
        RowSpec { label: "THERMOCOUPLE FIT", value: "1", vcol: A3, vk: 0.98 },
        RowSpec { label: "UNLEARN MAX DELTA", value: "0", vcol: A4, vk: 0.98 },
        RowSpec { label: "ANE PARITY", value: "VM == VERILOG == E5RT", vcol: A2, vk: 0.97 },
        RowSpec { label: "LANDAUER FLOOR", value: "0.000E0 J", vcol: A3, vk: 0.97 },
        RowSpec { label: "BLACKOUT TICK", value: "13", vcol: A4, vk: 0.98 },
    ];
    let x = RX + 36.0;
    let right = RX + RW - 36.0;
    for (i, row) in rows.iter().enumerate() {
        receipt_row(c, pre, x, right, PY + 110.0 + i as f32 * 47.0, tl, 0.40 + i as f32 * 0.26, row, accent);
    }
    let yy = PY + 552.0;
    c.text(x, yy + 16.0, 10.5, &pre.f_medium, "TPS ABLATION FIT", 1.2, MUTED, 0.9, Align::Left);
    c.text(right, yy + 18.0, 18.0, &pre.f_mono, "35.798 MM", 0.8, [0.86, 1.0, 0.92], 0.95, Align::Right);
    bar(c, x, yy + 30.0, right - x, 10.0, 35.798 / 50.0, accent, Some(35.798 / 50.0));
    c.text(x, yy + 64.0, 9.5, &pre.f_mono, "4 MIB CONSTANT STATE / 43,341 GATES / UNLEARN MAX DELTA 0", 0.5, [0.74, 0.98, 0.84], 0.90, Align::Left);
    let chip_y = yy + 78.0;
    c.rrect(x, chip_y, right - x, 26.0, 7.0, mulc(accent, 0.10), 0.85);
    c.rrect_stroke(x, chip_y, right - x, 26.0, 7.0, 0.8, accent, 0.35);
    c.text(x + 12.0, chip_y + 17.5, 10.0, &pre.f_mono, "REVTRAIN 43,341 GATES / 4 MiB CONSTANT STATE / EXACT UNCALL", 0.5, [0.86, 0.98, 0.90], 0.92, Align::Left);

    c.text(64.0, 900.0, 11.0, &pre.f_mono, "TPS RECESSION 35.798 MM / REVTRAIN 43,341 GATES / 4 MIB CONSTANT STATE / UNLEARN MAX DELTA 0", 0.6, [0.58, 0.80, 0.92], 0.88, Align::Left);
    c.text(64.0, 926.0, 10.0, &pre.f_medium, "8-CELL PLASMA SHEATH / RF BLACKOUT / TPS RECESSION FIT / 4 MiB CONSTANT-MEMORY REVTRAIN", 1.4, DIM, 0.9, Align::Left);
}

// ------------------------------------------------------------ scene 4: zero-checkpoint rewind

fn rewind_signal(tick: f32) -> f32 {
    0.60 - 0.33 * (-tick * 0.085).exp() + 0.12 * (tick * 0.62).sin() * (-tick * 0.055).exp() + 0.16 * (-((tick - 13.0) * 0.34).powi(2)).exp()
}

pub fn draw_scene4(c: &mut Canvas, pre: &Pre, tl: f32) {
    let going_back = tl >= 3.4 && tl < 6.7;
    let recovered = tl >= 6.7;
    let accent = if recovered {
        A3
    } else if going_back {
        A2
    } else {
        A4
    };
    let tick = if tl < 3.4 {
        (tl / 3.4 * 24.0).clamp(0.0, 24.0)
    } else if tl < 6.7 {
        24.0 - (tl - 3.4) / 3.3 * 11.0
    } else {
        13.0
    };
    c.panel(PX, PY, PW, PH, accent);
    c.set_clip(PX + 2.0, PY + 2.0, PW - 4.0, PH - 4.0);
    c.glow(PX + PW * 0.5, PY + 420.0, 500.0, [0.14, 0.10, 0.28], 0.13);

    // Four-stage reversible pipeline.
    let stages = [
        ("ENTRY", "GUIDANCE"),
        ("RANGE", "SCREEN"),
        ("TPS", "REVTRAIN"),
        ("BLACKOUT", "REWIND"),
    ];
    let sx0 = PX + 66.0;
    let sw = 232.0;
    let sy = PY + 74.0;
    for i in 0..4 {
        let x = sx0 + i as f32 * (sw + 20.0);
        let active = recovered || (tick as usize / 6) == i;
        let col = if active { accent } else { [0.34, 0.46, 0.58] };
        c.rrect(x, sy, sw, 70.0, 12.0, [0.02, 0.035, 0.06], 0.80);
        c.rrect_topglow(x, sy, sw, 70.0, 12.0, col, 0.16);
        c.rrect_stroke(x, sy, sw, 70.0, 12.0, 1.0, col, 0.55);
        c.text(x + 17.0, sy + 31.0, 13.0, &pre.f_display, stages[i].0, 0.7, lerp3(col, WHITE, 0.45), 0.96, Align::Left);
        c.text(x + 17.0, sy + 55.0, 9.0, &pre.f_mono, stages[i].1, 0.9, MUTED, 0.9, Align::Left);
        if i < 3 {
            let ax = x + sw + 2.0;
            c.add_rect(ax, sy + 34.0, 16.0, 1.2, accent, 0.7);
            c.line(ax + 12.0, sy + 30.0, ax + 16.0, sy + 34.5, accent, 0.7, 1.2);
            c.line(ax + 12.0, sy + 39.0, ax + 16.0, sy + 34.5, accent, 0.7, 1.2);
        }
    }

    // Rewind graph.
    let gx0 = PX + 74.0;
    let gx1 = PX + PW - 74.0;
    let gy0 = PY + 194.0;
    let gy1 = PY + PH - 112.0;
    let gw = gx1 - gx0;
    let gh = gy1 - gy0;
    for i in 0..=5 {
        let yy = gy0 + gh * i as f32 / 5.0;
        c.add_rect(gx0, yy, gw, 0.7, [0.28, 0.40, 0.52], 0.18);
    }
    for i in 0..=24 {
        let xx = gx0 + gw * i as f32 / 24.0;
        c.add_rect(xx, gy0, 0.7, gh, [0.28, 0.40, 0.52], 0.11);
    }
    let val = |t: f32| -> f32 { rewind_signal(t) };
    let mut prev_full: Option<(f32, f32)> = None;
    for i in 0..=280 {
        let t = i as f32 / 280.0 * 24.0;
        let x = gx0 + gw * t / 24.0;
        let y = gy1 - (val(t) / 1.05) * gh * 0.82 - gh * 0.08;
        if let Some((px, py)) = prev_full {
            c.line(px, py, x, y, accent, 0.15, 0.9);
        }
        prev_full = Some((x, y));
    }
    // Trigger tick marker at 13.
    let tx13 = gx0 + gw * 13.0 / 24.0;
    c.add_rect(tx13, gy0, 1.2, gh, [0.80, 0.62, 1.0], 0.48);
    let ty13 = gy1 - (val(13.0) / 1.05) * gh * 0.82 - gh * 0.08;
    c.tag(tx13 - 74.0, (gy0 + 24.0).max(ty13 - 42.0), 9.0, &pre.f_mono, "TRIGGER TICK 13", [0.88, 0.76, 1.0], 0.92);
    // Traveled trail.
    let lo = (tick - 3.4).max(0.0);
    let hi = tick;
    let mut prev_t: Option<(f32, f32)> = None;
    for i in 0..=180 {
        let t = lo + (hi - lo) * i as f32 / 180.0;
        let x = gx0 + gw * t / 24.0;
        let y = gy1 - (val(t) / 1.05) * gh * 0.82 - gh * 0.08;
        if let Some((px, py)) = prev_t {
            c.line(px, py, x, y, accent, 0.80, 2.0);
        }
        prev_t = Some((x, y));
    }
    let mx = gx0 + gw * tick / 24.0;
    let my = gy1 - (val(tick) / 1.05) * gh * 0.82 - gh * 0.08;
    c.ring(mx, my, 18.0, 2.0, accent, 0.86);
    c.glow(mx, my, 48.0, accent, 0.32);
    c.dot(mx, my, 4.2, lerp3(accent, WHITE, 0.45), 1.0);
    // Origin marker.
    let oy = gy1 - (val(0.0) / 1.05) * gh * 0.82 - gh * 0.08;
    let pr = 0.72 + 0.28 * pulse(tl, 0.9);
    c.ring(gx0, oy, 20.0 + if recovered { 4.0 * pr } else { 0.0 }, 1.8, if recovered { A3 } else { [0.72, 0.82, 0.94] }, 0.65 * pr);
    c.tag(gx0 + 28.0, (gy0 + 24.0).max(oy - 40.0), 9.0, &pre.f_mono, "ORIGIN TICK 0", [0.76, 0.86, 0.98], 0.88);
    c.text(gx0, gy0 - 12.0, 9.5, &pre.f_mono, "REVERSIBLE STATE TRACE / 24-TICK HORIZON", 0.65, MUTED, 0.88, Align::Left);
    c.text(gx1, gy0 - 12.0, 9.5, &pre.f_mono, &format!("TICK {:02} / 24", tick.round() as i32), 0.65, [0.80, 0.88, 1.0], 0.90, Align::Right);

    // Trigger cell badge in the open area above the graph.
    c.rrect(tx13 - 86.0, gy0 + 18.0, 172.0, 38.0, 9.0, mulc(A2, 0.12), 0.86);
    c.rrect_stroke(tx13 - 86.0, gy0 + 18.0, 172.0, 38.0, 9.0, 0.9, A2, 0.55);
    c.text(tx13, gy0 + 43.0, 10.0, &pre.f_mono, "CELL (1, 0, 0)", 0.8, [1.0, 0.86, 1.0], 0.95, Align::Center);

    let bottom_tag = if tl < 3.4 {
        ("FORWARD TRACE / 24 TICKS / ZERO STORED SNAPSHOTS", [0.94, 0.90, 0.78])
    } else if going_back {
        ("LIFO UNCALL REWIND / TRIGGER TICK 13 / NO CHECKPOINTS", [1.0, 0.72, 0.96])
    } else {
        ("TRIGGER CELL MATCH / STATE RECOVERED / MAX DELTA 0", [0.72, 0.98, 0.78])
    };
    tag_line(c, pre, PX + 26.0, PY + PH - 28.0, bottom_tag.0, bottom_tag.1, 0.92);
    tag_line(c, pre, PX + 26.0, PY + 34.0, "ZERO-CHECKPOINT BLACKOUT REWIND / LIFO UNCALL", [0.96, 0.90, 0.78], 0.90);
    legend(c, pre, PX + PW - 26.0, PY + 34.0, accent, "BIT-EXACT STATE", 1.0);
    c.reset_clip();
    c.rrect_stroke(PX, PY, PW, PH, 16.0, 1.0, accent, 0.45);

    c.panel(RX, PY, RW, PH, accent);
    panel_header(c, pre, RX, PY, RW, "ZERO-CHECKPOINT REWIND", "LIFO UNCALL / ZERO STORED SNAPSHOTS / BIT-EXACT THREE-PLANE PARITY", accent);
    let rows = [
        RowSpec { label: "ZERO STORED SNAPSHOTS", value: "0", vcol: A4, vk: 0.98 },
        RowSpec { label: "TRIGGER CELL", value: "(1, 0, 0)", vcol: [0.96, 0.90, 0.76], vk: 0.96 },
        RowSpec { label: "TRIGGER TICK", value: "13", vcol: A4, vk: 0.98 },
        RowSpec { label: "REWIND TRIGGER MATCH", value: "1", vcol: A3, vk: 0.98 },
        RowSpec { label: "MAX DELTA", value: "0.000000", vcol: A4, vk: 0.98 },
        RowSpec { label: "UNCALL REVERSAL", value: "BIT-EXACT", vcol: A3, vk: 0.98 },
        RowSpec { label: "LANDAUER FLOOR", value: "0.000E0 J", vcol: A3, vk: 0.97 },
        RowSpec { label: "REVCHECK GATE", value: "MAX|DELTA| 0", vcol: A4, vk: 0.98 },
        RowSpec { label: "BLACKOUT TICKS", value: "24", vcol: [0.96, 0.90, 0.76], vk: 0.96 },
    ];
    let x = RX + 36.0;
    let right = RX + RW - 36.0;
    for (i, row) in rows.iter().enumerate() {
        receipt_row(c, pre, x, right, PY + 110.0 + i as f32 * 47.0, tl, 0.40 + i as f32 * 0.26, row, accent);
    }
    let yy = PY + 552.0;
    c.text(x, yy + 22.0, 20.0, &pre.f_display, "MAX DELTA = 0.000000", 1.0, A4, 0.98, Align::Left);
    bar(c, x, yy + 34.0, right - x, 10.0, if recovered { 1.0 } else { tick / 24.0 }, accent, Some(13.0 / 24.0));
    if recovered {
        let a = 0.75 + 0.25 * pulse(tl, 1.6);
        c.text(x, yy + 64.0, 9.5, &pre.f_mono, "ZERO STORED SNAPSHOTS / TRIGGER CELL (1,0,0) / LIFO UNCALL", 0.65, A3, a, Align::Left);
    } else {
        c.text(x, yy + 64.0, 9.5, &pre.f_mono, "REVCHECK MAX DELTA 0 / LANDAUER 0.000E0 J / NO STATE LOSS", 0.65, [0.60, 0.72, 0.86], 0.88, Align::Left);
    }
    let chip_y = yy + 78.0;
    c.rrect(x, chip_y, right - x, 26.0, 7.0, mulc(accent, 0.10), 0.85);
    c.rrect_stroke(x, chip_y, right - x, 26.0, 7.0, 0.8, accent, 0.35);
    c.text(x + 12.0, chip_y + 17.5, 10.0, &pre.f_mono, "VERILOG == COYOTE VM == HWX ANE / GARBAGE 0 / MAX DELTA 0", 0.5, [0.90, 0.82, 0.66], 0.92, Align::Left);

    c.text(64.0, 900.0, 11.0, &pre.f_mono, "VERILOG == COYOTE VM == HWX ANE / GARBAGE 0 / LANDAUER 0.000E0 J / MAX DELTA 0.000000", 0.6, [0.90, 0.82, 0.66], 0.88, Align::Left);
    c.text(64.0, 926.0, 10.0, &pre.f_medium, "ZERO-CHECKPOINT REWIND / 4 MiB CONSTANT STATE / THREE-PLANE PARITY", 1.4, DIM, 0.9, Align::Left);
}

// ------------------------------------------------------------ chrome

pub fn draw_chrome(c: &mut Canvas, pre: &Pre, t: f32, accent: Col) {
    c.glow(70.0, 40.0, 12.0, accent, 0.55);
    c.rrect(64.0, 34.0, 10.0, 10.0, 2.5, accent, 0.95);
    c.text(86.0, 47.0, 17.0, &pre.f_display, "REENTRY-REV", 1.6, WHITE, 0.95, Align::Left);
    let xw = 86.0 + pre.f_display.width(17.0, "REENTRY-REV", 1.6) + 18.0;
    c.add_rect(xw, 31.0, 1.0, 18.0, [0.30, 0.42, 0.54], 0.65);
    c.text(xw + 18.0, 46.0, 10.5, &pre.f_medium, "EXACT-REVERSIBLE HYPERSONIC ENTRY / TPS / BLIND RANGE SAFETY", 1.2, MUTED, 0.90, Align::Left);
    let secs = t.max(0.0) as u32;
    let cs = ((t.max(0.0) - secs as f32) * 100.0) as u32;
    let tc = format!("00:{:02}.{:02}", secs, cs.min(99));
    c.text(1856.0, 46.0, 11.0, &pre.f_mono, &tc, 1.0, [0.72, 0.86, 0.96], 0.90, Align::Right);
    let tw = pre.f_mono.width(11.0, &tc, 1.0);
    c.text(1856.0 - tw - 22.0, 46.0, 10.0, &pre.f_mono, "4K / 60 FPS", 1.0, DIM, 0.9, Align::Right);
    c.add_rect(64.0, 66.0, 1792.0, 0.8, [0.24, 0.36, 0.48], 0.55);

    let bounds = [(T_S1, T_S2), (T_S2, T_S3), (T_S3, T_S4), (T_S4, T_OUTRO)];
    let labels = [
        "01  HYPERSONIC ENTRY",
        "02  RANGE SCREENING",
        "03  BLACKOUT + TPS",
        "04  ZERO-CHECKPOINT REWIND",
    ];
    let seg_w = 436.0f32;
    let gap = 16.0f32;
    let y = 1024.0f32;
    for i in 0..4 {
        let sx = 64.0 + i as f32 * (seg_w + gap);
        let (t0, t1) = bounds[i];
        let active = t >= t0 && t < t1;
        let done = t >= t1;
        let col = if active { accent } else if done { lerp3(accent, MUTED, 0.55) } else { [0.20, 0.30, 0.40] };
        c.rrect(sx, y, seg_w, 3.0, 1.5, col, if active { 0.95 } else { 0.55 });
        if active {
            let f = clamp01((t - t0) / (t1 - t0));
            let w = (seg_w * f).max(3.0);
            c.glow(sx + w, y + 1.5, 14.0, accent, 0.65);
            c.rrect(sx, y, w, 3.0, 1.5, accent, 1.0);
            c.rrect(sx + w - 2.0, y - 4.5, 4.0, 3.0, 1.0, [1.0, 1.0, 1.0], 0.90);
        }
        let lc = if active { accent } else if done { [0.56, 0.68, 0.80] } else { [0.34, 0.44, 0.55] };
        c.text(sx + 1.0, 1052.0, 9.5, &pre.f_medium, labels[i], 1.4, lc, if active { 0.96 } else { 0.85 }, Align::Left);
    }
    c.text(1856.0, 1052.0, 9.0, &pre.f_mono, "PROOF FILM / 30 SEC", 1.2, DIM, 0.85, Align::Right);
}

// ------------------------------------------------------------ frame dispatch

pub fn render_frame(c: &mut Canvas, pre: &Pre, t: f32) {
    draw_stars(c, pre, t);
    let (scene, tl) = if t < T_S2 {
        (1usize, t - T_S1)
    } else if t < T_S3 {
        (2usize, t - T_S2)
    } else if t < T_S4 {
        (3usize, t - T_S3)
    } else {
        (4usize, t - T_S4)
    };
    let accent = match scene {
        1 => A1,
        2 => A2,
        3 => A3,
        _ => {
            if tl >= 6.7 {
                A3
            } else if tl >= 3.4 {
                A2
            } else {
                A4
            }
        }
    };
    match scene {
        1 => draw_scene1(c, pre, tl),
        2 => draw_scene2(c, pre, tl),
        3 => draw_scene3(c, pre, tl),
        _ => draw_scene4(c, pre, tl),
    }
    draw_chrome(c, pre, t, accent);
}

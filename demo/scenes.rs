// REENTRY-REV demo renderer: four proof scenes.
use crate::gfx::*;

fn bar(
    c: &mut Canvas,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    frac: f32,
    accent: Col,
    tick: Option<f32>,
) {
    c.fill_rect(x - 1, y - 1, w + 2, h + 2, [0.30, 0.45, 0.55], 0.55);
    c.fill_rect(x, y, w, h, [0.06, 0.11, 0.15], 1.0);
    let fw = (w as f32 * frac.clamp(0.0, 1.0)) as i32;
    if fw > 0 {
        c.fill_rect(x, y, fw, h, accent, 0.62);
        c.fill_rect(x, y, fw, 2, accent, 0.45);
    }
    if let Some(t) = tick {
        let tx = x + (w as f32 * t) as i32;
        c.fill_rect(tx, y - 4, 2, h + 8, [1.0, 1.0, 1.0], 0.75);
    }
}

fn brackets(c: &mut Canvas, x: i32, y: i32, r: i32, col: Col, k: f32, l: i32) {
    for &(bx, by, sx, sy) in &[
        (x - r, y - r, 1, 1),
        (x + r, y - r, -1, 1),
        (x - r, y + r, 1, -1),
        (x + r, y + r, -1, -1),
    ] {
        let xs = if sx > 0 { bx } else { bx - l + 1 };
        let ys = if sy > 0 { by } else { by - l + 1 };
        c.fill_rect(xs, by, l, 1, col, k);
        c.fill_rect(bx, ys, 1, l, col, k);
    }
}

fn iso(x: f32, y: f32, z: f32, cx: f32, cy: f32, s: f32, rot: f32) -> (f32, f32) {
    let (sn, cs) = rot.sin_cos();
    let xr = x * cs - y * sn;
    let yr = x * sn + y * cs;
    let sx = cx + xr * s;
    let sy = cy + yr * s * 0.52 - z * s * 0.78;
    (sx, sy)
}

fn bez(t: f32, p0: (f32, f32), p1: (f32, f32), p2: (f32, f32)) -> (f32, f32) {
    let u = 1.0 - t;
    (
        u * u * p0.0 + 2.0 * u * t * p1.0 + t * t * p2.0,
        u * u * p0.1 + 2.0 * u * t * p1.1 + t * t * p2.1,
    )
}

fn receipt_rows(c: &mut Canvas, accent: Col, rows: &[(&str, &str)]) {
    c.panel(RX, PY, RW, PH, accent);
    let right = RX + RW - 35;
    for (i, (l, v)) in rows.iter().enumerate() {
        let col = if *l == "REVCHECK MAX DELTA" || *l == "MAX DELTA" || *l == "UNCALL REWIND" {
            A4
        } else {
            [0.78, 0.95, 1.0]
        };
        c.receipt(RX + 35, PY + 34 + i as i32 * 52, right, l, v, accent, col, 0.96);
    }
}

pub fn draw_scene1(c: &mut Canvas, _pre: &Pre, tl: f32) {
    c.panel(PX, PY, PW, PH, A1);
    c.set_clip(PX + 3, PY + 3, PW - 6, PH - 6);
    let cx_earth = (PX + 490) as f32;
    let cy_earth = (PY + 930) as f32;
    c.glow(cx_earth, cy_earth, 620.0, [0.12, 0.34, 0.72], 0.28);
    for (r, k) in [(560.0f32, 0.18f32), (510.0, 0.30), (460.0, 0.22), (410.0, 0.14)] {
        c.ring_aa(cx_earth, cy_earth, r, 2.0, 3.0, 4.0, tl * 0.2, A1, k);
    }
    // Dashed atmosphere band near the limb.
    for i in 0..34 {
        let th = 3.30 + i as f32 * 0.062;
        if th > 6.10 {
            break;
        }
        let r = 575.0f32;
        let x = cx_earth + r * th.cos();
        let y = cy_earth + r * th.sin();
        if y > (PY + 60) as f32 && y < (PY + PH - 40) as f32 {
            c.fill_rect(x as i32, y as i32, 7, 2, A1, 0.28);
        }
    }
    // Entry trajectory: guide path, traveled path, vehicle and target.
    let p0 = ((PX + 95) as f32, (PY + 125) as f32);
    let p1 = ((PX + 390) as f32, (PY + 135) as f32);
    let p2 = ((PX + 760) as f32, (PY + 575) as f32);
    for i in 0..80 {
        let t0 = i as f32 / 80.0;
        let t1 = (i + 1) as f32 / 80.0;
        let a = bez(t0, p0, p1, p2);
        let b = bez(t1, p0, p1, p2);
        c.line(a.0, a.1, b.0, b.1, [0.42, 0.66, 0.84], 0.36, 2.0);
    }
    let prog = smoothstep(0.25, 6.1, tl);
    let nseg = (prog * 90.0).max(1.0) as i32;
    let mut prev = bez(0.0, p0, p1, p2);
    for i in 1..=nseg {
        let t = prog * i as f32 / nseg as f32;
        let p = bez(t, p0, p1, p2);
        c.line(prev.0, prev.1, p.0, p.1, A1, 0.88, 3.0);
        prev = p;
    }
    let vp = bez(prog, p0, p1, p2);
    c.glow(vp.0, vp.1, 80.0, [1.0, 0.42, 0.16], 0.55);
    c.glow(vp.0, vp.1, 36.0, A4, 0.85);
    c.dot(vp.0, vp.1, 7.0, [1.0, 0.94, 0.78], 1.0);
    c.fill_rect((vp.0 - 16.0) as i32, (vp.1 - 2.0) as i32, 32, 4, A1, 0.70);
    // Target crosshair.
    brackets(c, p2.0 as i32, p2.1 as i32, 26, A3, 0.95, 12);
    c.text((p2.0 - 70.0) as i32, (p2.1 + 34.0) as i32, 2, "TARGET", A3, 0.95);
    // Right-side corridor gauges inside the viewport.
    let gx = PX + 805;
    let gy = PY + 118;
    c.tag(gx, gy, 2, "ENTRY CORRIDORS", [0.76, 0.92, 1.0], 0.9);
    c.text(gx, gy + 54, 2, "Q-BAR 64.5 / 90 KPA", [0.72, 0.88, 0.98], 0.9);
    bar(c, gx, gy + 76, 170, 10, 64.5 / 90.0, A1, Some(1.0));
    c.text(gx, gy + 118, 2, "HEATING 4.06 / 5.0", [0.72, 0.88, 0.98], 0.9);
    bar(c, gx, gy + 140, 170, 10, 4.06 / 5.0, A4, Some(1.0));
    c.text(gx, gy + 190, 2, "MISS 2.854 KM", [0.76, 0.96, 0.82], 0.92);
    c.text(gx, gy + 230, 2, "RANGE 2,200 KM", [0.72, 0.88, 0.98], 0.9);
    let bank = (tl * 1.7).sin() * 0.5 + 0.5;
    bar(c, gx, gy + 270, 170, 8, bank, A3, Some(0.5));
    c.text(gx, gy + 296, 2, "BANK REVERSALS 14", [0.72, 0.88, 0.98], 0.9);
    c.tag((PX + 24) as i32, (PY + 22) as i32, 2, "3D HYPERSONIC ENTRY / MACH 27.95 / 7.8 KM/S", [0.78, 0.92, 1.0], 0.9);
    c.tag((PX + 24) as i32, (PY + 606) as i32, 2, "PREDICTOR-CORRECTOR BANK / 524 UPDATES / ANE 43.0 US", [0.70, 0.88, 1.0], 0.92);
    c.reset_clip();
    c.frame(PX, PY, PW, PH, A1, 0.9);
    let rows = [
        ("MACH / VELOCITY", "27.95 / 7.8 KM/S"),
        ("PEAK Q-BAR", "64.5 KPA"),
        ("PEAK HEATING", "4.06 MW/M2"),
        ("IMPACT MISS", "2.854 KM / 2,200 KM"),
        ("ANE SINGLE TICK", "43.0 US"),
        ("PREDICTOR UPDATES", "524"),
        ("ENERGY DRIFT", "0"),
        ("REVCHECK MAX DELTA", "0"),
    ];
    receipt_rows(c, A1, &rows);
    c.text(RX + 35, PY + 610, 2, "EXTENDED PHASE SPACE / SUTTON-GRAVES + RADIATIVE", [0.62, 0.86, 0.98], 0.9);
}

pub fn draw_scene2(c: &mut Canvas, _pre: &Pre, tl: f32) {
    c.panel(PX, PY, PW, PH, A2);
    c.set_clip(PX + 3, PY + 3, PW - 6, PH - 6);
    let x0 = PX + 70;
    let y0 = PY + 110;
    let x1 = PX + 560;
    let y1 = PY + 565;
    // Corridor grid.
    for gx in (x0..=x1).step_by(49) {
        c.fill_rect(gx, y0, 1, y1 - y0, [0.20, 0.30, 0.44], 0.55);
    }
    for gy in (y0..=y1).step_by(45) {
        c.fill_rect(x0, gy, x1 - x0, 1, [0.20, 0.30, 0.44], 0.55);
    }
    // Cleared corridor boundary.
    c.frame(x0 + 34, y0 + 28, (x1 - x0) - 68, (y1 - y0) - 56, A3, 1.0);
    brackets(c, x0 + 34, y0 + 28, 0, A3, 0.0, 0);
    c.tag(x0 + 48, y0 + 42, 2, "CLEARED SAFETY CORRIDOR", [0.74, 1.0, 0.86], 0.92);
    // Moving encrypted impact footprint polygon.
    let cx = (x0 + x1) as f32 * 0.5 + (tl * 0.55).sin() * 72.0;
    let cy = (y0 + y1) as f32 * 0.53 + (tl * 0.73).cos() * 38.0;
    let mut pts: Vec<(f32, f32)> = Vec::new();
    for k in 0..7 {
        let a = k as f32 / 7.0 * std::f32::consts::TAU + tl * 0.14;
        let r = if k % 2 == 0 { 88.0 } else { 62.0 };
        pts.push((cx + r * a.cos() * 1.35, cy + r * a.sin() * 0.80));
    }
    for k in 0..pts.len() {
        let a = pts[k];
        let b = pts[(k + 1) % pts.len()];
        c.line(a.0, a.1, b.0, b.1, A2, 0.90, 3.0);
        c.dot(a.0, a.1, 4.0, A4, 0.9);
    }
    c.glow(cx, cy, 120.0, A2, 0.22);
    c.tag((cx - 76.0) as i32, (cy - 8.0) as i32, 2, "ENCRYPTED FOOTPRINT", [1.0, 0.84, 1.0], 0.95);
    c.text(x0 + 44, y1 - 42, 2, "FIELDS 40 / FOOTPRINT INSIDE = 1", [0.82, 0.96, 0.92], 0.9);
    // Garbled gate lattice.
    let gx0 = PX + 625;
    let gy0 = PY + 112;
    c.tag(gx0, gy0, 2, "YAO GARBLED CORRIDOR CIRCUIT", [0.94, 0.80, 1.0], 0.92);
    for row in 0..10 {
        for col in 0..8 {
            let xx = gx0 + col * 40;
            let yy = gy0 + 48 + row * 28;
            let f = ((tl * 2.2 + row as f32 * 0.37 + col as f32 * 0.61).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
            let colr = if (row + col) % 5 == 0 { A4 } else { A2 };
            c.fill_rect(xx, yy, 28, 16, [0.10, 0.14, 0.24], 1.0);
            c.fill_rect(xx, yy, 28, 2, colr, 0.35 + 0.5 * f);
            c.fill_rect(xx + 2, yy + 4, 3, 8, colr, 0.25 + 0.55 * f);
        }
    }
    c.text(gx0, gy0 + 356, 2, "53,308 GATES / 596,552 PROBES", [0.86, 0.78, 0.98], 0.9);
    c.text(gx0, gy0 + 398, 2, "WRONG-KEY COLLISIONS = 0", A3, 0.95);
    c.text(gx0, gy0 + 448, 2, "DP EPS 1.5 WITHIN BUDGET 2.0", [0.86, 0.78, 0.98], 0.9);
    bar(c, gx0, gy0 + 474, 220, 10, 0.75, A2, Some(1.0));
    c.text(gx0, gy0 + 503, 2, "OVER-BUDGET EPS 1: FAIL-CLOSED", A4, 0.9);
    c.tag((PX + 24) as i32, (PY + 22) as i32, 2, "PRIVACY-PRESERVING RANGE SAFETY / BLIND FOOTPRINT SCREENING", [0.94, 0.82, 1.0], 0.9);
    c.tag((PX + 24) as i32, (PY + 606) as i32, 2, "CLASSIFIED MASS / L-D / GUIDANCE NEVER RELEASED", [0.92, 0.80, 0.98], 0.92);
    c.reset_clip();
    c.frame(PX, PY, PW, PH, A2, 0.9);
    let rows = [
        ("ENC_REV FIELDS", "40"),
        ("GARBLED GATES", "53,308"),
        ("WRONG-KEY COLLISIONS", "0"),
        ("FOOTPRINT / CORRIDOR", "INSIDE = 1"),
        ("CLASSIFIED MASS + L/D", "HIDDEN"),
        ("DP COMPOSED", "EPS 1.5 WITHIN 2.0"),
        ("OVER-BUDGET EPS 1", "FAIL-CLOSED"),
        ("REWIND MAX DELTA", "0"),
    ];
    receipt_rows(c, A2, &rows);
    c.text(RX + 35, PY + 610, 2, "YAO GARBLED CIRCUIT / FAIL-CLOSED PRIVACY BUDGET", [0.92, 0.72, 0.98], 0.9);
}

pub fn draw_scene3(c: &mut Canvas, _pre: &Pre, tl: f32) {
    c.panel(PX, PY, PW, PH, A3);
    c.set_clip(PX + 3, PY + 3, PW - 6, PH - 6);
    let cx = (PX + 300) as f32;
    let cy = (PY + 390) as f32;
    let s = 86.0f32;
    let rot = 0.42 + tl * 0.06;
    // 8-cell plasma sheath lattice.
    let mut cells: Vec<(f32, f32, f32, f32)> = Vec::new();
    for ix in -1..=1 {
        if ix == 0 { continue; }
        for iy in -1..=1 {
            if iy == 0 { continue; }
            for iz in 0..=1 {
                let x = ix as f32 * 0.82;
                let y = iy as f32 * 0.82;
                let z = iz as f32 * 1.15 - 0.55;
                let (px, py) = iso(x, y, z, cx, cy, s, rot);
                cells.push((px, py, z, (ix + iy + iz * 2) as f32));
            }
        }
    }
    cells.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap());
    for (px, py, _z, id) in cells {
        let pulse = 0.42 + 0.35 * (tl * 3.4 + id * 0.9).sin().abs();
        c.glow(px, py, 46.0, A1, 0.30 + 0.30 * pulse);
        c.fill_rect((px - 19.0) as i32, (py - 19.0) as i32, 38, 38, [0.10, 0.20, 0.28], 0.88);
        c.frame((px - 19.0) as i32, (py - 19.0) as i32, 38, 38, A1, 0.55);
        for k in 0..3 {
            let w = 8 + ((pulse * 18.0) as i32 + k * 4) % 16;
            c.fill_rect((px - 10.0) as i32, (py - 10.0 + (k * 7) as f32) as i32, w, 3, A1, 0.30 + 0.40 * pulse);
        }
    }
    // Capsule / heat shield silhouette in the middle.
    c.glow(cx, cy, 115.0, [1.0, 0.42, 0.16], 0.32 + 0.16 * (tl * 4.0).sin().abs());
    c.fill_rect((cx - 52.0) as i32, (cy - 42.0) as i32, 104, 84, [0.13, 0.18, 0.24], 0.96);
    c.frame((cx - 52.0) as i32, (cy - 42.0) as i32, 104, 84, A4, 0.85);
    c.fill_rect((cx - 36.0) as i32, (cy + 28.0) as i32, 72, 10, A4, 0.65);
    c.text((cx - 48.0) as i32, (cy - 8.0) as i32, 2, "TPS", [1.0, 0.92, 0.78], 0.96);
    c.tag((PX + 24) as i32, (PY + 22) as i32, 2, "PLASMA SHEATH / 8 CELLS / BLACKOUT TICK 13", [0.78, 1.0, 0.88], 0.9);
    // RF waveform with blackout gap.
    let rx0 = PX + 610;
    let ry0 = PY + 190;
    let rw = 330.0f32;
    c.text(rx0, PY + 110, 2, "RF LINK / BLACKOUT WINDOW", [0.80, 1.0, 0.90], 0.92);
    let mut prev = (rx0 as f32, ry0 as f32);
    for k in 1..80 {
        let t = k as f32 / 79.0;
        let x = rx0 as f32 + t * rw;
        let in_gap = t > 0.34 && t < 0.62;
        let amp = if in_gap { 1.5 } else { 26.0 };
        let y = ry0 as f32 - amp * (t * 32.0 + tl * 3.0).sin();
        if k > 1 {
            c.line(prev.0, prev.1, x, y, if in_gap { A4 } else { A1 }, 0.82, 2.0);
        }
        prev = (x, y);
    }
    c.fill_rect((rx0 as f32 + rw * 0.34) as i32, ry0 - 34, (rw * 0.28) as i32, 68, [0.35, 0.10, 0.12], 0.30);
    c.text((rx0 as f32 + rw * 0.36) as i32, ry0 + 44, 2, "BLACKOUT", A4, 0.92);
    // TPS ablation bar and constant memory block.
    c.text(rx0, PY + 310, 2, "TPS RECESSION 35.798 MM", [0.82, 1.0, 0.90], 0.92);
    bar(c, rx0, PY + 334, 320, 12, 35.798 / 50.0, A3, Some(35.798 / 50.0));
    c.text(rx0, PY + 378, 2, "4 MIB CONSTANT STATE / 43,341 GATES", [0.76, 0.96, 0.86], 0.9);
    for row in 0..4 {
        for col in 0..10 {
            let on = ((row * 10 + col) as f32 * 0.37 + tl * 2.0).sin() * 0.5 + 0.5;
            c.fill_rect(rx0 + col * 31, PY + 408 + row * 24, 24, 16, [0.08, 0.16, 0.14], 1.0);
            c.fill_rect(rx0 + col * 31, PY + 408 + row * 24, 24, 2, A3, 0.25 + 0.55 * on);
        }
    }
    c.tag((PX + 24) as i32, (PY + 606) as i32, 2, "REVTRAIN TPS + DENSITY SHEAR / EXACT UNCALL", [0.74, 0.98, 0.84], 0.92);
    c.reset_clip();
    c.frame(PX, PY, PW, PH, A3, 0.9);
    let rows = [
        ("TPS RECESSION", "35.798 MM"),
        ("REVTRAIN GATES", "43,341"),
        ("CONSTANT STATE", "4 MIB"),
        ("PLASMA CELLS", "8 / 3D 2X2X2"),
        ("THERMOCOUPLE FIT", "1"),
        ("UNLEARN MAX DELTA", "0"),
        ("ANE PARITY", "VM == VERILOG == E5RT"),
        ("LANDAUER", "0.000E0 J"),
    ];
    receipt_rows(c, A3, &rows);
    c.text(RX + 35, PY + 610, 2, "4 MIB CONSTANT-MEMORY REVTRAIN / TPS ABLATION FIT", [0.62, 0.98, 0.78], 0.9);
}

pub fn draw_scene4(c: &mut Canvas, _pre: &Pre, tl: f32) {
    c.panel(PX, PY, PW, PH, A4);
    c.set_clip(PX + 3, PY + 3, PW - 6, PH - 6);
    let ax = (PX + 60) as f32;
    let ay = (PY + 500) as f32;
    let w = (PW - 120) as f32;
    let phase = tl / SCENE_LEN;
    let tick_pos = if phase < 0.48 {
        phase / 0.48 * 24.0
    } else if phase < 0.82 {
        24.0 - (phase - 0.48) / 0.34 * 11.0
    } else {
        13.0
    };
    let going_back = phase >= 0.48;
    let pos = ax + w * tick_pos / 24.0;
    c.fill_rect(ax as i32, (ay - 2.0) as i32, w as i32, 4, [0.18, 0.26, 0.34], 1.0);
    let trig_x = ax + w * 13.0 / 24.0;
    c.fill_rect(trig_x as i32, (ay - 34.0) as i32, 2, 68, [0.62, 0.72, 0.84], 0.45);
    let col = if going_back { A2 } else { A4 };
    c.fill_rect((pos - 2.0) as i32, (ay - 24.0) as i32, 4, 48, [1.0, 1.0, 1.0], 0.9);
    c.glow(pos, ay, 64.0, col, 0.55);
    c.tag((PX + 24) as i32, (PY + 22) as i32, 2, "REVERSIBLE TICK TIMELINE / FORWARD -> UNCALL REWIND", [0.96, 0.88, 0.68], 0.9);
    let state_label = if phase < 0.48 {
        "FORWARD STEP >>>"
    } else if phase < 0.82 {
        "<<< UNCALL REWIND"
    } else {
        "TRIGGER LOCATED / CELL (1, 0, 0)"
    };
    c.text((PX + 80) as i32, (PY + 120) as i32, 3, state_label, col, 0.96);
    for k in 0..=24 {
        let x = ax + w * (k as f32 / 24.0);
        let th = if k == 13 { 22 } else if k % 4 == 0 { 16 } else { 9 };
        let cc = if k == 13 { A2 } else { [0.40, 0.52, 0.64] };
        c.fill_rect(x as i32, (ay + 34.0) as i32, if k == 13 { 2 } else { 1 }, th, cc, if k == 13 { 0.95 } else { 0.7 });
    }
    brackets(c, trig_x as i32, ay as i32, 0, A2, 0.0, 0);
    c.text((trig_x - 72.0) as i32, (ay + 72.0) as i32, 2, "TRIGGER TICK 13", A2, 0.96);
    // Trigger cell badge, placed in the open area above the timeline.
    c.frame((trig_x - 70.0) as i32, PY + 196, 140, 54, A2, 0.85);
    c.text((trig_x - 50.0) as i32, PY + 216, 2, "CELL (1,0,0)", [1.0, 0.86, 1.0], 0.95);
    c.text((PX + 80) as i32, (PY + 316) as i32, 8, "MAX DELTA = 0.000000", A4, 0.98);
    c.text((PX + 80) as i32, (PY + 394) as i32, 2, "ZERO CHECKPOINT STORAGE / LIFO UNCALL / BIT-EXACT RECOVERY", [0.78, 0.90, 0.98], 0.9);
    c.text((PX + 80) as i32, (PY + 430) as i32, 2, &format!("REWIND TICK {:02} / 24", tick_pos as i32), [0.72, 0.84, 0.92], 0.9);
    c.tag((PX + 24) as i32, (PY + 606) as i32, 2, "STORED SNAPSHOTS 0 / TRIGGER CELL (1, 0, 0) / MAX DELTA = 0.000000", [0.98, 0.88, 0.64], 0.92);
    c.reset_clip();
    c.frame(PX, PY, PW, PH, A4, 0.9);
    let rows = [
        ("ZERO STORED SNAPSHOTS", "0"),
        ("TRIGGER CELL", "(1, 0, 0)"),
        ("TRIGGER TICK", "13"),
        ("REWIND TRIGGER MATCH", "1"),
        ("MAX DELTA", "0.000000"),
        ("UNCALL REVERSAL", "BIT-EXACT"),
        ("LANDAUER FLOOR", "0.000E0 J"),
        ("REVCHECK GATE", "MAX|DELTA| 0"),
    ];
    receipt_rows(c, A4, &rows);
    c.text(RX + 35, PY + 610, 3, "MAX DELTA = 0.000000", A4, 0.98);
}

pub fn draw_chrome(c: &mut Canvas, scene: usize, tl: f32, tg: f32, accent: Col) {
    c.text(80, 40, 2, "REENTRY-REV / EXACT-REVERSIBLE HYPERSONIC ENTRY + TPS + BLIND RANGE SAFETY", [0.58, 0.74, 0.86], 0.85);
    let right_top = "PROOF FILM 01 / 30 SEC";
    let wt = text_w(2, right_top);
    c.text(W as i32 - 80 - wt, 40, 2, right_top, [0.46, 0.60, 0.72], 0.8);
    c.fill_rect(80, 66, 1760, 1, [0.18, 0.34, 0.44], 0.8);

    let titles = [
        "01 / HYPERSONIC ENTRY GUIDANCE",
        "02 / ENCRYPTED RANGE + CORRIDOR SCREENING",
        "03 / PLASMA BLACKOUT + TPS ABLATION",
        "04 / ZERO-CHECKPOINT BLACKOUT REWIND",
    ];
    let subs = [
        "PREDICTOR-CORRECTOR BANK / EXTENDED PHASE SPACE / SUTTON-GRAVES HEATING / Q-BAR CORRIDOR",
        "40-FIELD YAO GARBLED CIRCUIT / BLIND FOOTPRINT CHECK / CLASSIFIED MASS AND L/D HIDDEN",
        "8-CELL PLASMA SHEATH / RF BLACKOUT / TPS RECESSION FIT / 4 MIB CONSTANT-MEMORY REVTRAIN",
        "LIFO UNCALL / ZERO STORED SNAPSHOTS / TRIGGER CELL (1, 0, 0) / BIT-EXACT THREE-PLANE PARITY",
    ];
    let stats = [
        "MACH 27.95 / 7.8 KM/S / PEAK Q-BAR 64.5 KPA / HEATING 4.06 MW/M2 / MISS 2.854 KM / ANE 43.0 US",
        "ENC_REV 0 WRONG-KEY COLLISIONS / FOOTPRINT INSIDE CORRIDOR / DP EPS 1.5 WITHIN 2.0 / FAIL-CLOSED",
        "TPS RECESSION 35.798 MM / REVTRAIN 43,341 GATES / 4 MIB CONSTANT STATE / UNLEARN MAX DELTA 0",
        "STORED SNAPSHOTS 0 / TRIGGER CELL (1,0,0) / MAX DELTA = 0.000000 / REVCHECK MAX DELTA 0",
    ];
    c.text(80, 84, 5, titles[scene], accent, 1.0);
    c.text(80, 140, 2, subs[scene], [0.62, 0.78, 0.90], 0.9);
    c.text(80, 872, 3, stats[scene], [0.58, 0.80, 0.92], 0.92);

    let seg = 430;
    let stride = 440;
    for i in 0..SCENES {
        let sx = 80 + i as i32 * stride;
        c.fill_rect(sx, 1002, seg, 4, [0.12, 0.21, 0.29], 1.0);
        if i < scene {
            c.fill_rect(sx, 1002, seg, 4, accent, 0.42);
        } else if i == scene {
            let frac = (tl / SCENE_LEN).clamp(0.0, 1.0);
            let wf = (seg as f32 * frac) as i32;
            if wf > 0 {
                c.fill_rect(sx, 1002, wf, 4, accent, 0.95);
            }
            c.fill_rect(sx + wf.min(seg - 4).max(0), 996, 4, 16, [1.0, 1.0, 1.0], 0.85);
        }
    }
    c.text(80, 1026, 2, &format!("00:{:02} / 00:30", tg as i32), [0.52, 0.68, 0.80], 0.85);
    let rs = format!("SCENE 0{} / 04", scene + 1);
    let wr = text_w(2, &rs);
    c.text(W as i32 - 80 - wr, 1026, 2, &rs, [0.52, 0.68, 0.80], 0.85);
}

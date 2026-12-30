//! Outlines the plugin works out by itself: a line of the horizon with what stands on it, as SVG path data. Each piece
//! comes down to its lower edge at both sides, so that several of them stand side by side in a chat of any width.

use mostik_plugin_api::scene::Outline;

/// Path data as it is written.
struct Pen(String);

impl Pen {
    fn at(x: f32, y: f32) -> Self {
        let mut pen = Self(String::new());
        pen.put('M', &[x, y]);
        pen
    }

    fn put(&mut self, command: char, numbers: &[f32]) {
        self.0.push(command);
        for (i, v) in numbers.iter().enumerate() {
            if i > 0 {
                self.0.push(' ');
            }
            // A tenth of a pixel is enough, and the path stays short.
            self.0.push_str(&((v * 10.0).round() / 10.0).to_string());
        }
    }

    fn line(&mut self, x: f32, y: f32) {
        self.put('L', &[x, y]);
    }

    fn done(mut self, id: &str, size: [u16; 2]) -> Outline {
        self.0.push('Z');
        Outline {
            id: id.into(),
            size,
            path: self.0,
        }
    }
}

/// Number `k` of a row that has no pattern, 0 to 1: the same each time.
pub fn any(k: usize, row: f64) -> f32 {
    (k as f64 * row).fract() as f32
}

/// Mountains: `peaks` are their tops and the valleys between them, across and up in parts of the piece.
pub fn mountains(id: &str, size: [u16; 2], peaks: &[[f32; 2]]) -> Outline {
    let [w, h] = size.map(f32::from);
    let mut pen = Pen::at(0.0, h);
    let mut from = [0.0, 0.0];
    for (i, &to) in peaks.iter().chain(&[[1.0, 0.0]]).enumerate() {
        // A slope is of four lines, each a little off the straight one.
        for part in 1..=4u8 {
            let t = f32::from(part) / 4.0;
            let k = 4 * i + usize::from(part);
            let off = if part == 4 {
                0.0
            } else {
                0.09 * (any(k, 0.618_034) - 0.5)
            };
            let up = from[1] + (to[1] - from[1]) * t + off;
            pen.line(w * (from[0] + (to[0] - from[0]) * t), h * (1.0 - up.clamp(0.0, 1.0)));
        }
        from = to;
    }
    pen.done(id, size)
}

/// Dunes: `crests` across and up in parts of the piece, long slopes against the wind and shorter ones behind it.
pub fn dunes(id: &str, size: [u16; 2], crests: &[[f32; 2]]) -> Outline {
    let [w, h] = size.map(f32::from);
    let mut pen = Pen::at(0.0, h);
    let mut from = [0.0f32, 0.0f32];
    for (i, &[x, up]) in crests.iter().enumerate() {
        // Up to the crest, which is sharp, and down behind it into the hollow the next one begins at.
        let last = i + 1 == crests.len();
        let hollow = if last { [1.0, 0.0] } else { [x + 0.16, up * 0.62] };
        let [a, b, c] = [from[0], x, hollow[0]].map(|x| w * x);
        let [low, top, foot] = [from[1], up, hollow[1]].map(|up| h * (1.0 - up));
        pen.put(
            'C',
            &[
                a + (b - a) * 0.4,
                low,
                a + (b - a) * 0.72,
                top + (low - top) * 0.1,
                b,
                top,
            ],
        );
        pen.put(
            'C',
            &[
                b + (c - b) * 0.28,
                top + (foot - top) * 0.5,
                b + (c - b) * 0.55,
                foot,
                c,
                foot,
            ],
        );
        from = hollow;
    }
    pen.done(id, size)
}

/// Firs on a low hill, `trees` of them, the tallest in the middle.
pub fn firs(id: &str, size: [u16; 2], trees: usize, tiers: usize) -> Outline {
    let [w, h] = size.map(f32::from);
    let step = w / trees as f32;
    let hill = |x: f32| h * (1.0 - 0.3 * (std::f32::consts::PI * x / w).sin());
    let mut pen = Pen::at(0.0, h);
    for k in 0..trees {
        let middle = step * (k as f32 + 0.5) + step * 0.25 * (any(k + 1, 0.754_878) - 0.5);
        let foot = hill(middle);
        let edge = (std::f32::consts::PI * middle / w).sin();
        let high = (foot - 2.0).min(h * (0.3 + 0.42 * edge * (0.45 + 0.55 * any(k + 2, 0.569_84))));
        let top = foot - high;
        let half = (step * 0.7).min(high * 0.32);
        // Its boughs: out and a little back in, tier by tier; down the right side as up the left one.
        let bough = |side: f32, tier: usize| {
            let y = top + high * (tier as f32 / tiers as f32);
            let out = half * (0.12 + 0.88 * tier as f32 / tiers as f32);
            [[middle + side * out, y], [middle + side * out * 0.36, y - high * 0.03]]
        };
        pen.line(middle - half * 0.3, hill(middle - half));
        for tier in (1..=tiers).rev() {
            let [out, back] = bough(-1.0, tier);
            pen.line(out[0], out[1]);
            pen.line(back[0], back[1]);
        }
        pen.line(middle, top);
        for tier in 1..=tiers {
            let [out, back] = bough(1.0, tier);
            pen.line(back[0], back[1]);
            pen.line(out[0], out[1]);
        }
        pen.line(middle + half * 0.3, hill(middle + half));
    }
    pen.line(w, h);
    pen.done(id, size)
}

/// Houses of a town, `houses` of them, with windows cut in every `lit`th one; none for 0. `row` makes them other ones.
pub fn town(id: &str, size: [u16; 2], houses: usize, lit: usize, row: f64) -> Outline {
    let [w, h] = size.map(f32::from);
    let step = w / houses as f32;
    let mut pen = Pen::at(0.0, h);
    let mut rows = Vec::new();
    for k in 0..houses {
        let edge = (std::f32::consts::PI * (k as f32 + 0.5) / houses as f32).sin();
        let high = h * (0.22 + 0.74 * edge * (0.35 + 0.65 * any(k + 1, row)));
        let (a, b, top) = (step * k as f32, step * (k + 1) as f32, h - high);
        pen.line(a, top);
        if k % 4 == 1 {
            // A mast on its roof.
            let middle = (a + b) / 2.0;
            for (x, y) in [
                (middle - 0.6, top),
                (middle - 0.6, top - 9.0),
                (middle + 0.6, top - 9.0),
                (middle + 0.6, top),
            ] {
                pen.line(x, y.max(0.0));
            }
        }
        pen.line(b, top);
        if lit > 0 && k % lit == 0 {
            rows.push((a, top));
        }
    }
    pen.line(w, h);
    pen.put('Z', &[]);
    // A row of windows is one part of the path: it goes along their upper edge and back, down and up around each one the
    // other way than the houses go, which cuts it out.
    for (k, (a, top)) in rows.into_iter().enumerate() {
        let y = top + 7.0 + 8.0 * any(k + 1, 0.618_034);
        let left = a + step * 0.22;
        pen.put('M', &[left, y]);
        for n in 0..2u8 {
            let x = left + step * 0.34 * f32::from(n);
            for (x, y) in [(x, y + 4.5), (x + step * 0.2, y + 4.5), (x + step * 0.2, y)] {
                pen.line(x, y);
            }
            pen.line(left, y);
            if n == 0 {
                pen.line(left + step * 0.34, y);
            }
        }
        pen.put('Z', &[]);
    }
    let mut town = pen.done(id, size);
    town.path.pop();
    town
}

/// A disc as wide as the piece: a sun, a moon or a planet.
pub fn disc(id: &str, wide: u16) -> Outline {
    let w = f32::from(wide);
    let r = w / 2.0;
    let mut pen = Pen::at(0.0, r);
    pen.put('A', &[r, r, 0.0, 0.0, 1.0, w, r]);
    pen.put('A', &[r, r, 0.0, 0.0, 1.0, 0.0, r]);
    pen.done(id, [wide, wide])
}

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
        // Its boughs do not reach those of the next one, and end over the hill on both its sides: the line never crosses
        // itself, which would leave a hole.
        let wide = step * 0.36;
        let foot = hill(middle - wide).min(hill(middle)).min(hill(middle + wide)) - 1.5;
        let edge = (std::f32::consts::PI * middle / w).sin();
        let high = (foot - 2.0).min(h * (0.3 + 0.42 * edge * (0.45 + 0.55 * any(k + 2, 0.569_84))));
        let top = foot - high;
        let half = wide.min(high * 0.32);
        let trunk = half * 0.3;
        // Its boughs: out and a little back in, tier by tier; down the right side as up the left one.
        let bough = |side: f32, tier: usize| {
            let y = top + high * (tier as f32 / tiers as f32);
            let out = half * (0.12 + 0.88 * tier as f32 / tiers as f32);
            [[middle + side * out, y], [middle + side * out * 0.62, y - high * 0.03]]
        };
        pen.line(middle - trunk, hill(middle - trunk));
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
        pen.line(middle + trunk, hill(middle + trunk));
    }
    pen.line(w, h);
    pen.done(id, size)
}

/// Houses of a town, `houses` of them; `row` makes them other ones. And where the middle of the roof of each is.
pub fn town(id: &str, size: [u16; 2], houses: usize, row: f64) -> (Outline, Vec<[f32; 2]>) {
    let [w, h] = size.map(f32::from);
    let step = w / houses as f32;
    let mut pen = Pen::at(0.0, h);
    let mut roofs = Vec::new();
    for k in 0..houses {
        let edge = (std::f32::consts::PI * (k as f32 + 0.5) / houses as f32).sin();
        let high = h * (0.22 + 0.74 * edge * (0.35 + 0.65 * any(k + 1, row)));
        let (a, b, top) = (step * k as f32, step * (k + 1) as f32, h - high);
        let middle = (a + b) / 2.0;
        pen.line(a, top);
        if k % 4 == 1 {
            // A mast on its roof.
            for (x, y) in [(-0.6, top), (-0.6, top - 9.0), (0.6, top - 9.0), (0.6, top)] {
                pen.line(middle + x, y.max(0.0));
            }
        }
        pen.line(b, top);
        roofs.push([middle, top]);
    }
    pen.line(w, h);
    (pen.done(id, size), roofs)
}

/// Windows of a house with light in them: two in a row, but for one that is dark.
pub fn windows(id: &str) -> Outline {
    let mut path = String::new();
    for (x, y) in [(1, 1), (10, 1), (1, 12), (10, 23), (1, 34), (10, 34)] {
        path.push_str(&format!("M{x} {y}h5v6h-5Z"));
    }
    Outline {
        id: id.into(),
        size: [16, 42],
        path,
    }
}

/// The ring of a planet, seen a little from above and aslant: all of it, to go behind the planet, or the part `before` it.
pub fn ring(id: &str, before: bool) -> Outline {
    const TILT: f32 = -16.0;
    let size = [170, 64];
    let (sin, cos) = TILT.to_radians().sin_cos();
    let end = |far: f32| [85.0 + far * cos, 32.0 + far * sin];
    let ([outer, high], [inner, low]) = ([84.0, 20.0], [70.0, 13.0]);
    let arc = |pen: &mut Pen, [a, b]: [f32; 2], clockwise: f32, [x, y]: [f32; 2]| {
        pen.put('A', &[a, b, TILT, 0.0, clockwise, x, y]);
    };
    let [x, y] = end(-outer);
    let mut pen = Pen::at(x, y);
    if before {
        arc(&mut pen, [outer, high], 0.0, end(outer));
        let [x, y] = end(inner);
        pen.line(x, y);
        arc(&mut pen, [inner, low], 1.0, end(-inner));
    } else {
        arc(&mut pen, [outer, high], 1.0, end(outer));
        arc(&mut pen, [outer, high], 1.0, end(-outer));
        // Its hole goes the other way round.
        let [x, y] = end(-inner);
        pen.line(x, y);
        arc(&mut pen, [inner, low], 0.0, end(inner));
        arc(&mut pen, [inner, low], 0.0, end(-inner));
    }
    pen.done(id, size)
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

#[cfg(test)]
mod tests {
    use super::*;

    /// The points of a path of straight lines.
    fn points(o: &Outline) -> Vec<[f32; 2]> {
        let lines = o.path.trim_end_matches('Z').split(['M', 'L']).filter(|p| !p.is_empty());
        let number = |v: &str| v.parse().unwrap();
        lines
            .map(|p| p.split_once(' ').map(|(x, y)| [number(x), number(y)]).unwrap())
            .collect()
    }

    /// A line that crossed itself would leave holes in the firs.
    #[test]
    fn an_outline_does_not_cross_itself() {
        let side =
            |a: [f32; 2], b: [f32; 2], c: [f32; 2]| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        let slopes = [[0.2, 0.5], [0.4, 0.9], [0.5, 0.6], [0.7, 0.8]];
        for o in [
            firs("far", [256, 140], 5, 5),
            firs("near", [256, 116], 4, 6),
            mountains("range", [256, 128], &slopes),
            town("town", [256, 120], 9, 0.618_034).0,
        ] {
            let p = points(&o);
            let lines: Vec<_> = p.windows(2).map(|w| (w[0], w[1])).collect();
            for (i, (a, b)) in lines.iter().enumerate() {
                for (c, d) in &lines[i + 1..] {
                    let crosses =
                        side(*a, *b, *c) * side(*a, *b, *d) < 0.0 && side(*c, *d, *a) * side(*c, *d, *b) < 0.0;
                    assert!(!crosses, "{}: {a:?} {b:?} over {c:?} {d:?}", o.id);
                }
            }
        }
    }
}

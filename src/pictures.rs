//! What stands behind the messages: a ground in the colours of the theme and the figures of a picture over it.

use mostik_plugin_api::look::paint::Color;
use mostik_plugin_api::scene::{Figure, Frame, Motion, Move, Outline, Picture, Scene};

use crate::colours::Colours;
use crate::outline;
use crate::shapes;

/// Picture `id`, none for a value without one.
pub fn picture(id: &str, c: &Colours) -> Option<Scene> {
    Some(match id {
        "doodles" => doodles(c),
        "mountains" => mountains(c),
        "forest" => forest(c),
        "dunes" => dunes(c),
        "waves" => waves(c),
        "space" => space(c),
        "city" => city(c),
        _ => return None,
    })
}

/// Outline `of` all over the chat.
pub fn tile(s: &mut Scene, id: &str, of: shapes::Outline, color: Color) {
    s.shapes.push(drawn(id, of));
    s.figures.push(Figure::new(Picture::Tile(id.into()), color, [0.0, 0.0]));
}

pub fn drawn(id: &str, (size, path): shapes::Outline) -> Outline {
    Outline {
        id: id.into(),
        size,
        path: path.into(),
    }
}

/// A shape of the scene at `at`, so many times its size and turned over for one below 0, moved `by` so many pixels to the
/// right and up. It is by a way to move that goes nowhere: a figure has no size of its own.
fn put(s: &mut Scene, shape: &str, color: Color, at: [f32; 2], scale: [f32; 2], by: [f32; 2]) {
    let mut figure = Figure::new(Picture::Shape(shape.into()), color, at);
    if (scale, by) == ([1.0, 1.0], [0.0, 0.0]) {
        s.figures.push(figure);
        return;
    }
    let id = format!("at-{}", s.motions.len());
    let frame = Frame {
        x: by[0],
        y: -by[1],
        scale,
        ..Frame::default()
    };
    let same = |m: &&Motion| m.frames[0] == frame;
    let id = s.motions.iter().find(same).map(|m| m.id.clone()).unwrap_or_else(|| {
        s.motions.push(Motion {
            id: id.clone(),
            frames: vec![frame, Frame { at: 100.0, ..frame }],
        });
        id
    });
    figure.moves.push(Move::new(&id, 3600.0, 0.0));
    s.figures.push(figure);
}

/// Where the pieces of a horizon stand, in percent of the width: the near ones before the gaps there are between the far
/// ones in a wide chat, and the far ones behind the gaps between the near.
const FAR: [f32; 4] = [5.0, 35.0, 65.0, 95.0];
const NEAR: [f32; 3] = [20.0, 50.0, 80.0];

/// Pieces of a horizon along the lower edge of the chat, twice their size; every other one is turned over if they may be.
fn horizon(s: &mut Scene, piece: Outline, color: Color, across: &[f32], turned: bool) {
    let up = f32::from(piece.size[1]);
    for (i, x) in across.iter().enumerate() {
        let side = if turned && i % 2 == 1 { -2.0 } else { 2.0 };
        put(s, &piece.id, color, [*x, 100.0], [side, 2.0], [0.0, up]);
    }
    s.shapes.push(piece);
}

/// A sun or a moon with its light around it.
fn shine(s: &mut Scene, c: &Colours, at: [f32; 2], wide: u16, light_size: [f32; 2], turned: f64) {
    light(s, c, light_size, at, c.of_mode(0.40, 1.00, turned));
    s.shapes.push(outline::disc("disc", wide));
    let disc = Figure::new(
        Picture::Shape("disc".into()),
        c.bright(&s.ground, 1.30, 1.09, turned),
        at,
    );
    s.figures.push(disc);
}

fn light(s: &mut Scene, c: &Colours, size: [f32; 2], at: [f32; 2], color: Color) {
    let color = c.light(color, &s.ground);
    s.figures.push(Figure::new(Picture::Glow(size), color, at));
}

/// Doodles over colours that go one into another.
fn doodles(c: &Colours) -> Scene {
    let mut s = c.sky(
        &[
            c.of_mode(0.16, 1.05, 25.0),
            c.of_mode(0.24, 1.02, 0.0),
            c.of_mode(0.18, 1.05, -30.0),
            c.of_mode(0.10, 1.03, 0.0),
        ],
        160,
    );
    let ink = c.of_mode(0.62, 1.225, 0.0);
    tile(&mut s, "doodles", shapes::DOODLES, ink);
    tile(&mut s, "more-doodles", shapes::MORE_DOODLES, ink);
    s
}

/// Two ranges under a pale sun.
fn mountains(c: &Colours) -> Scene {
    let mut s = c.over(c.top(1.012, 0.0), c.of_mode(0.36, 1.045, 0.0));
    shine(&mut s, c, [72.0, 40.0], 72, [40.0, 180.0], 12.0);
    let far = [
        [0.16, 0.42],
        [0.22, 0.36],
        [0.38, 0.96],
        [0.50, 0.58],
        [0.62, 0.80],
        [0.74, 0.40],
        [0.82, 0.48],
    ];
    let far = outline::mountains("far", [256, 150], &far);
    let close = c.close(&s, 1.225, 0.0);
    let distant = c.far(&s, close, 1.145, 0.0);
    horizon(&mut s, far, distant, &FAR, true);
    let near = [
        [0.12, 0.40],
        [0.26, 0.86],
        [0.40, 0.55],
        [0.52, 0.72],
        [0.66, 0.95],
        [0.84, 0.36],
    ];
    let near = outline::mountains("near", [256, 112], &near);
    horizon(&mut s, near, close, &NEAR, true);
    s
}

/// Firs in a mist, the nearer the darker.
fn forest(c: &Colours) -> Scene {
    let mut s = c.over(c.top(1.012, 0.0), c.of_mode(0.42, 1.045, 0.0));
    light(&mut s, c, [50.0, 150.0], [34.0, 62.0], c.of_mode(0.44, 1.00, 0.0));
    let far = outline::firs("far", [256, 140], 5, 5);
    let close = c.close(&s, 1.225, 0.0);
    let distant = c.far(&s, close, 1.145, 0.0);
    horizon(&mut s, far, distant, &FAR, true);
    let near = outline::firs("near", [256, 116], 4, 6);
    horizon(&mut s, near, close, &NEAR, true);
    s
}

/// Dunes under a low sun, all as the wind has made them.
fn dunes(c: &Colours) -> Scene {
    let mut s = c.over(c.top(1.012, 0.0), c.of_mode(0.42, 1.045, -20.0));
    shine(&mut s, c, [30.0, 52.0], 88, [45.0, 220.0], -20.0);
    let far = outline::dunes("far", [256, 128], &[[0.42, 0.95], [0.76, 0.60]]);
    let close = c.close(&s, 1.225, -20.0);
    let distant = c.far(&s, close, 1.145, -20.0);
    horizon(&mut s, far, distant, &FAR, false);
    let near = outline::dunes("near", [256, 92], &[[0.58, 0.95]]);
    horizon(&mut s, near, close, &NEAR, false);
    s
}

/// Waves all over, thick lines and thin ones.
fn waves(c: &Colours) -> Scene {
    let mut s = c.over(c.top(1.012, 15.0), c.of_mode(0.26, 1.05, -10.0));
    tile(&mut s, "waves", shapes::WAVES, c.of_mode(0.46, 1.20, 0.0));
    tile(&mut s, "ripples", shapes::RIPPLES, c.of_mode(0.40, 1.16, 15.0));
    s
}

/// A planet with a ring and a small one, among stars.
fn space(c: &Colours) -> Scene {
    let mut s = c.sky(&[c.of_mode(0.06, 1.055, 0.0), c.of_mode(0.20, 1.03, 30.0)], 150);
    light(&mut s, c, [60.0, 230.0], [22.0, 30.0], c.of_mode(0.34, 1.012, 25.0));
    light(&mut s, c, [60.0, 250.0], [80.0, 84.0], c.of_mode(0.34, 1.012, 25.0));
    tile(&mut s, "stars", shapes::STARS, c.white);
    s.shapes.push(drawn("sparkle", shapes::SPARKLE));
    for (at, size) in [
        ([12.0, 58.0], 0.6),
        ([31.0, 14.0], 0.9),
        ([47.0, 40.0], 0.6),
        ([88.0, 30.0], 0.9),
        ([24.0, 82.0], 0.75),
    ] {
        put(&mut s, "sparkle", c.white, at, [size, size], [0.0, 0.0]);
    }
    s.shapes.push(outline::disc("planet", 210));
    let far = c.of_mode(0.62, 1.15, -25.0);
    put(&mut s, "planet", far, [14.0, 20.0], [0.24, 0.24], [0.0, 0.0]);
    // Its ring goes behind it and before it.
    let at = [55.0, 62.0];
    let big = c.bright(&s.ground, 1.24, 1.12, 10.0);
    let ring = c.bright(&s.ground, 1.40, 1.22, 25.0);
    for (id, before) in [("ring", false), ("ring-before", true)] {
        put(&mut s, id, ring, at, [1.75, 1.75], [0.0, 0.0]);
        s.shapes.push(outline::ring(id, before));
        if !before {
            put(&mut s, "planet", big, at, [1.0, 1.0], [0.0, 0.0]);
        }
    }
    s
}

/// A town in the evening, its near houses with light in the windows.
fn city(c: &Colours) -> Scene {
    let mut s = c.over(c.top(1.012, 0.0), c.of_mode(0.36, 1.05, 20.0));
    shine(&mut s, c, [24.0, 36.0], 54, [36.0, 200.0], 20.0);
    let (far, _) = outline::town("far", [256, 146], 13, 0.754_878);
    let close = c.close(&s, 1.225, 0.0);
    let distant = c.far(&s, close, 1.145, 10.0);
    horizon(&mut s, far, distant, &FAR, true);
    let (near, roofs) = outline::town("near", [256, 116], 9, 0.618_034);
    let [w, h] = near.size.map(f32::from);
    horizon(&mut s, near, close, &NEAR, false);
    // The windows are over all the houses: cut in one they would be lost where another stands behind it. They are in the
    // two tallest that are side by side, and none of the pieces is turned over: so in no chat do they meet.
    let windows = outline::windows("windows");
    let under = f32::from(windows.size[1]) + 14.0;
    let lower = |pair: &[[f32; 2]]| pair[0][1].max(pair[1][1]);
    let tall = roofs
        .windows(2)
        .min_by(|a, b| lower(a).total_cmp(&lower(b)))
        .unwrap_or(&[]);
    for [middle, top] in tall {
        let by = [2.0 * (middle - w / 2.0), 2.0 * (h - top) - under];
        for x in NEAR {
            put(&mut s, "windows", c.window(), [x, 100.0], [2.0, 2.0], by);
        }
    }
    s.shapes.push(windows);
    s
}

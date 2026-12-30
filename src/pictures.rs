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

/// Which way piece `i` of a horizon looks: every other one is turned over, but for what the wind has made.
fn side(piece: &str, i: usize) -> f32 {
    if i.is_multiple_of(2) || piece.ends_with("-dunes") {
        2.0
    } else {
        -2.0
    }
}

/// Pieces of a horizon along the lower edge of the chat, twice their size.
fn horizon(s: &mut Scene, piece: Outline, color: Color, across: &[f32]) {
    let up = f32::from(piece.size[1]);
    for (i, x) in across.iter().enumerate() {
        put(s, &piece.id, color, [*x, 100.0], [side(&piece.id, i), 2.0], [0.0, up]);
    }
    s.shapes.push(piece);
}

/// A sun or a moon with its light around it.
fn shine(s: &mut Scene, c: &Colours, at: [f32; 2], wide: u16, light_size: [f32; 2], turned: f64) {
    light(s, c, light_size, at, c.of_mode(0.40, 1.00, turned));
    s.shapes.push(outline::disc("disc", wide));
    let disc = Figure::new(Picture::Shape("disc".into()), c.of_mode(0.90, 1.17, turned), at);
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
            c.of_mode(0.16, 1.12, 25.0),
            c.of_mode(0.24, 1.05, 0.0),
            c.of_mode(0.18, 1.11, -30.0),
            c.of_mode(0.10, 1.07, 0.0),
        ],
        160,
    );
    let ink = c.of_mode(0.62, 1.34, 0.0);
    tile(&mut s, "doodles", shapes::DOODLES, ink);
    tile(&mut s, "more-doodles", shapes::MORE_DOODLES, ink);
    s
}

/// Two ranges under a pale sun.
fn mountains(c: &Colours) -> Scene {
    let close = c.of_mode(0.02, 1.33, 0.0);
    let mut s = c.over(c.of_mode(0.12, 1.03, 0.0), c.of_mode(0.36, 1.10, 0.0));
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
    let distant = c.far(&s, close, 1.18, 0.0);
    horizon(&mut s, far, distant, &FAR);
    let near = [
        [0.12, 0.40],
        [0.26, 0.86],
        [0.40, 0.55],
        [0.52, 0.72],
        [0.66, 0.95],
        [0.84, 0.36],
    ];
    let near = outline::mountains("near", [256, 112], &near);
    horizon(&mut s, near, close, &NEAR);
    s
}

/// Firs in a mist, the nearer the darker.
fn forest(c: &Colours) -> Scene {
    let close = c.of_mode(0.05, 1.33, 0.0);
    let mut s = c.over(c.of_mode(0.12, 1.03, 0.0), c.of_mode(0.32, 1.10, 0.0));
    light(&mut s, c, [50.0, 150.0], [34.0, 62.0], c.of_mode(0.44, 1.00, 0.0));
    let far = outline::firs("far", [256, 140], 5, 5);
    let distant = c.far(&s, close, 1.18, 0.0);
    horizon(&mut s, far, distant, &FAR);
    let near = outline::firs("near", [256, 116], 4, 6);
    horizon(&mut s, near, close, &NEAR);
    s
}

/// Dunes under a low sun.
fn dunes(c: &Colours) -> Scene {
    let close = c.of_mode(0.06, 1.33, -20.0);
    let mut s = c.over(c.of_mode(0.10, 1.03, 0.0), c.of_mode(0.32, 1.10, -20.0));
    shine(&mut s, c, [30.0, 52.0], 88, [45.0, 220.0], -20.0);
    let far = outline::dunes("far-dunes", [256, 128], &[[0.42, 0.95], [0.76, 0.60]]);
    let distant = c.far(&s, close, 1.18, -20.0);
    horizon(&mut s, far, distant, &FAR);
    let near = outline::dunes("near-dunes", [256, 92], &[[0.58, 0.95]]);
    horizon(&mut s, near, close, &NEAR);
    s
}

/// Waves all over, thick lines and thin ones.
fn waves(c: &Colours) -> Scene {
    let mut s = c.over(c.of_mode(0.12, 1.03, 15.0), c.of_mode(0.26, 1.12, -10.0));
    tile(&mut s, "waves", shapes::WAVES, c.of_mode(0.46, 1.24, 0.0));
    tile(&mut s, "ripples", shapes::RIPPLES, c.of_mode(0.40, 1.20, 15.0));
    s
}

/// A planet with a ring and a small one, among stars.
fn space(c: &Colours) -> Scene {
    let mut s = c.sky(&[c.of_mode(0.06, 1.13, 0.0), c.of_mode(0.20, 1.06, 30.0)], 150);
    light(&mut s, c, [60.0, 230.0], [22.0, 30.0], c.of_mode(0.34, 1.03, 25.0));
    light(&mut s, c, [60.0, 250.0], [80.0, 84.0], c.of_mode(0.34, 1.03, 25.0));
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
    let far = c.of_mode(0.62, 1.26, -25.0);
    put(&mut s, "planet", far, [14.0, 20.0], [0.24, 0.24], [0.0, 0.0]);
    // Its ring goes behind it and before it.
    let at = [55.0, 62.0];
    let (big, ring) = (c.of_mode(0.46, 1.20, 10.0), c.of_mode(0.80, 1.36, 25.0));
    for (id, before) in [("ring", false), ("ring-before", true)] {
        put(&mut s, id, ring, at, [1.8, 1.8], [0.0, 0.0]);
        s.shapes.push(outline::ring(id, before));
        if !before {
            put(&mut s, "planet", big, at, [1.0, 1.0], [0.0, 0.0]);
        }
    }
    s
}

/// A town in the evening, its near houses with light in the windows.
fn city(c: &Colours) -> Scene {
    let close = c.of_mode(0.04, 1.34, 0.0);
    let mut s = c.over(c.of_mode(0.10, 1.03, 0.0), c.of_mode(0.36, 1.12, 20.0));
    shine(&mut s, c, [24.0, 36.0], 54, [36.0, 200.0], 20.0);
    let (far, _) = outline::town("far", [256, 146], 13, 0.754_878);
    let distant = c.far(&s, close, 1.20, 10.0);
    horizon(&mut s, far, distant, &FAR);
    let (near, roofs) = outline::town("near", [256, 116], 9, 0.618_034);
    let [w, h] = near.size.map(f32::from);
    horizon(&mut s, near, close, &NEAR);
    // The windows are over all the houses: cut in one they would be lost where another stands behind it.
    let windows = outline::windows("windows");
    let under = f32::from(windows.size[1]) + 14.0;
    let mut tall = roofs;
    tall.sort_by(|a, b| a[1].total_cmp(&b[1]));
    for [middle, top] in &tall[..2] {
        for (i, x) in NEAR.iter().enumerate() {
            let aside = side("near", i) * (middle - w / 2.0);
            let up = 2.0 * (h - top) - under;
            put(&mut s, "windows", c.window(), [*x, 100.0], [2.0, 2.0], [aside, up]);
        }
    }
    s.shapes.push(windows);
    s
}

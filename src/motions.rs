//! What moves over a picture: snow, rain, sparks of a campfire, fireflies, fluff and bubbles.

use mostik_plugin_api::Local;
use mostik_plugin_api::look::paint::Color;
use mostik_plugin_api::scene::{Figure, Frame, Motion, Move, Outline, Picture, Scene};

use crate::colours::Colours;
use crate::pictures::drawn;
use crate::shapes;

/// Values of the plugin's choice that move.
pub const ALL: [&str; 6] = ["snow", "rain", "campfire", "fireflies", "fluff", "bubbles"];

/// What the time of the year has.
pub fn of_season(now: Local) -> &'static str {
    match (now.month, now.hour) {
        (12 | 1 | 2, _) => "snow",
        (6..=8, 5..=18) => "fluff",
        (6..=8, 19..=22) => "campfire",
        (6..=8, _) => "fireflies",
        _ => "rain",
    }
}

/// The ground of motion `id` where no picture is.
pub fn plain(id: &str, c: &Colours) -> Scene {
    let colors = match id {
        "campfire" | "fireflies" => [c.night, c.dusk],
        "rain" | "bubbles" => [c.dusk, c.day],
        _ => [c.day, c.dusk],
    };
    c.sky(&colors, 180)
}

/// Puts motion `id` over `s`. In a `calm` scene all stands still, so what would hang in the air is left out: the light of
/// the fire and the stars stay.
pub fn over(s: &mut Scene, id: &str, c: &Colours, calm: bool) {
    match id {
        "campfire" => campfire(s, c, !calm),
        "fireflies" => fireflies(s, c, !calm),
        _ if calm => {}
        "snow" => snow(s, c),
        "rain" => rain(s, c),
        "fluff" => fluff(s, c),
        "bubbles" => bubbles(s, c),
        _ => {}
    }
}

fn motion(s: &mut Scene, id: &str, frames: Vec<Frame>) {
    s.motions.push(Motion { id: id.into(), frames });
}

/// From one frame to another.
fn way(s: &mut Scene, id: &str, from: Frame, to: Frame) {
    motion(s, id, vec![from, Frame { at: 100.0, ..to }]);
}

fn aside(x: f32) -> Frame {
    Frame { x, ..Frame::default() }
}

fn below(y: f32) -> Frame {
    Frame { y, ..Frame::default() }
}

fn shown(at: f32, opacity: f32) -> Frame {
    Frame {
        at,
        opacity,
        ..Frame::default()
    }
}

/// How a layer goes: where, in degrees (180 is down), how many pixels a second, and how far to either side it sways.
struct Drift {
    angle: f32,
    speed: f32,
    sway: f32,
}

/// Puts outline `of` all over scene `s` in `color`, going as `drift` says. Along each side it goes by one piece and
/// begins again, where it was the same: the seam is not seen.
fn layer(s: &mut Scene, id: &str, of: shapes::Outline, color: Color, d: Drift) {
    let of: Outline = drawn(id, of);
    let [w, h] = of.size.map(f32::from);
    s.shapes.push(of);
    let mut f = Figure::new(Picture::Tile(id.into()), color, [0.0, 0.0]);
    let (sin, cos) = d.angle.to_radians().sin_cos();
    let mut go = |side: &str, v: f32, piece: f32, to: fn(f32) -> Frame| {
        if v.abs() > 0.1 {
            let id = format!("{id}-{side}");
            way(s, &id, Frame::default(), to(piece.copysign(v)));
            f.moves.push(Move::new(&id, piece / v.abs(), 0.0));
        }
    };
    go("across", sin * d.speed, w, aside);
    go("down", -cos * d.speed, h, below);
    if d.sway > 0.0 {
        let id = format!("{id}-sway");
        way(s, &id, aside(-d.sway), aside(d.sway));
        f.moves.push(Move::new(&id, 2.0, 0.0).swings());
    }
    s.figures.push(f);
}

/// Speck `k` of many: numbers of 0 to 1 that are its own, the same each time. Steps of irrational parts: they are spread
/// evenly and make no pattern.
struct Speck {
    across: f32,
    down: f32,
    gone: f32,
    /// How slow it is, and so how far and small.
    slow: f32,
    high: f32,
}

fn speck(k: u8) -> Speck {
    let part = |step: f64| (f64::from(k) * step).fract() as f32;
    Speck {
        across: part(0.618_033_988_7),
        down: part(0.754_877_666_2),
        gone: part(0.569_840_291),
        slow: part(0.819_172_513_4),
        high: part(0.414_213_562_4),
    }
}

const FLAKES: u8 = 40;

/// Small flakes far away all over, and nearer ones that fall each by itself.
fn snow(s: &mut Scene, c: &Colours) {
    let far = Drift {
        angle: 184.0,
        speed: 15.0,
        sway: 6.0,
    };
    layer(s, "snow", shapes::SNOW_MID, c.white, far);
    let from = Frame {
        down: -4.0,
        ..Frame::default()
    };
    let to = Frame {
        down: 104.0,
        ..Frame::default()
    };
    way(s, "fall", from, to);
    way(s, "waft", aside(-16.0), aside(16.0));
    for k in 1..=FLAKES {
        let p = speck(k);
        let near = k > 28;
        let size = (if near { 5.6 } else { 4.2 }) * (1.0 - 0.4 * p.slow);
        let secs = (if near { 15.0 } else { 24.0 }) * (0.8 + 0.5 * p.slow);
        let flake = Figure::new(Picture::Dot([size, size]), c.flake, [100.0 * p.across, 0.0])
            .goes(Move::new("fall", secs, p.slow))
            .goes(Move::new("waft", 2.4 + 2.0 * p.high, p.down).swings());
        s.figures.push(flake);
    }
}

fn rain(s: &mut Scene, c: &Colours) {
    let drift = Drift {
        angle: 200.0,
        speed: 100.0,
        sway: 0.0,
    };
    layer(s, "rain", shapes::RAIN, c.drop, drift);
}

const TUFTS: u8 = 18;

/// Fluff all over that a light wind takes to the right, and nearer tufts, each in a way of its own.
fn fluff(s: &mut Scene, c: &Colours) {
    let drift = Drift {
        angle: 80.0,
        speed: 15.0,
        sway: 12.0,
    };
    layer(s, "fluff", shapes::FLUFF, c.white, drift);
    let from = Frame {
        right: -4.0,
        ..Frame::default()
    };
    let to = Frame {
        right: 104.0,
        ..Frame::default()
    };
    way(s, "blow", from, to);
    way(s, "bob", below(-22.0), below(22.0));
    for k in 1..=TUFTS {
        let p = speck(k);
        let size = 5.0 * (1.0 - 0.4 * p.slow);
        let tuft = Figure::new(Picture::Dot([size, size]), c.flake, [0.0, 100.0 * p.across])
            // The slowest still goes 6 pixels a second in the narrowest chat: a slower one would be drawn faint.
            .goes(Move::new("blow", 38.0 * (0.75 + 0.35 * p.slow), p.gone))
            .goes(Move::new("bob", 4.0 + 3.0 * p.high, p.down).swings());
        s.figures.push(tuft);
    }
}

/// How high sparks rise, in percent of the chat: each goes out at one of these.
const HEIGHTS: [u8; 5] = [45, 60, 75, 90, 105];
const SPARKS: u8 = 44;

/// The light of a fire at the lower edge, and sparks that rise from it, sway and go out.
fn campfire(s: &mut Scene, c: &Colours, sparks: bool) {
    let lit = |at: f32, wide: f32, high: f32, opacity: f32| Frame {
        at,
        scale: [wide, high],
        opacity,
        ..Frame::default()
    };
    motion(
        s,
        "flicker",
        vec![
            lit(0.0, 1.0, 0.85, 0.55),
            lit(17.0, 1.04, 1.02, 1.0),
            lit(31.0, 1.0, 0.88, 0.65),
            lit(48.0, 1.03, 1.0, 0.95),
            lit(63.0, 0.97, 0.8, 0.45),
            lit(80.0, 1.02, 0.94, 0.85),
            lit(100.0, 1.0, 0.85, 0.55),
        ],
    );
    // Over a picture it leaves room for what stands before it.
    let glow = |want: Color| {
        if s.figures.is_empty() {
            want
        } else {
            c.light(want, &s.ground)
        }
    };
    let (far, near) = (glow(c.dusk.mix(c.ember, 0.8)), glow(c.ember));
    // Their middles are at the edge of the chat: half of each is seen, twenty pixels of it.
    let light = |size, across, color| Figure::new(Picture::Glow(size), color, [across, 100.0]);
    let mut fire = vec![light([150.0, 34.0], 50.0, far)];
    for (across, secs, from) in [(17.0, 4.9, 0.35), (51.0, 4.1, 0.0), (84.0, 5.6, 0.6)] {
        fire.push(light([58.0, 40.0], across, near).goes(Move::new("flicker", secs, from).softly()));
    }
    // Lights come before all else, and in two colours at the most: the fire takes the place of those of the picture.
    s.figures.retain(|f| !matches!(f.picture, Picture::Glow(_)));
    s.figures.splice(0..0, fire);
    // What stands before the light has it on.
    for f in &mut s.figures {
        if matches!(&f.picture, Picture::Shape(id) if id.starts_with("near")) {
            f.color = c.lit_by_fire(f.color);
        }
    }
    if !sparks {
        return;
    }
    way(s, "sway", aside(-11.0), aside(11.0));
    motion(
        s,
        "burn",
        vec![
            shown(0.0, 0.0),
            shown(7.0, 1.0),
            shown(38.0, 0.75),
            shown(52.0, 1.0),
            shown(100.0, 0.0),
        ],
    );
    for h in HEIGHTS {
        let up = Frame {
            down: -f32::from(h),
            ..Frame::default()
        };
        way(s, &format!("rise-{h}"), below(24.0), up);
    }
    for k in 1..=SPARKS {
        let p = speck(k);
        // A few are near: large and quick.
        let near = k > 32;
        let size = match (near, k % 2) {
            (true, _) => 7.0,
            (_, 1) => 3.0,
            _ => 4.0,
        } * (1.0 - 0.45 * p.slow);
        let secs = (if near { 9.0 } else { 15.0 }) * (0.75 + 0.55 * p.slow);
        let color = if !near && k % 2 == 1 { c.gold } else { c.spark };
        let height = HEIGHTS[usize::from((p.high * 5.0) as u8).min(4)];
        let spark = Figure::new(Picture::Dot([size * 0.7, size]), color, [100.0 * p.across, 100.0])
            .goes(Move::new(&format!("rise-{height}"), secs, p.gone))
            .goes(Move::new("sway", 1.7 + 1.6 * p.slow, p.down).swings())
            .goes(Move::new("burn", secs, p.gone));
        s.figures.push(spark);
    }
}

const FIREFLIES: u8 = 24;

/// Fireflies that go about their places up and down, left and right, long alight and then out for a moment; and stars
/// where nothing else is behind them.
fn fireflies(s: &mut Scene, c: &Colours, flies: bool) {
    if s.figures.is_empty() {
        crate::pictures::tile(s, "stars", shapes::STARS, c.white);
    }
    if !flies {
        return;
    }
    way(s, "across", aside(-90.0), aside(90.0));
    way(s, "down", below(-70.0), below(70.0));
    let glow = [
        (0.0, 0.08),
        (10.0, 1.0),
        (24.0, 0.7),
        (38.0, 1.0),
        (52.0, 0.7),
        (66.0, 1.0),
        (78.0, 0.75),
        (88.0, 0.95),
        (100.0, 0.08),
    ];
    motion(s, "glow", glow.map(|(at, opacity)| shown(at, opacity)).to_vec());
    for k in 1..=FIREFLIES {
        let p = speck(k);
        let near = k > 10;
        let size = (if near { 6.0 } else { 4.0 }) * (1.0 - 0.45 * p.slow);
        let slow = 0.75 + 0.55 * p.slow;
        let secs = (if near { 9.0 } else { 12.0 }) * slow;
        let at = [100.0 * p.across, 8.0 + 80.0 * p.down];
        let fly = Figure::new(Picture::Dot([size, size]), c.gold, at)
            .goes(Move::new("across", secs, p.gone).swings())
            .goes(Move::new("down", 0.62 * secs, p.high).swings())
            .goes(Move::new("glow", 10.0 * slow, speck(k * 3).gone).softly());
        s.figures.push(fly);
    }
}

const BUBBLES: u8 = 22;

/// Bubbles that rise from below, swaying, and are gone at the top.
fn bubbles(s: &mut Scene, c: &Colours) {
    s.shapes.push(drawn("bubble", shapes::BUBBLE));
    let up = |at: f32, down: f32, opacity: f32| Frame {
        at,
        down,
        opacity,
        ..Frame::default()
    };
    let rise = vec![
        up(0.0, 6.0, 0.0),
        up(6.0, 0.0, 1.0),
        up(84.0, -78.0, 1.0),
        up(100.0, -94.0, 0.0),
    ];
    motion(s, "rise", rise);
    // The nearer, the larger: a size is of a motion, and the last move has it.
    const SIZES: [f32; 3] = [0.4, 0.65, 1.0];
    for (i, size) in SIZES.into_iter().enumerate() {
        let scaled = |x: f32| Frame {
            scale: [size, size],
            ..aside(x)
        };
        way(s, &format!("float-{i}"), scaled(-9.0), scaled(9.0));
    }
    let rim = c.bubble();
    for k in 1..=BUBBLES {
        let p = speck(k);
        let i = usize::from(k % 3);
        let secs = (30.0 - 5.0 * i as f32) * (0.8 + 0.5 * p.slow);
        let bubble = Figure::new(Picture::Shape("bubble".into()), rim, [100.0 * p.across, 100.0])
            .goes(Move::new("rise", secs, p.gone))
            .goes(Move::new(&format!("float-{i}"), 2.6 + 1.8 * p.high, p.down).swings());
        s.figures.push(bubble);
    }
}

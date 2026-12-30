//! The colours of the backdrops, made of those of the user's theme.

use mostik_plugin_api::look::paint::{self, Color};
use mostik_plugin_api::scene::{Ground, Scene, Theme};

/// What a sky is tinted into: white in the light mode, a deep blue in the dark one.
const PALE: Color = Color::rgb(0xffffff);
const DEEP: Color = Color::rgb(0x0a0f1a);

pub struct Colours {
    theme: Theme,
    /// The theme is grey but for what is selected in it: so are its skies in the dark mode.
    grey: bool,
    pub day: Color,
    pub dusk: Color,
    pub night: Color,
    pub flake: Color,
    pub drop: Color,
    pub ember: Color,
    pub spark: Color,
    pub gold: Color,
    pub white: Color,
}

impl Colours {
    pub fn of(t: &Theme) -> Self {
        let own = |light: u32, dark: u32| Color::rgb(if t.dark { dark } else { light });
        let [r, g, b] = t.side.0;
        let grey = t.dark && r.max(g).max(b) - r.min(g).min(b) < 12;
        let sky = |light, dark, part, deep| {
            t.nearest(if grey {
                t.side.mix(Color::default(), deep)
            } else {
                t.main.mix(own(light, dark), part)
            })
        };
        Self {
            theme: t.clone(),
            grey,
            day: sky(0xffffff, 0x0e1422, 0.88, 0.35),
            dusk: sky(0xffffff, 0x141a2a, 0.93, 0.2),
            night: sky(0xd8dff0, 0x05070f, 0.80, 0.5),
            flake: own(0xffffff, 0xe8eef8).mix(t.ground, if t.dark { 0.3 } else { 0.0 }),
            drop: own(0x8ea3ba, 0x9db0c6),
            ember: own(0xffc4a6, 0x6a1a08),
            spark: own(0xf0600a, 0xff8a2a),
            gold: own(0xd99a10, 0xf2d16b),
            white: own(0xffffff, 0xe8eef8),
        }
    }

    /// The colour of the theme, `part` (0 to 1) of it, its hue turned by so many degrees; the rest is white in the light
    /// mode and nearly black in the dark one. What is far is pale, and so it goes with every theme.
    pub fn tint(&self, part: f64, turned: f64) -> Color {
        let (from, to) = match (self.theme.dark, self.grey) {
            (true, true) => (self.theme.border.mix(self.theme.inks[0], 0.15), Color::rgb(0x08090b)),
            (true, false) => (self.theme.main, DEEP),
            (false, _) => (self.theme.main, PALE),
        };
        // Grey has no hue to turn.
        let from = if self.grey { from } else { turn(from, turned) };
        from.mix(to, 1.0 - part)
    }

    /// A tint that is `dark` parts of the theme's in the dark mode, and in the light one so much of it that it stands out
    /// of white by `light` to 1: the colours of the themes are not equally dark.
    pub fn of_mode(&self, dark: f64, light: f64, turned: f64) -> Color {
        if self.theme.dark {
            return self.tint(dark, turned);
        }
        (0..=100)
            .map(|part| self.tint(f64::from(part) / 100.0, turned))
            .find(|c| paint::contrast(PALE.0, c.0) >= light)
            .unwrap_or(self.theme.main)
    }

    /// The rim of a bubble.
    pub fn bubble(&self) -> Color {
        self.of_mode(0.9, 1.38, 0.0)
    }

    /// Light `want` over `ground` as strong as leaves room for the figures over it: they are to be faint on it and on all
    /// of the ground at once, or Mostik leaves them out.
    pub fn light(&self, want: Color, ground: &Ground) -> Color {
        self.theme.faint(want, &ground.shades()).unwrap_or(ground.colors[0])
    }

    /// Colours of a ground, as the theme takes them.
    pub fn sky(&self, colors: &[Color], angle: u16) -> Scene {
        Scene {
            ground: self.theme.nearest_ground(&Ground::new(colors, angle)),
            ..Scene::default()
        }
    }
}

/// `c` with its hue turned by `degrees`, as light as it was: around the axis of the greys.
fn turn(c: Color, degrees: f64) -> Color {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let along = (1.0 - cos) / 3.0;
    let aside = sin / 3f64.sqrt();
    let [r, g, b] = c.0.map(f64::from);
    let part = |a: f64, before: f64, after: f64| {
        (a * (cos + along) + before * (along + aside) + after * (along - aside))
            .round()
            .clamp(0.0, 255.0) as u8
    };
    Color([part(r, b, g), part(g, r, b), part(b, g, r)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hue_turns_and_grey_stays() {
        let red = Color::rgb(0xc02020);
        let green = turn(red, 120.0);
        assert!(green.0[1] > green.0[0] && green.0[1] > green.0[2], "{green:?}");
        assert_eq!(turn(red, 0.0), red);
        let grey = Color::rgb(0x808080);
        assert_eq!(turn(grey, 70.0), grey);
    }
}

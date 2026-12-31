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
            (true, true) => (self.theme.border.mix(self.theme.inks.text, 0.15), Color::rgb(0x08090b)),
            (true, false) => (self.theme.main, DEEP),
            (false, _) => (self.theme.main, PALE),
        };
        // Grey has no hue to turn.
        let from = if self.grey { from } else { turn(from, turned) };
        from.mix(to, 1.0 - part)
    }

    /// A tint that is `dark` parts of the theme's in the dark mode, and in the light one so much of it that it stands out
    /// of white by `light` to 1: the colours of the themes are not equally dark. Up to 1.23 what is large is not seen as a
    /// flash however it goes, and Mostik draws it as it is.
    pub fn of_mode(&self, dark: f64, light: f64, turned: f64) -> Color {
        if self.theme.dark {
            return self.tint(dark, turned);
        }
        (0..=200)
            .map(|part| self.tint(f64::from(part) / 200.0, turned))
            .find(|c| paint::contrast(PALE.0, c.0) >= light)
            .unwrap_or(self.theme.main)
    }

    /// The rim of a bubble.
    pub fn bubble(&self) -> Color {
        self.of_mode(0.9, 1.225, 0.0)
    }

    /// What stands nearest before the sky of `s`: in the dark, darker than all of it by as much as what shines there leaves; in
    /// the light mode it stands out of white by `light` to 1.
    pub fn close(&self, s: &Scene, light: f64, turned: f64) -> Color {
        let want = self.of_mode(0.0, light, turned);
        if self.theme.dark {
            near(s.ground.colors[0], want, 1.07)
        } else {
            want
        }
    }

    /// What is far before the sky of `s` and behind what is `near`: between them in the dark, whatever the theme, and told
    /// from the sky as high as it stands; in the light mode it stands out of white by `light` to 1.
    pub fn far(&self, s: &Scene, near: Color, light: f64, turned: f64) -> Color {
        if self.theme.dark {
            let sky = &s.ground.colors;
            sky[0].mix(sky[sky.len() - 1], 0.4).mix(near, 0.5)
        } else {
            self.of_mode(0.0, light, turned)
        }
    }

    /// `c` with the light of a fire on it.
    pub fn lit_by_fire(&self, c: Color) -> Color {
        c.mix(self.ember, if self.theme.dark { 0.25 } else { 0.5 })
    }

    /// The light in the windows of a house.
    pub fn window(&self) -> Color {
        if self.theme.dark { self.gold } else { self.white }
    }

    /// Light `want` over `ground` as strong as leaves room for the figures over it: they are to be faint on it and on all
    /// of the ground at once, or Mostik leaves them out. In the dark what shines is lighter still than its light.
    pub fn light(&self, want: Color, ground: &Ground) -> Color {
        let first = ground.colors[0];
        let most = self.theme.faint(want, &ground.shades()).unwrap_or(first);
        near(first, most, if self.theme.dark { 1.22 } else { paint::MAX_TEXTURE })
    }

    /// What is lighter than the sky over `ground`: in the dark it stands out of the darkest of it by `dark` to 1 at the
    /// most, which leaves room for what is lighter still and for what is darker than the sky; in the light mode it stands
    /// out of white by `light` to 1.
    pub fn bright(&self, ground: &Ground, dark: f64, light: f64, turned: f64) -> Color {
        let want = self.of_mode(0.9, light, turned);
        if self.theme.dark {
            near(ground.colors[0], want, dark)
        } else {
            want
        }
    }

    /// The top of a sky. In the dark all there is to draw goes between nearly black and as light as text reads on: it stands
    /// out of the dark end by little, which is for what stands before it, and leaves the most for what shines.
    pub fn top(&self, light: f64, turned: f64) -> Color {
        if !self.theme.dark {
            return self.of_mode(0.0, light, turned);
        }
        let end = self.tint(0.0, turned);
        (0..=100)
            .map(|part| self.tint(f64::from(part) / 100.0, turned))
            .find(|c| paint::contrast(end.0, c.0) >= 1.12)
            .unwrap_or(end)
    }

    /// The sky of a picture from `top` down to `low`, which are not far from each other: the contrast there may be is for
    /// what is drawn over them.
    pub fn over(&self, top: Color, low: Color) -> Scene {
        let top = self.theme.nearest(top);
        self.sky(&[top, near(top, low, 1.18)], 180)
    }

    /// Colours of a ground, as the theme takes them.
    pub fn sky(&self, colors: &[Color], angle: u16) -> Scene {
        Scene {
            ground: self.theme.nearest_ground(&Ground::new(colors, angle)),
            ..Scene::default()
        }
    }
}

/// The colour nearest to `want` that stands out of `from` by `most` to 1.
fn near(from: Color, want: Color, most: f64) -> Color {
    let steps = (0..=64).rev().map(|k| from.mix(want, f64::from(k) / 64.0));
    let mut fits = steps.filter(|c| paint::contrast(from.0, c.0) <= most);
    fits.next().unwrap_or(from)
}

/// `c` with its hue turned by `degrees` around the axis of the greys: the sum of its parts stays, how light it is to the
/// eye does not.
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

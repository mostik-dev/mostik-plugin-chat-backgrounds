use mostik_plugin_api::guest;
use mostik_plugin_api::look::paint::{self, Color};
use mostik_plugin_api::scene::{Figure, Motion, Picture};

use super::*;

/// The light and the dark mode of each theme of Mostik: what is selected in it, its sidebar and its accent in the dark.
fn themes() -> Vec<Theme> {
    let own = [
        (0x3f5f96, 0x1f2634, 0x1f2e49),
        (0x5e7230, 0x2f3422, 0x252d13),
        (0x7750d3, 0x362460, 0x302054),
        (0x1164a3, 0x1d1f23, 0x172c3c),
        (0x2bac76, 0x133b2b, 0x122f23),
        (0x2d8fd5, 0x112f4e, 0x172c3b),
        (0xe8912d, 0x4a1f13, 0x372715),
    ];
    let of = |(i, [main, side, accent]): (usize, [Color; 3]), dark: bool| {
        // Dusk, the first, has a ground of its own in the dark.
        let (ground, border, inks) = match (dark, i) {
            (false, _) => (0xffffff, 0xdddddd, [0x1d1c1d, 0x616061, 0x1264a3, 0xc01343, 0xa8123f]),
            (true, 0) => (0x1b1f27, 0x333a48, [0xd5dae3, 0x95a1b5, 0x82b5ee, 0xe8b38a, 0xf08aa6]),
            (true, _) => (0x202326, 0x37393d, [0xd1d2d3, 0x9a9b9e, 0x4fb3e3, 0xe8912d, 0xf08aa6]),
        };
        let ground = Color::rgb(ground);
        Theme {
            dark,
            ground,
            surface: Color::rgb(if dark { 0x2a2d30 } else { 0xf0f0f0 }),
            accent: if dark { accent } else { ground.mix(main, 0.17) },
            main,
            side,
            border: Color::rgb(border),
            inks: inks.map(Color::rgb).to_vec(),
        }
    };
    let own = own.map(|(main, side, accent)| [main, side, accent].map(Color::rgb));
    let all = own.into_iter().enumerate();
    all.flat_map(|t| [of(t, true), of(t, false)]).collect()
}

/// The values that have a picture: all but the last.
fn pictures() -> impl Iterator<Item = &'static str> {
    STILL[..STILL.len() - 1].iter().map(|v| v[0])
}

const NOON: Local = Local {
    year: 2027,
    month: 7,
    day: 5,
    hour: 12,
    minute: 0,
};

/// Each scene the user may pick, in each theme.
fn each(mut check: impl FnMut(&str, &Theme, &Scene)) {
    for (i, theme) in themes().iter().enumerate() {
        for [still, ..] in STILL {
            for [moving, ..] in MOVING {
                let scene = scene(still, moving, NOON, theme, false);
                check(&format!("{still}, {moving}, theme {i}"), theme, &scene);
            }
        }
    }
}

fn dot(f: &Figure) -> bool {
    matches!(f.picture, Picture::Dot(_))
}

#[test]
fn both_languages_describe_the_same_plugin() {
    let ru = guest::in_lang(Lang::Ru, ChatBackgrounds::manifest);
    let en = guest::in_lang(Lang::En, ChatBackgrounds::manifest);
    assert_eq!(ru.name, "Фоны чатов");
    assert_eq!(en.name, "Chat backgrounds");
    assert_ne!(ru.description, en.description);
    assert!(ru.same_but_texts(&en));
    for manifest in [&ru, &en] {
        assert_eq!(manifest.validate(), Ok(()));
        // Nothing to read, send or open.
        assert_eq!(manifest.permissions, [Permission::Backdrop]);
    }
}

/// What is offered is what there is.
#[test]
fn each_value_is_drawn() {
    let ids = |values: &[[&str; 3]]| values.iter().map(|v| v[0].to_owned()).collect::<Vec<_>>();
    let c = Colours::of(&themes()[0]);
    assert!(pictures().all(|id| pictures::picture(id, &c).is_some()));
    assert!(pictures::picture(STILL[STILL.len() - 1][0], &c).is_none());
    let motions = ids(&MOVING).into_iter().filter(|id| id != "none" && id != "auto");
    assert_eq!(motions.collect::<Vec<_>>(), motions::ALL);
    let theme = &themes()[0];
    let mut seen: Vec<Scene> = Vec::new();
    for still in ids(&STILL) {
        for moving in ids(&MOVING).iter().filter(|id| *id != "auto") {
            let s = scene(&still, moving, NOON, theme, false);
            assert!(!seen.contains(&s), "{still}, {moving}");
            // Something goes from one place to another, but where nothing is to move.
            let goes = |m: &Motion| {
                m.frames
                    .windows(2)
                    .any(|w| (w[0].x, w[0].y, w[0].right, w[0].down) != (w[1].x, w[1].y, w[1].right, w[1].down))
            };
            assert_eq!(s.motions.iter().any(goes), moving != "none", "{still}, {moving}");
            seen.push(s);
        }
    }
}

/// The light of colour `want` as Mostik draws it over `under`, to which its shades are added: as near to it as text reads
/// on every one of them.
fn lit(want: Color, theme: &Theme, under: &mut Vec<Color>) -> Option<Color> {
    let parts = (1..=20).rev().map(|k| theme.ground.mix(want, f64::from(k) / 20.0));
    let c = parts.into_iter().find(|c| under.iter().all(|u| theme.fades(*u, *c)))?;
    *under = under.iter().flat_map(|u| paint::shades(u.0, c.0)).map(Color).collect();
    under.sort_unstable();
    under.dedup();
    Some(c)
}

/// Mostik takes every scene, and draws all of it: the ground as it is, no figure left out, and the dots bright.
#[test]
fn mostik_draws_each_scene_whole() {
    each(|name, theme, scene| {
        assert_eq!(scene.problem(), None, "{name}");
        assert_eq!(theme.nearest_ground(&scene.ground), scene.ground, "{name}: the ground");
        assert!(scene.ground.colors.len() > 1, "{name}: the ground");
        let mut under = scene.ground.shades();
        // What a colour came to is one for all the figures of it.
        let mut known: Vec<(bool, Color)> = Vec::new();
        for f in &scene.figures {
            let light = matches!(f.picture, Picture::Glow(_));
            if dot(f) {
                assert!(scene.goes(f), "{name}: a dot stays");
            } else if !known.contains(&(light, f.color)) {
                known.push((light, f.color));
                let ink = if light {
                    lit(f.color, theme, &mut under)
                } else {
                    theme.faint(f.color, &under)
                };
                assert!(ink.is_some(), "{name}: {:?} is left out", f.picture);
                under.extend(ink);
            }
        }
    });
}

/// A picture is seen: what is drawn over the ground stands out of it.
#[test]
fn pictures_are_seen_in_each_theme() {
    for theme in themes() {
        for still in pictures() {
            let s = scene(still, "none", NOON, &theme, false);
            let ground = [s.ground.colors[0], *s.ground.colors.last().unwrap()];
            let shapes = s.figures.iter().filter(|f| !matches!(f.picture, Picture::Glow(_)));
            let most = shapes
                .filter_map(|f| theme.faint(f.color, &ground))
                .flat_map(|c| ground.map(|g| paint::contrast(g.0, c.0)))
                .fold(0.0, f64::max);
            assert!(most > 1.11, "{still}, {:?}: {most}", theme.main);
        }
    }
}

/// With nothing that moves the scene stands, and only then.
#[test]
fn a_picture_alone_stands_still() {
    each(|name, _, scene| {
        assert_eq!(scene.still, name.contains(", none,"), "{name}");
        assert!(!scene.still || !scene.figures.iter().any(dot), "{name}");
    });
}

/// Where the system asks for less motion nothing hangs in the air.
#[test]
fn a_calm_scene_has_no_specks() {
    let theme = &themes()[0];
    for still in ["plain", "forest", "space"] {
        for moving in motions::ALL {
            let calm = scene(still, moving, NOON, theme, true);
            assert_eq!(calm.problem(), None, "{still}, {moving}");
            assert!(!calm.figures.iter().any(dot), "{still}, {moving}");
            // The picture is as it is without motion, but for the light of the fire.
            if still != "plain" && moving != "campfire" {
                let alone = scene(still, "none", NOON, theme, false);
                assert_eq!(calm.figures, alone.figures, "{still}, {moving}");
            }
        }
    }
}

#[test]
fn each_season_has_its_own() {
    let theme = &themes()[1];
    for (month, hour, is) in [
        (12, 23, "snow"),
        (2, 12, "snow"),
        (3, 12, "rain"),
        (11, 21, "rain"),
        (6, 5, "fluff"),
        (7, 18, "fluff"),
        (7, 19, "campfire"),
        (7, 22, "campfire"),
        (8, 23, "fireflies"),
        (8, 4, "fireflies"),
    ] {
        let now = Local { month, hour, ..NOON };
        let auto = scene("dunes", "auto", now, theme, false);
        assert_eq!(auto, scene("dunes", is, NOON, theme, false), "{month} {hour}");
    }
}

/// Only the colours are of the theme: as it changes, all goes on from where it was.
#[test]
fn a_scene_goes_the_same_in_each_theme() {
    let themes = themes();
    for still in pictures() {
        for moving in motions::ALL {
            let bare = |t: &Theme| {
                let mut s = scene(still, moving, NOON, t, false);
                s.ground.colors.clear();
                s.figures.iter_mut().for_each(|f| f.color = Color::default());
                s
            };
            let first = bare(&themes[0]);
            assert!(themes.iter().all(|t| bare(t) == first), "{still}, {moving}");
        }
    }
}

/// In a grey theme the sky is grey, though what is selected in it is blue.
#[test]
fn a_grey_theme_has_grey_skies() {
    let midnight = &themes()[6];
    assert_eq!(midnight.main, Color::rgb(0x1164a3));
    for [still, ..] in STILL {
        for [moving, ..] in MOVING {
            for Color([r, _, b]) in scene(still, moving, NOON, midnight, false).ground.colors {
                assert!(r.abs_diff(b) <= 8, "{still}, {moving}: {r} {b}");
            }
        }
    }
}

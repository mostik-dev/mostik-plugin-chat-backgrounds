//! «Фоны чатов» / Chat backgrounds: a still picture behind the messages of Telemost chats in Mostik, and what moves over
//! it: snow, rain, sparks of a campfire, fireflies.
//!
//! Mostik draws all of it from the manifest, in the colours of the user's theme: no code of the plugin runs for it, and
//! the plugin learns nothing of the chats, the theme or the time. Nothing goes to the network.

use mostik_plugin_api::backdrop::Picture;
use mostik_plugin_api::guest::{self, Plugin, export_plugin};
use mostik_plugin_api::{Backdrop, ChoiceDecl, Lang, Manifest, Permission, ValueDecl};

struct ChatBackgrounds;

/// The pictures: grayscale, since Mostik gives them the colours of the theme.
const PICTURES: [(&str, &[u8]); 7] = [
    ("doodles", include_bytes!("../pictures/doodles.jpg")),
    ("mountains", include_bytes!("../pictures/mountains.jpg")),
    ("forest", include_bytes!("../pictures/forest.jpg")),
    ("dunes", include_bytes!("../pictures/dunes.jpg")),
    ("waves", include_bytes!("../pictures/waves.jpg")),
    ("space", include_bytes!("../pictures/space.jpg")),
    ("city", include_bytes!("../pictures/city.jpg")),
];

/// How wide a piece of the doodles is, in pixels: less than half of the file, sharp on a dense screen.
const DOODLES_WIDE: u16 = 400;

/// Values of the choices, the default first: the ID, and the titles in Russian and in English.
const STILL: [[&str; 3]; 8] = [
    ["doodles", "Рисунки", "Doodles"],
    ["mountains", "Горы", "Mountains"],
    ["forest", "Лес", "Forest"],
    ["dunes", "Дюны", "Dunes"],
    ["waves", "Волны", "Waves"],
    ["space", "Космос", "Space"],
    ["city", "Город", "City"],
    ["plain", "Без картинки", "No picture"],
];
const MOVING: [[&str; 3]; 8] = [
    ["none", "Нет", "None"],
    ["auto", "По дате и времени", "By date and time"],
    ["snow", "Снег", "Snow"],
    ["rain", "Дождь", "Rain"],
    ["campfire", "Искры костра", "Campfire sparks"],
    ["fireflies", "Светлячки", "Fireflies"],
    ["fluff", "Пух", "Fluff"],
    ["bubbles", "Пузырьки", "Bubbles"],
];

fn backdrop() -> Backdrop {
    let mut backdrop: Backdrop = serde_json::from_str(include_str!("../backdrop.json")).expect("backdrop.json");
    backdrop.pictures = PICTURES
        .iter()
        .map(|(id, jpeg)| Picture {
            id: (*id).into(),
            jpeg: guest::picture(jpeg),
            tile: (*id == "doodles").then_some(DOODLES_WIDE),
        })
        .collect();
    backdrop
}

fn choice(id: &str, title: &str, description: &str, values: &[[&str; 3]], lang: Lang) -> ChoiceDecl {
    ChoiceDecl {
        id: id.into(),
        title: title.into(),
        description: description.into(),
        values: values
            .iter()
            .map(|[id, ru, en]| ValueDecl {
                id: (*id).into(),
                title: match lang {
                    Lang::Ru => *ru,
                    Lang::En => *en,
                }
                .into(),
            })
            .collect(),
        default: Some(values[0][0].into()),
    }
}

impl Plugin for ChatBackgrounds {
    fn manifest() -> Manifest {
        let lang = guest::lang();
        let (name, description, picture, motion) = match lang {
            Lang::Ru => (
                "Фоны чатов",
                "Картинка за сообщениями и анимация поверх неё: снег, дождь, искры костра, светлячки. \
                 Цвета картинок берутся из вашей темы.",
                ("Картинка", "Стоит на месте и не нагружает компьютер."),
                (
                    "Анимация",
                    "«По дате и времени»: зимой снег, весной и осенью дождь, летом днём пух, вечером искры костра, \
                     ночью светлячки. Пока окно видно, анимация нагружает компьютер.",
                ),
            ),
            Lang::En => (
                "Chat backgrounds",
                "A picture behind the messages and motion over it: snow, rain, campfire sparks, fireflies. \
                 The pictures take the colours of your theme.",
                ("Picture", "Stands still and costs your computer nothing."),
                (
                    "Motion",
                    "By date and time: snow in winter, rain in spring and autumn; in summer fluff by day, campfire \
                     sparks in the evening, fireflies at night. While the window is seen, motion loads your computer.",
                ),
            ),
        };
        Manifest {
            id: "chats.backgrounds".into(),
            name: name.into(),
            version: env!("CARGO_PKG_VERSION").into(),
            description: description.into(),
            icon: Some(guest::icon(include_bytes!("../icon.png"))),
            permissions: vec![Permission::Backdrop],
            choices: vec![
                choice("picture", picture.0, picture.1, &STILL, lang),
                choice("motion", motion.0, motion.1, &MOVING, lang),
            ],
            backdrop: Some(backdrop()),
            ..Manifest::default()
        }
    }
}

export_plugin!(ChatBackgrounds);

#[cfg(test)]
mod tests {
    use mostik_plugin_api::backdrop::{Motion, Now, Paper};
    use mostik_plugin_api::limits;

    use super::*;

    fn at<'a>(
        b: &'a Backdrop,
        (month, hour): (u8, u8),
        picture: &str,
        motion: &str,
    ) -> (Option<&'a Paper>, Option<&'a Motion>) {
        let chosen = |id: &str| match id {
            "picture" => Some(picture.to_owned()),
            "motion" => Some(motion.to_owned()),
            _ => None,
        };
        let now = Now {
            month,
            hour,
            chosen: &chosen,
        };
        (b.paper_now(&now), b.motion_now(&now))
    }

    /// What moves, told by its first shape, or by its fire.
    fn moves(m: &Motion) -> &str {
        match m.textures.first().map(|t| t.shape.as_str()) {
            Some("snow-mid") => "snow",
            Some("stars") => "fireflies",
            Some(shape) => shape,
            None if m.fire.is_some() && !m.swarms.is_empty() => "campfire",
            None if !m.swarms.is_empty() => "bubbles",
            None => "nothing",
        }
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
            // The pictures go in it: Mostik takes no longer message.
            let size = serde_json::to_vec(manifest).unwrap().len();
            assert!(size < limits::MAX_MESSAGE_BYTES * 3 / 4, "{size}");
        }
    }

    /// Each picture offered is drawn, and each there is is offered; without one there is the paper of the motion.
    #[test]
    fn each_picture_has_its_paper() {
        let b = backdrop();
        let noon = (7, 12);
        for [id, ..] in STILL {
            for [motion, ..] in MOVING {
                let paper = at(&b, noon, id, motion).0.expect("a paper");
                let drawn = paper.print.as_ref().map(|p| p.picture.as_str());
                assert_eq!(drawn, (id != "plain").then_some(id), "{motion}");
            }
        }
        assert_eq!(b.pictures.len(), STILL.len() - 1);
        let plain = |motion| at(&b, noon, "plain", motion).0.unwrap().colors[0].clone();
        assert_eq!((plain("none"), plain("snow")), ("day".into(), "day".into()));
        assert_eq!(
            (plain("campfire"), plain("fireflies")),
            ("night".into(), "night".into())
        );
    }

    /// What is picked moves whenever it is, over any picture; by the date and the time, what the season has.
    #[test]
    fn each_motion_is_drawn_and_each_season_has_its_own() {
        let b = backdrop();
        for [id, ..] in MOVING.iter().filter(|[id, ..]| *id != "auto") {
            for when in [(1, 12), (7, 23), (10, 4)] {
                let motion = at(&b, when, "forest", id).1.map(moves);
                assert_eq!(motion, (*id != "none").then_some(*id));
            }
        }
        for (when, is) in [
            ((12, 23), "snow"),
            ((2, 12), "snow"),
            ((3, 12), "rain"),
            ((11, 21), "rain"),
            ((6, 5), "fluff"),
            ((7, 18), "fluff"),
            ((7, 19), "campfire"),
            ((7, 22), "campfire"),
            ((8, 23), "fireflies"),
            ((8, 4), "fireflies"),
        ] {
            assert_eq!(at(&b, when, "plain", "auto").1.map(moves), Some(is), "{when:?}");
            let night = matches!(is, "campfire" | "fireflies");
            let paper = at(&b, when, "plain", "auto").0.unwrap();
            assert_eq!(paper.colors[0] == "night", night, "{when:?}");
        }
    }
}

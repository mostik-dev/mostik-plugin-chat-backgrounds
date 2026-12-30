//! «Фоны чатов» / Chat backgrounds: a picture behind the messages of Telemost chats in Mostik, and what moves over it:
//! snow, rain, sparks of a campfire, fireflies.
//!
//! The plugin works out the scene by itself (`pictures`, `motions`): its outlines, where each figure is, how it goes, and
//! its colours of those of the user's theme (`colours`). Mostik plays it and keeps the messages over it readable. For it
//! the plugin gets the time, the colours of the theme and its own settings, and nothing of the chats. Nothing goes to the
//! network.

use mostik_plugin_api::guest::{self, Plugin, export_plugin};
use mostik_plugin_api::scene::Theme;
use mostik_plugin_api::{Backdrop, ChoiceDecl, Clock, Lang, Local, Manifest, Permission, Scene, ValueDecl};

mod colours;
mod motions;
mod outline;
mod pictures;
mod shapes;

use colours::Colours;

struct ChatBackgrounds;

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

/// The scene of picture `still` with motion `moving` over it; `calm` where the system asks for less motion.
fn scene(still: &str, moving: &str, now: Local, theme: &Theme, calm: bool) -> Scene {
    let c = Colours::of(theme);
    let moving = if moving == "auto" {
        motions::of_season(now)
    } else {
        moving
    };
    let mut scene = pictures::picture(still, &c).unwrap_or_else(|| motions::plain(moving, &c));
    motions::over(&mut scene, moving, &c, calm);
    // With nothing that moves Mostik has nothing to play, and the picture costs nothing.
    scene.still = !motions::ALL.contains(&moving);
    scene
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
            publisher: publisher().map(Into::into),
            permissions: vec![Permission::Backdrop],
            choices: vec![
                choice("picture", picture.0, picture.1, &STILL, lang),
                choice("motion", motion.0, motion.1, &MOVING, lang),
            ],
            ..Manifest::default()
        }
    }

    fn backdrop(now: Clock, theme: &Theme, calm: bool) -> Result<Backdrop, String> {
        let chosen = guest::choices()?;
        let of = |id: &str, values: &[[&str; 3]]| chosen.get(id).cloned().unwrap_or_else(|| values[0][0].into());
        let (still, moving) = (of("picture", &STILL), of("motion", &MOVING));
        let now = now.local();
        let backdrop = Backdrop::new(Some(scene(&still, &moving, now, theme, calm)));
        // By the date and the time it may be another one as the next hour begins.
        Ok(if moving == "auto" {
            backdrop.again(60 - u16::from(now.minute))
        } else {
            backdrop
        })
    }
}

export_plugin!(ChatBackgrounds);

/// The publisher's key, the second line of `minisign.pub`: Mostik installs the module only with its signature by this
/// key, which every release has. None in a build with the feature `unsigned`, which installs with no signature.
fn publisher() -> Option<&'static str> {
    if cfg!(feature = "unsigned") {
        return None;
    }
    include_str!("../minisign.pub").lines().nth(1).map(str::trim)
}

#[cfg(test)]
mod tests;

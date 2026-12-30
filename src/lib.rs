//! «Фоны чатов» / Chat backgrounds for Telemost chats in Mostik.

use mostik_plugin_api::guest::{self, Plugin, export_plugin};
use mostik_plugin_api::{Lang, Manifest};

struct ChatBackgrounds;

impl Plugin for ChatBackgrounds {
    fn manifest() -> Manifest {
        let (name, description) = match guest::lang() {
            Lang::Ru => ("Фоны чатов", "Статичные и анимированные фоны для чатов Телемоста."),
            Lang::En => (
                "Chat backgrounds",
                "Static and animated backgrounds for Telemost chats.",
            ),
        };
        Manifest {
            id: "chats.backgrounds".into(),
            name: name.into(),
            version: env!("CARGO_PKG_VERSION").into(),
            description: description.into(),
            ..Manifest::default()
        }
    }
}

export_plugin!(ChatBackgrounds);

#[cfg(test)]
mod tests {
    use super::*;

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
            assert!(manifest.permissions.is_empty());
        }
    }
}

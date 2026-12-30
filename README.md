# mostik-plugin-chat-backgrounds
Плагин Мостика: статичные и анимированные фоны для чатов Телемоста / Mostik plugin: static and animated backgrounds for Telemost chats

Плагин в разработке: фон он пока не меняет.

## Сборка и проверка

```sh
rustup target add wasm32-unknown-unknown
cargo test --locked
cargo build --locked --release --target wasm32-unknown-unknown
```

В настройках Мостика откройте раздел «Плагины», нажмите «Установить из файла» и выберите
`target/wasm32-unknown-unknown/release/mostik_plugin_chat_backgrounds.wasm`.

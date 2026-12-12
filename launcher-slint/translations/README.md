# Ukrainian launcher localization — prototype

Based on v0.5.8 (1a35a019ee2b3011210304b59b093e3c3f068042). English is the default. Settings > Display > Interface language selects English or Ukrainian; restart the launcher to apply. The choice is stored separately from launcher.toml.

This first prototype covers navigation, selected Play/status strings, and the language and appearance controls in Settings. Other pages, dynamic messages and the game overlay are not yet fully translated. The Slint catalog uses a common explicit context; Rust-generated UI strings use an exact-match table in src/locale.rs. Never translate protocol values, route IDs, player names or remote content.

The Actions build is diagnostic only (without an embedded client DLL). No game, network, update-signature or client code has been changed. Do not replace the official launcher or use this diagnostic artifact to launch the game.

## Prototype 02B

Expanded settings labels and explanatory texts, including Game, Network, Identity, Save, Display, Feedback, Beta and About. Translates explicit presentation strings only; retains option identifiers and user data. Reduced Ukrainian settings heading size to avoid splitting its final letter. Dynamic messages and other screens remain incomplete. Restart still required. Diagnostic build only.

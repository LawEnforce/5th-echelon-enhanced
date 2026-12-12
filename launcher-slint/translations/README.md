# Ukrainian launcher localization — prototype

Based on v0.5.8 (1a35a019ee2b3011210304b59b093e3c3f068042). English is the default. Settings > Display > Interface language selects English or Ukrainian; restart the launcher to apply. The choice is stored separately from launcher.toml.

This first prototype covers navigation, selected Play/status strings, and the language and appearance controls in Settings. Other pages, dynamic messages and the game overlay are not yet fully translated. The Slint catalog uses a common explicit context; Rust-generated UI strings use an exact-match table in src/locale.rs. Never translate protocol values, route IDs, player names or remote content.

The Actions build is diagnostic only (without an embedded client DLL). No game, network, update-signature or client code has been changed. Do not replace the official launcher or use this diagnostic artifact to launch the game.

## Prototype 02B

Expanded settings labels and explanatory texts, including Game, Network, Identity, Save, Display, Feedback, Beta and About. Translates explicit presentation strings only; retains option identifiers and user data. Reduced Ukrainian settings heading size to avoid splitting its final letter. Dynamic messages and other screens remain incomplete. Restart still required. Diagnostic build only.

## Prototype 02C

Expanded match screen, friends and server pages; translated selected formatted captions. Game modes, remote names, protocol values and callback identifiers remain unchanged. Some dynamic strings, match details, hosting and account dialogs still need localization and visual testing. Diagnostic build only; restart required.

## Prototype 02E

Translate chat date separators and the exact known chat rules, news navigation captions, setup, account and feedback dialogs and server hosting presentation strings. Keep original map and mission names, match mode names, player names, server names, addresses and technical identifiers. Do not machine-translate incoming news or player messages. Diagnostic build only, restart required; remaining generated errors and uncommon dialogs need audit and visual tests.

## Prototype 03

Language changes are dispatched from Settings to the Slint event-loop thread; the existing Rust page, match and Play models are refreshed without restarting the process. Save the preference using the same separate language file; restore the previous selection if saving fails. Keep page state and existing network/game settings. The game-launcher update guard uses the underlying notice instead of translated button text. Compile and test EN→UK→EN, rapid repeated toggles and restart persistence before promoting. Diagnostic build only.

## Prototype 04A

Targeted localization audit: all 25 Hook::LABELS (including the feature-gated entry) have Ukrainian translations in the launcher presentation dictionary. The shared hook configuration, serialized values and hook behavior are unchanged. Also localize notification choices, beta feature captions, advanced diagnostics explanation, and match capacity/friend captions. Keep original map, mission, and mode names. This is not a complete audit of every error or dialog; diagnostic build only.

## Prototype 04B — BlacklistFix identity and preference UI

Upstream product/version remain 5th Echelon Enhanced 0.5.8. Unofficial modification BlacklistFix 0.1.0-dev, credited to Daimonos for Ukrainian localization and modification development. Original authors and license notices preserved. Settings > BlacklistFix stores independent opt-in preferences (default off) in blacklistfix-preferences.json under setup::app_data_dir(). These preferences are not applied by the diagnostic executable. Integration of the separately tested native C++ CPU affinity monitor and borderless configuration fix is a subsequent step. No changes to the game binaries, DLL, network, updater or release version. The full remaining-string audit is still pending.

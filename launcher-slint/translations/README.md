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

## Prototype 04C — processor selection preferences

Automatic (up to eight), Manual (select a count), All available logical processors. Both existing fix toggles remain opt-in. Older preference files are read with default mode Auto and manual count 8, preserving their switch values. The launcher estimates available logical processors using Rust available_parallelism; the preview clamps manual counts to the current available range (minimum two, or one on a single-processor system). This is not a measurement of game affinity or a performance guarantee. The native C++ helper must validate its own game process affinity/processor group topology at runtime. No fix is applied by this diagnostic build. Four focused unit tests cover migration, opt-in defaults, count bounds and serialization. No game files, network, DLL or release-version changes.

## Prototype 04C.1 — inline processor model

Display the processor brand string immediately before the existing available logical processor count, within the existing BlacklistFix preference card. Read CPUID extended brand leaves on x86/x86_64, normalize whitespace, cache the model for the session; use a localized unknown label if unavailable. No new dependencies, WMI, external process, network request or hardcoded hardware model. Existing count calculation and saved preferences are unchanged. Add a focused normalization test to the existing CI test filter. Physical-core topology is not inferred from logical processor count. Diagnostic build only.

## Prototype 04D.1 — Ukrainian editorial review

Use natural, restrained Ukrainian UI prose rather than literal word-for-word translation. Prefer clear technical terms, consistent labels, polite plural imperatives, neutral numeric labels where Ukrainian plural inflection is not implemented, and complete sentences for help text. Preserve English source strings, action IDs, game/map/mode names, player names, network data and technical identifiers. Revise selected existing dictionary entries, fix match seat/queue counts, and connect missed settings headings to the existing dictionary. Do not claim a complete localization audit: rare dialogs, OS notifications, dynamic errors and unreviewed strings remain for follow-up. Diagnostic build only.

## RUN 04D.2 R1 — approved #13 baseline, 2026-12-13

Build #13 (58e52183b5424c36559c198cd3912a93041e8dee) accepted by the user after visual review of 28 screenshots. Localization is PARTIAL PASS; game tests not performed. Build #14 (3d08e5b8a1d5b5ed148e3e6636cf35a4869dbbe2) is rejected and invalid, failed E0308 before producing an artifact; do not use or retry. Reconstruct the next candidate from the #13 tree, retaining Git history with #14 as the parent. Reapply read-only Windows DXGI adapter names and dedicated VRAM, with explicit unit-returning match arms for error/empty cases, and test UTF-16 names. No game GPU selection or driver changes. Localize visible save age, identity, client status, brightness descriptions, network reach result, support link captions and log levels; preserve English behavior and technical values. Distinguish plural match filter labels from singular status labels; retain unknown diagnostic reasons and remote content, map names and mode names. Use natural Ukrainian wording. The network relay explanation refers to using the relay at game start, not requesting port mapping. Do not equate required players with free slots unless the underlying game data establishes that. Add relative-time morphology tests to existing blacklistfix::tests filter. The remaining rare dialogs, additional diagnostic variants and in-game overlay are not certified. Physical core inventory is out of scope. No DLL or native fix applied by this diagnostic candidate.

## RUN 04D.3 — first-run access and diagnostic captions

Base: build #15, 898e7b56eba34e9d93c21a88a4e3565fd3f2ed76. Build and automated tests passed; visual desktop CPU/GPU inventory passed; laptop without game could not enter settings because release notes reopened. Exact root cause of the laptop issue is not verified. Add language choice and explicit Display/BlacklistFix navigation to guided setup, retaining game/server validation and the English default. Make footer version label passive during guided setup and in compact rail, retaining release notes through About. Constrain hit areas and deduplicate queued release-note dialogs. Add a visible dismiss button at top of release notes without skipping other required questions. Localize observed successful diagnostic labels and dynamic host/account/adapter names; preserve raw IDs and English originals. Shorten diagnostic button. Add test to existing blacklistfix::tests filter. Validate a clean profile with no game, small window, EN/UK live switch, persistence, direct settings entry, return to Play wizard, and laptop hardware inventory. No game installation, network changes or native corrections performed by this diagnostic build. No claim of complete localization of release-note contents or other rare dialogs.

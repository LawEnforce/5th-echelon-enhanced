//! The guided setup (the Tauri launcher's Setup.vue): find the game, choose a server, pick a
//! name when there's no account there yet, and on a first setup the new game options. The setup
//! itself (installing the client, the account, the settings) is the shared library's, run by
//! core::connect; its steps show in the activity bar. Shown instead of Play until there's a game
//! and a server, while the player changes server, and on a first setup until its options are
//! chosen.

use super::*;
use crate::commands::Launcher;
use crate::tauri::Manager;

const STEPS: [&str; 5] = ["Find the game", "Choose a server", "Pick your name", "Game options", "Play"];
const INTRO_SETUP: &str = "These change how the game plays. Each is set as we recommend; tick or untick any you like.";

#[derive(Default)]
pub struct SetupPage {
    /// A first setup (no game or no server when the launcher started): its options come last.
    pub fresh: bool,
    /// The player asked to change server (Play's "Choose a server"): the server step again.
    pub editing: bool,
    server: String,
    typed: bool,
    lan: Vec<String>,
    looked: bool,
    /// The name step: the server, and whether the name was taken.
    naming: Option<(String, bool)>,
    nick: String,
    choices: Option<Vec<bool>>,
}

impl SetupPage {
    pub fn new(fresh: bool) -> Self {
        Self { fresh, ..Default::default() }
    }

    /// Whether the setup shows instead of Play.
    pub fn shown(&self, info: &crate::core::Info) -> bool {
        !info.managed && (info.game_dir.is_none() || info.server.is_none() || self.editing || self.fresh || self.naming.is_some())
    }

    /// A setup that stopped for a name: its name step.
    pub fn needs_name(&mut self, server: String, suggested: String, taken: bool) {
        self.nick = suggested;
        self.naming = Some((server, taken));
    }

    fn step(&self, info: &crate::core::Info) -> usize {
        if info.game_dir.is_none() {
            0
        } else if self.naming.is_some() {
            2
        } else if info.server.is_none() || self.editing {
            1
        } else if self.fresh {
            3
        } else {
            1
        }
    }
}

impl Screen for SetupPage {
    fn live_edits(&self) -> bool {
        true
    }

    fn view(&mut self, app: &AppHandle) -> PageView {
        let core = app.state::<Launcher>().0.clone();
        let info = crate::core::info(&core);
        let step = self.step(&info);
        let mut r = Rows::default();
        // These controls do not depend on an installed game or a connected server.
        r.add(segments("setup_language", crate::locale::text("Interface language"),
            &[("en".into(), "English".into()), ("uk".into(), "Українська".into())],
            crate::locale::active()));
        r.add(buttons(vec![
            super::b("setup-display", crate::locale::text("Settings")),
            super::b("setup-blacklistfix", "BlacklistFix"),
        ]));
        const WHAT: &str = "The launcher sets everything up and keeps the game's original files, so you can undo it any time. You need your own copy of the game.";
        // What it is goes under the title, with the mark, in the page's head (the setup's
        // layout: a dialog's width, centred both ways).
        let steps: Vec<(String, String)> = STEPS.iter().enumerate().map(|(i, n)| (i.to_string(), format!("{}  {}", i + 1, crate::locale::text(n)))).collect();
        r.add(segments("steps", if crate::locale::is_uk() { format!("Крок {} із {}", step + 1, STEPS.len()) } else { format!("Step {} of {}", step + 1, STEPS.len()) }, &steps, &step.to_string()));
        match step {
            0 => {
                r.card(crate::locale::text("Find Splinter Cell: Blacklist"));
                r.add(note(crate::locale::text("It wasn't in Steam, Ubisoft Connect or the usual folders. Choose the folder you installed it to.")));
                r.add(buttons(vec![super::b("pick", crate::locale::text("Choose folder…")).kind("primary"), super::b("find", crate::locale::text("Look again"))]));
            }
            1 => {
                r.card(crate::locale::text("Choose a server"));
                r.add(note(crate::locale::text("Pick the closest server, or type a server's or a network's address. Connecting also installs the 5th Echelon client, keeping the game's original file so you can undo it.")));
                r.add(item(crate::locale::text("Splinter Cell: Blacklist found"), info.game_dir.clone().unwrap_or_default()).tone("ok"));
                let servers = crate::core::servers(&core, false);
                if let Some(best) = servers.rows.iter().find(|r| r.best) {
                    if self.server.trim().is_empty() || !self.typed {
                        self.server = best.host.clone();
                    }
                }
                if servers.network.is_some() && servers.rows.is_empty() {
                    r.add(note(crate::locale::text("The directory lists no servers right now.")));
                }
                for s in &servers.rows {
                    let chosen = self.server.trim() == s.host;
                    let mut sub = format!("{} · {} online", s.host, s.players);
                    if s.best {
                        sub.push_str(crate::locale::text(" · Best for you"));
                    } else if s.friends_only {
                        sub.push_str(crate::locale::text(" · Friends only"));
                    }
                    if !s.playing.is_empty() {
                        sub = format!("{}\n{sub}", s.playing);
                    }
                    let ping = s.ping.map_or(crate::locale::text("no answer").into(), |p| format!("{p} ms"));
                    r.add(
                        item(s.title.clone(), sub).text(ping).on(chosen).tone(if chosen { "accent" } else { "" }).button(
                            super::b(format!("pick:{}", s.host), if chosen { crate::locale::text("Chosen") } else { crate::locale::text("Choose") })
                                .kind("fix")
                                .enabled(!chosen && !info.connecting),
                        ),
                    );
                }
                r.add(
                    field("server", crate::locale::text("Or a server's address"), self.server.clone())
                        .placeholder(crate::locale::text("play.example.org or 192.168.1.20"))
                        .enabled(!info.connecting),
                );
                let mut row = Vec::new();
                if servers.network.is_some() {
                    row.push(super::b("ping", crate::locale::text("Ping again")));
                }
                row.push(super::b("lan", crate::locale::text("Find on my network")));
                r.add(buttons(row));
                if self.lan.len() > 1 {
                    r.add(note(crate::locale::text("Several servers answered on this network. Choose the one you want:")));
                    r.add(buttons(self.lan.iter().map(|ip| super::b(format!("pick:{ip}"), ip.clone())).collect()));
                } else if self.looked && self.lan.is_empty() {
                    r.add(note(crate::locale::text("No server answered on this network.")));
                }
                if let Some(n) = &servers.note {
                    r.add(note(n.clone()));
                }
                if info.connecting {
                    r.add(working(crate::locale::text("Connecting…")));
                } else {
                    let mut go = vec![super::b("connect", crate::locale::text("Connect")).kind("primary").enabled(!self.server.trim().is_empty())];
                    if info.server.is_some() {
                        go.push(super::b("cancel", crate::locale::text("Cancel")));
                    }
                    r.add(buttons(go));
                }
            }
            2 => {
                let (server, taken) = self.naming.clone().unwrap_or_default();
                r.card(crate::locale::text("Pick your name"));
                r.add(note(if crate::locale::is_uk() {
                    format!("Ви ще не маєте облікового запису на сервері {server}. Виберіть ім’я, яке бачитимуть інші гравці. Надалі вхід здійснюватиметься за вашим ідентифікатором.")
                } else {
                    format!("You don't have an account on {server} yet. Choose the name other players will see; your identity signs you in to it from now on.")
                }));
                r.add_if(taken, || warn(if crate::locale::is_uk() {
                    format!("Це ім’я вже використовується на сервері {server}. Виберіть інше.")
                } else { format!("Someone on {server} already has that name: choose another.") }));
                r.add(
                    field("nick", crate::locale::text("Your name"), self.nick.clone())
                        .placeholder(crate::locale::text("what other players see"))
                        .enabled(!info.connecting),
                );
                if info.connecting {
                    r.add(working(crate::locale::text("Creating your account…")));
                } else {
                    let mut go = vec![super::b("create", crate::locale::text("Create account")).kind("primary").enabled(!self.nick.trim().is_empty())];
                    if info.server.is_some() {
                        go.push(super::b("cancel", crate::locale::text("Cancel")));
                    }
                    r.add(buttons(go));
                }
            }
            _ => {
                let inner = core.lock();
                let game = inner.game.as_ref();
                let pending = launcher::new_options::pending(game);
                let offered = game.map(|g| launcher::new_options::offered(&pending, &g.dir)).unwrap_or_default();
                let blocked: Vec<Option<(&str, &str)>> = pending.iter().map(|o| game.and_then(|g| (o.blocked)(&g.dir))).collect();
                drop(inner);
                if pending.is_empty() {
                    self.fresh = false;
                }
                let choices = self.choices.get_or_insert_with(|| offered.clone());
                if choices.len() != pending.len() {
                    *choices = offered.clone();
                }
                r.card(crate::locale::text("Game options"));
                r.add(note(crate::locale::text(INTRO_SETUP)));
                for (i, o) in pending.iter().enumerate() {
                    let mut row = switch(format!("option:{i}"), crate::locale::text(o.title), choices[i]).sub(crate::locale::text(blocked[i].map_or(o.text, |b| b.1)));
                    if let Some((badge, _)) = blocked[i] {
                        row = row.enabled(false);
                        row.text = crate::locale::text(badge).to_uppercase();
                    } else if o.recommended {
                        row.text = crate::locale::text("RECOMMENDED").into();
                    }
                    r.add(row);
                }
                r.add(note(crate::locale::text(launcher::new_options::LATER)));
                r.add(buttons(vec![super::b("options", crate::locale::text("Continue")).kind("primary")]));
            }
        }
        PageView {
            kicker: crate::locale::text("Operative setup").into(),
            title: crate::locale::text("Get online in a minute").into(),
            summary: crate::locale::text(WHAT).into(),
            rows: r.done(),
            layout: "setup",
            ..Default::default()
        }
    }

    fn chosen(&mut self, app: &AppHandle, id: &str, index: usize) {
        if id == "setup_language" {
            if let Some(language) = ["en", "uk"].get(index) {
                app.window(crate::tauri::WindowCall::Language((*language).to_owned()));
            }
        }
    }

    fn toggled(&mut self, _app: &AppHandle, id: &str, on: bool) {
        if let Some(i) = id.strip_prefix("option:").and_then(|i| i.parse::<usize>().ok()) {
            if let Some(c) = self.choices.as_mut().and_then(|c| c.get_mut(i)) {
                *c = on;
            }
        }
    }

    fn edited(&mut self, id: &str, text: &str) {
        match id {
            "server" => {
                self.server = text.into();
                self.typed = true;
            }
            "nick" => self.nick = text.into(),
            _ => {}
        }
    }

    fn accepted(&mut self, app: &AppHandle, id: &str, text: &str) {
        self.edited(id, text);
        self.pressed(app, if id == "nick" { "create" } else { "connect" });
    }

    fn pressed(&mut self, app: &AppHandle, id: &str) {
        let core = app.state::<Launcher>().0.clone();
        match id {
            "setup-display" => { app.window(crate::tauri::WindowCall::Go("settings:display".into())); }
            "setup-blacklistfix" => { app.window(crate::tauri::WindowCall::Go("settings:blacklistfix".into())); }
            "pick" => {
                if let Some(dir) = rfd::FileDialog::new().set_title(crate::locale::text("Choose the folder with Blacklist_game.exe")).pick_folder() {
                    crate::core::choose_game_dir(&core, &dir.display().to_string());
                }
            }
            "find" => {
                if let Some(dir) = crate::core::find_games().first() {
                    crate::core::choose_game_dir(&core, dir);
                }
            }
            "ping" => {
                crate::core::servers(&core, true);
            }
            "lan" => {
                self.lan = crate::core::find_on_network().unwrap_or_default();
                self.looked = true;
                if let [one] = self.lan.as_slice() {
                    self.server = one.clone();
                    self.typed = false;
                }
            }
            "connect" => {
                if !self.server.trim().is_empty() && crate::core::connect(&core, self.server.trim(), None) {
                    self.editing = false;
                }
            }
            "create" => {
                if let Some((server, _)) = self.naming.take() {
                    crate::core::connect(&core, &server, Some(self.nick.trim().to_string()));
                }
            }
            "cancel" => {
                self.editing = false;
                self.naming = None;
            }
            "options" => {
                let mut inner = core.lock();
                let crate::core::Inner { game, notices, .. } = &mut *inner;
                if let Some(game) = game.as_mut() {
                    let pending = launcher::new_options::pending(Some(game));
                    if let Some(choices) = self.choices.take().filter(|c| c.len() == pending.len()) {
                        launcher::new_options::save(game, notices, &pending, &choices);
                    }
                }
                drop(inner);
                self.fresh = false;
                // What else waits before the first game (the diagnostics question).
                use crate::tauri::Emitter;
                let _ = app.emit("setup-done", ());
            }
            _ if id.starts_with("pick:") => {
                self.server = id[5..].to_string();
                self.typed = false;
                self.lan.clear();
            }
            _ => {}
        }
    }
}

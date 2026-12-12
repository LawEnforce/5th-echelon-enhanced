//! Friends (the Tauri launcher's Friends.vue, the 0.5.0 plan's P1): friends, requests both
//! ways, finding players and who's blocked, with the same words as the overlay. Remove, Block
//! and Switch server ask first; a block can be undone at once.

use launcher::flow::People;
use launcher::flow::Person;

use super::*;
use crate::commands::Launcher;
use crate::tauri::Manager;
use crate::tauri::WindowCall;

const BLOCK_MEANS: &str = "Neither of you can message, invite or friend the other, you don't see each other online, and quick match leaves out matches they're in.";

#[derive(Default)]
pub struct FriendsPage {
    tab: usize,
    query: String,
    searched: Option<String>,
    found: Option<Result<Vec<Person>, String>>,
    /// Asking first: the action, the person's id (or a server's host) and name.
    asking: Option<(String, String, String)>,
    /// What was just done that can be undone: its line, the action back, the id and name.
    undo: Option<(String, &'static str, String, String)>,
}

fn initial_line(p: &Person) -> String {
    let mut line = if p.online {
        p.activity.clone().unwrap_or_else(|| crate::locale::text("Online").into())
    } else {
        crate::locale::text("Offline").into()
    };
    if let Some(id) = &p.identity {
        line.push_str(&format!(" · {id}"));
    }
    line
}

fn page(rows: Vec<R>, side: Vec<R>) -> PageView {
    PageView {
        kicker: crate::locale::text("Squad").into(),
        title: crate::locale::text("Friends").into(),
        rows,
        side,
        split: 0.6,
        ..Default::default()
    }
}

impl FriendsPage {
    /// Who's online (or who a search found), as Find players lists them (the screenshots
    /// set it, with no server).
    pub fn set_found(&mut self, list: Vec<Person>) {
        self.found = Some(Ok(list));
        self.searched = None;
    }

    /// The page from the player's people: `busy` while connecting, `running` with the game
    /// running. Compact and regular: tabs (Friends, Requests, Find players, Blocked). Wide:
    /// two columns, the friends on the left (who's blocked a link under them) and requests,
    /// finding players and friends on other servers as cards on the right.
    pub fn build(&mut self, p: &People, busy: bool, running: bool, wide: bool) -> PageView {
        let mut r = Rows::default();
        let online = p.friends.iter().filter(|f| f.online).count();
        if !wide {
            let tabs = [
                (
                    "friends",
                    if p.friends.is_empty() {
                        crate::locale::text("Friends").to_string()
                    } else {
                        if crate::locale::is_uk() { format!("Друзі · {online}/{}", p.friends.len()) } else { format!("Friends · {online}/{}", p.friends.len()) }
                    },
                ),
                (
                    "requests",
                    match p.received.len() + p.sent.len() {
                        0 => crate::locale::text("Requests").into(),
                        n => if crate::locale::is_uk() { format!("Запити · {n}") } else { format!("Requests · {n}") },
                    },
                ),
                ("find", crate::locale::text("Find players").into()),
                (
                    "blocked",
                    if p.blocked.is_empty() {
                        crate::locale::text("Blocked").into()
                    } else {
                        if crate::locale::is_uk() { format!("Заблоковані · {}", p.blocked.len()) } else { format!("Blocked · {}", p.blocked.len()) }
                    },
                ),
            ];
            r.add(segments(
                "tab",
                "",
                &tabs.iter().map(|(i, l)| (i.to_string(), l.clone())).collect::<Vec<_>>(),
                tabs[self.tab].0,
            ));
        }
        self.asked(p, &mut r);
        r.out();
        if wide {
            // The left: the friends (or, from its link, who's blocked).
            if self.tab == 3 {
                r.add(caps(if crate::locale::is_uk() { format!("Заблоковані гравці · {}", p.blocked.len()) } else { format!("Blocked players · {}", p.blocked.len()) }));
                blocked(p, busy, &mut r);
                r.add(buttons(vec![super::b("tab:0", crate::locale::text("Back to your friends")).kind("link")]));
            } else {
                r.add(caps(if p.friends.is_empty() {
                    crate::locale::text("Your friends").to_string()
                } else {
                    if crate::locale::is_uk() { format!("Ваші друзі · у мережі {online} із {}", p.friends.len()) } else { format!("Your friends · {online} of {} online", p.friends.len()) }
                }));
                friends(p, busy, running, &mut r);
                if !p.blocked.is_empty() {
                    r.add(buttons(vec![super::b("tab:3", if crate::locale::is_uk() { format!("Заблоковані гравці: {} · Показати", p.blocked.len()) } else { format!("Blocked players: {} · Show", p.blocked.len()) }).kind("link")]));
                }
            }
            // The right: requests, finding players, friends on other servers.
            let mut side = Rows::default();
            side.card(&match p.received.len() + p.sent.len() {
                0 => crate::locale::text("Requests").to_string(),
                n => if crate::locale::is_uk() { format!("Запити · {n}") } else { format!("Requests · {n}") },
            });
            if p.received.is_empty() && p.sent.is_empty() {
                side.add(note(crate::locale::text("Nobody's waiting for your answer, and you haven't asked anyone.")));
            }
            requests(p, busy, &mut side);
            side.card(crate::locale::text("Find players"));
            self.find(p, busy, 6, &mut side);
            elsewhere(p, busy, running, &mut side);
            return page(r.done(), side.done());
        }
        match self.tab {
            0 => {
                friends(p, busy, running, &mut r);
                elsewhere(p, busy, running, &mut r);
            }
            1 => {
                if p.received.is_empty() && p.sent.is_empty() {
                    r.add(mark(crate::locale::text("No requests"), crate::locale::text("Nobody's waiting for your answer, and you haven't asked anyone.")));
                }
                if !p.received.is_empty() {
                    r.card(crate::locale::text("Waiting for your answer"));
                }
                requests(p, busy, &mut r);
            }
            2 => self.find(p, busy, usize::MAX, &mut r),
            _ => {
                r.add(note(format!(
                    "{} {}", crate::locale::text(BLOCK_MEANS), crate::locale::text("A block of a player with a 5th Echelon identity holds on every server that shares friends, when you have one too.")
                )));
                blocked(p, busy, &mut r);
            }
        }
        page(r.done(), Vec::new())
    }

    /// Asked first (Remove, Block, Switch server), and what was just done that can be undone.
    fn asked(&self, p: &People, r: &mut Rows) {
        if let Some((action, _, name)) = &self.asking {
            let (heading, means, button) = match action.as_str() {
                "block" => (if crate::locale::is_uk() { format!("Заблокувати {name}?") } else { format!("Block {name}?") }, crate::locale::text(BLOCK_MEANS).to_string(), crate::locale::text("Block")),
                "remove" => (
                    if crate::locale::is_uk() { format!("Видалити {name} зі списку друзів?") } else { format!("Remove {name} from your friends?") },
                    crate::locale::text("You can ask them to be friends again later.").to_string(),
                    crate::locale::text("Remove"),
                ),
                _ => {
                    let server = p.elsewhere.iter().find(|e| e.name == *name).map(|e| e.server.clone()).unwrap_or_default();
                    (
                        if crate::locale::is_uk() { format!("Перейти на {server}?") } else { format!("Switch to {server}?") },
                        if crate::locale::is_uk() { format!("Щоб грати з {name}, лаунчер налаштує підключення до сервера цього гравця з вашим ідентифікатором (друзі залишаться з вами) і попросить вибрати ім’я, якщо у вас там ще немає облікового запису.") } else { format!("To play with {name}, the launcher sets you up on their server with your identity (your friends come with you), and asks for a name there if you have no account on it yet.") },
                        crate::locale::text("Switch"),
                    )
                }
            };
            r.card(&heading);
            r.add(note(means));
            r.add(buttons(vec![
                super::b("confirm", button).kind(if action == "switch" { "primary" } else { "danger" }),
                super::b("cancel", crate::locale::text("Cancel")),
            ]));
        }
        if let Some((line, ..)) = &self.undo {
            r.out();
            r.add(item(line.clone(), "").button(super::b("undo", crate::locale::text("Undo")).kind("fix")));
        }
    }

    /// The search field and who it found (or who's online): at most `most` of them.
    fn find(&self, p: &People, busy: bool, most: usize, r: &mut Rows) {
        r.add(field("query", "", self.query.clone()).placeholder(crate::locale::text("A player's name")).button(super::b("search", crate::locale::text("Search"))));
        match &self.found {
            Some(Err(e)) => {
                r.add(bad(e.clone()));
            }
            Some(Ok(list)) if list.is_empty() => {
                r.add(note(match &self.searched {
                    Some(q) => format!("Nobody called \u{201c}{q}\u{201d} here."),
                    None if !p.everyone => crate::locale::text("None of your friends are online right now.").into(),
                    None => crate::locale::text("Nobody else is online right now.").into(),
                }));
            }
            Some(Ok(list)) => {
                let heading = match &self.searched {
                    Some(q) => format!("Players called \u{201c}{q}\u{201d}"),
                    None if !p.everyone => crate::locale::text("Friends online now").into(),
                    None => crate::locale::text("Online now").into(),
                };
                if most == usize::MAX {
                    r.card(&heading);
                } else {
                    r.add(caps(heading));
                }
                for q in list.iter().take(most) {
                    let act = match q.relation {
                        "friend" => super::b("none", crate::locale::text("Your friend")).kind("fix").enabled(false),
                        "sent" => super::b("none", crate::locale::text("Asked")).kind("fix").enabled(false),
                        "received" => super::b(format!("accept:{}:{}", q.id, q.name), crate::locale::text("Accept")).kind("primary").enabled(!busy),
                        _ => super::b(format!("request:{}:{}", q.id, q.name), crate::locale::text("Add friend")).enabled(!busy),
                    };
                    r.add(
                        item(q.name.clone(), initial_line(q))
                            .tone(if q.online { "accent" } else { "" })
                            .buttons(vec![act, super::b(format!("ask-block:{}:{}", q.id, q.name), crate::locale::text("Block")).kind("fix")]),
                    );
                }
                if list.len() > most {
                    r.add(note(if crate::locale::is_uk() { format!("Ще {}: скористайтеся пошуком за іменем.", list.len() - most) } else { format!("And {} more: search for a name to find them.", list.len() - most) }));
                }
            }
            None => {}
        }
    }
}

/// The friends, with what can be done with each (Join, Invite, Remove, Block).
fn friends(p: &People, busy: bool, running: bool, r: &mut Rows) {
    if p.friends.is_empty() {
        r.add(mark(crate::locale::text("No friends yet"), crate::locale::text("Find players to add some, or accept a request when one comes.")).button(super::b("tab:2", crate::locale::text("Find players")).kind("primary")));
    }
    for f in &p.friends {
        let mut acts = Vec::new();
        if f.with_me {
            acts.push(super::b("none", crate::locale::text("You're in it")).kind("fix").enabled(false));
        } else if f.joinable {
            acts.push(super::b(format!("join:{}:{}", f.id, f.name), crate::locale::text("Join")).kind("primary").enabled(!busy));
        } else if f.online && running {
            acts.push(super::b(format!("invite:{}:{}", f.id, f.name), crate::locale::text("Invite")).enabled(!busy));
        }
        acts.push(super::b(format!("ask-remove:{}:{}", f.id, f.name), crate::locale::text("Remove")).kind("fix"));
        acts.push(super::b(format!("ask-block:{}:{}", f.id, f.name), crate::locale::text("Block")).kind("fix"));
        r.add(item(f.name.clone(), initial_line(f)).tone(if f.online { "accent" } else { "muted" }).buttons(acts));
    }
}

/// Friends playing on other servers, as a card.
fn elsewhere(p: &People, busy: bool, running: bool, r: &mut Rows) {
    if p.elsewhere.is_empty() {
        return;
    }
    r.card(crate::locale::text("Playing on other servers"));
    for e in &p.elsewhere {
        let region = if e.region.is_empty() { String::new() } else { format!(" ({})", e.region) };
        r.add(
            item(e.name.clone(), if crate::locale::is_uk() { format!("На {}{region}: для спільної гри один із вас має перейти на сервер іншого", e.server) } else { format!("On {}{region}: to play together, one of you joins the other's server", e.server) })
                .tone("warn")
                .button(super::b(format!("ask-switch:{}:{}", e.host, e.name), crate::locale::text("Switch server")).enabled(!busy && !running)),
        );
    }
}

/// Requests both ways: waiting for the player's answer, and the ones they sent.
fn requests(p: &People, busy: bool, r: &mut Rows) {
    for q in &p.received {
        r.add(item(q.name.clone(), crate::locale::text("Wants to be friends")).tone(if q.online { "accent" } else { "" }).buttons(vec![
            super::b(format!("accept:{}:{}", q.id, q.name), crate::locale::text("Accept")).kind("primary").enabled(!busy),
            super::b(format!("decline:{}:{}", q.id, q.name), crate::locale::text("Decline")).enabled(!busy),
            super::b(format!("ask-block:{}:{}", q.id, q.name), crate::locale::text("Block")).kind("fix"),
        ]));
    }
    if !p.sent.is_empty() {
        r.card(crate::locale::text("You asked"));
        for q in &p.sent {
            r.add(item(q.name.clone(), crate::locale::text("Hasn't answered yet")).button(super::b(format!("cancel-request:{}:{}", q.id, q.name), crate::locale::text("Cancel request")).enabled(!busy)));
        }
    }
}

/// Who the player blocked, each with Unblock.
fn blocked(p: &People, busy: bool, r: &mut Rows) {
    if p.blocked.is_empty() {
        r.add(mark(crate::locale::text("Nobody blocked"), crate::locale::text("You haven't blocked anyone.")));
    }
    for q in &p.blocked {
        r.add(item(q.name.clone(), q.identity.clone().unwrap_or_default()).button(super::b(format!("unblock:{}:{}", q.id, q.name), crate::locale::text("Unblock")).enabled(!busy)));
    }
}

impl Screen for FriendsPage {
    fn refresh_every(&self) -> u64 {
        20
    }

    fn view(&mut self, app: &AppHandle) -> PageView {
        let core = app.state::<Launcher>().0.clone();
        let info = crate::core::info(&core);
        let mut r = Rows::default();
        if info.game_dir.is_none() || info.server.is_none() {
            r.add(
                mark(crate::locale::text("No server yet"), crate::locale::text("Set up the game and a server first: your friends are kept by your account there."))
                    .button(super::b("go-play", crate::locale::text("Set up on Play")).kind("primary")),
            );
            return page(r.done(), Vec::new());
        }
        let (people, signed_in, error) = crate::core::people(&core);
        if !signed_in {
            r.add(mark(crate::locale::text("No account yet"), crate::locale::text("Make an account on your server first: friends are kept by your account.")).button(super::b("go-play", crate::locale::text("Go to Play")).kind("primary")));
            return page(r.done(), Vec::new());
        }
        let Some(p) = people else {
            r.add(bad(if crate::locale::is_uk() { format!("Не вдалося отримати список друзів: {}", error.unwrap_or_default()) } else { format!("Couldn't read your friends: {}", error.unwrap_or_default()) }));
            r.add(buttons(vec![super::b("reload", crate::locale::text("Try again")).kind("link")]));
            return page(r.done(), Vec::new());
        };
        let wide = super::wide();
        // Who's online, for Find players (its tab, or its card at wide).
        if self.found.is_none() && (wide || self.tab == 2) {
            self.found = Some(crate::core::find_players(&app.state::<Launcher>().0, ""));
            self.searched = None;
        }
        self.build(&p, info.connecting, info.running, wide)
    }

    fn chosen(&mut self, _app: &AppHandle, id: &str, index: usize) {
        if id == "tab" {
            self.tab = index.min(3);
            self.asking = None;
        }
    }

    fn edited(&mut self, id: &str, text: &str) {
        if id == "query" {
            self.query = text.chars().take(32).collect();
        }
    }

    fn accepted(&mut self, app: &AppHandle, id: &str, text: &str) {
        self.edited(id, text);
        self.pressed(app, "search");
    }

    fn pressed(&mut self, app: &AppHandle, id: &str) {
        let core = app.state::<Launcher>().0.clone();
        let (action, rest) = id.split_once(':').unwrap_or((id, ""));
        let (who, name) = rest.split_once(':').unwrap_or((rest, ""));
        match action {
            "reload" => {}
            "go-play" => {
                app.window(WindowCall::Go("play".into()));
            }
            "tab" => self.tab = who.parse().unwrap_or(0),
            "search" => {
                let q = self.query.trim().to_string();
                self.found = Some(crate::core::find_players(&core, &q));
                self.searched = Some(q).filter(|q| !q.is_empty());
            }
            "cancel" => self.asking = None,
            "ask-remove" | "ask-block" | "ask-switch" => self.asking = Some((action[4..].to_string(), who.to_string(), name.to_string())),
            "confirm" => {
                if let Some((action, who, name)) = self.asking.take() {
                    if action == "switch" {
                        if crate::core::switch_to_friend(&core, &who) {
                            app.window(WindowCall::Go("play".into()));
                        }
                    } else {
                        crate::core::player_action(&core, &action, &who, &name);
                        if action == "block" {
                            self.undo = Some((if crate::locale::is_uk() { format!("Гравця {name} заблоковано.") } else { format!("Blocked {name}.") }, "unblock", who, name));
                        }
                    }
                }
            }
            "undo" => {
                if let Some((_, back, who, name)) = self.undo.take() {
                    crate::core::player_action(&core, back, &who, &name);
                }
            }
            "join" => crate::core::join_friend(&core, who, name),
            "cancel-request" => crate::core::player_action(&core, "cancel", who, name),
            "invite" | "accept" | "decline" | "request" | "unblock" => {
                crate::core::player_action(&core, action, who, name);
                // The list as searched, again: "Add friend" turns into "Asked".
                if self.found.is_some() {
                    let q = self.searched.clone().unwrap_or_default();
                    self.found = Some(crate::core::find_players(&core, &q));
                }
            }
            _ => {}
        }
    }
}

//! Keeps the companion running while something needs it, and passes on what the two say. See `docs/COMPANION.md`.
use crate::jobs::{Link, Msg};
use serde_json::{Map, Value};
use smooth_core::companion::{format, parse, Falls, FromNode, Lines, Phase, ToNode};
use smooth_core::store::{load, write_atomic};
use smooth_platform::companion::{node, Companion, Fail};
use smooth_platform::secret;
use smooth_platform::util::{data_dir, thread};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

/// How it is doing, for the settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mate {
    /// Nothing needs it.
    #[default]
    Off,
    Starting,
    On,
    /// It fell over and will be started again.
    Lost,
    /// It fell over too often.
    GaveUp,
    /// It speaks another version of the protocol.
    Mismatch,
    NoNode,
    OldNode,
    NoFiles,
}
pub enum News {
    Mate(Mate),
    Part(String, Phase, Option<String>),
    Data(String, Map<String, Value>),
    /// An action did not work, and why in one word.
    Failed(String, String),
}
pub enum Cmd {
    /// The integrations that are switched on, and the folder they may write to.
    Want(Vec<String>, Option<PathBuf>),
    Act(String, String, Map<String, Value>),
    Retry,
    Line(u32, Vec<u8>),
    Gone(u32),
}

const PATIENCE: Duration = Duration::from_secs(10);

pub fn start(link: &Link) -> Sender<Cmd> {
    let (tx, rx) = channel();
    let me = Keeper { link: link.clone(), tx: tx.clone(), on: vec![], folder: None, live: None, falls: Falls::default(), again: None, turn: 0, since: Instant::now() };
    thread("companion", move || me.run(rx));
    tx
}

struct Live {
    c: Companion,
    welcome: bool,
    /// What it has to answer until when: a greeting (0), actions, a ping.
    waits: HashMap<u32, (Instant, Option<String>)>,
    next: u32,
}
struct Keeper {
    link: Link,
    tx: Sender<Cmd>,
    on: Vec<String>,
    folder: Option<PathBuf>,
    live: Option<Live>,
    falls: Falls,
    again: Option<Instant>,
    /// Which start this is: what an earlier one said last may still arrive.
    turn: u32,
    since: Instant,
}
impl Keeper {
    fn run(mut self, rx: Receiver<Cmd>) {
        loop {
            // Without anything to wait for this sleeps until there is something to do.
            let until = self.live.iter().flat_map(|l| l.waits.values().map(|w| w.0)).chain(self.again).min();
            let c = match until {
                Some(t) => rx.recv_timeout(t.saturating_duration_since(Instant::now())),
                None => rx.recv().map_err(|_| RecvTimeoutError::Disconnected),
            };
            match c {
                Ok(c) => self.take(c),
                Err(RecvTimeoutError::Timeout) => self.late(),
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }
    fn say(&self, n: News) {
        self.link.send(Msg::Companion(n));
    }
    fn take(&mut self, c: Cmd) {
        match c {
            Cmd::Want(on, folder) => {
                // Its rights are given to it when it starts, and cannot be changed afterwards.
                if self.folder != folder {
                    self.folder = folder;
                    self.end(true);
                }
                self.want(on);
            }
            Cmd::Retry => {
                self.falls.forget();
                self.open();
            }
            Cmd::Act(name, action, args) => match &mut self.live {
                Some(l) if l.welcome => {
                    l.next += 1;
                    let id = l.next;
                    l.waits.insert(id, (Instant::now() + PATIENCE, Some(name.clone())));
                    self.send(&ToNode::Action { id, name, action, args });
                }
                _ => self.say(News::Failed(name, "no-answer".into())),
            },
            Cmd::Line(t, b) if t == self.turn => self.hear(&b),
            Cmd::Gone(t) if t == self.turn && self.live.is_some() => self.fell(),
            Cmd::Line(..) | Cmd::Gone(_) => {}
        }
    }
    fn want(&mut self, on: Vec<String>) {
        let was = std::mem::replace(&mut self.on, on);
        if self.on.is_empty() {
            self.again = None;
            self.falls.forget();
            self.end(true);
            return self.say(News::Mate(Mate::Off));
        }
        if self.live.is_none() {
            return self.open();
        }
        if !self.live.as_ref().is_some_and(|l| l.welcome) {
            // The greeting will say it.
            return;
        }
        let on = self.on.clone();
        for name in was.iter().filter(|n| !on.contains(n)) {
            self.send(&ToNode::Disable { name: name.clone() });
        }
        for name in on.into_iter().filter(|n| !was.contains(n)) {
            self.send(&ToNode::Enable { name });
        }
    }
    fn open(&mut self) {
        self.again = None;
        if self.live.is_some() || self.on.is_empty() {
            return;
        }
        self.say(News::Mate(Mate::Starting));
        let dir = std::env::current_exe().unwrap_or_default().with_file_name("companion");
        match node().ok_or(Fail::NoNode).and_then(|n| Companion::start(&n, &dir, self.folder.as_deref())) {
            Ok(c) => {
                self.turn += 1;
                let (pipe, tx, turn, since) = (c.pipe.clone(), self.tx.clone(), self.turn, self.since);
                thread("companion-read", move || {
                    let (mut lines, mut b) = (Lines::default(), [0; 8192]);
                    while let Some(n) = pipe.read(&mut b) {
                        let Ok(all) = lines.push(since.elapsed().as_secs(), &b[..n]) else { break };
                        for l in all {
                            let _ = tx.send(Cmd::Line(turn, l));
                        }
                    }
                    let _ = tx.send(Cmd::Gone(turn));
                });
                self.live = Some(Live { c, welcome: false, waits: HashMap::from([(0, (Instant::now() + PATIENCE, None))]), next: 0 });
            }
            // Trying again does not help against these.
            Err(Fail::NoNode) => self.say(News::Mate(Mate::NoNode)),
            Err(Fail::OldNode) => self.say(News::Mate(Mate::OldNode)),
            Err(Fail::NoFiles) => self.say(News::Mate(Mate::NoFiles)),
            Err(Fail::Other) => self.fell(),
        }
    }
    /// It is gone, or no use any more.
    fn fell(&mut self) {
        self.end(false);
        let wait = self.falls.next(self.since.elapsed().as_secs());
        self.again = wait.map(|s| Instant::now() + Duration::from_secs(s));
        self.say(News::Mate(if wait.is_some() { Mate::Lost } else { Mate::GaveUp }));
    }
    fn end(&mut self, nicely: bool) {
        if let Some(mut l) = self.live.take() {
            if nicely && l.c.pipe.write(&format(&ToNode::Bye)) {
                l.c.over(2000);
            }
        }
    }
    fn send(&mut self, m: &ToNode) {
        if self.live.as_ref().is_some_and(|l| !l.c.pipe.write(&format(m))) {
            self.fell();
        }
    }
    /// Something was not answered in time.
    fn late(&mut self) {
        let now = Instant::now();
        if self.again.is_some_and(|t| t <= now) {
            return self.open();
        }
        let Some(l) = &mut self.live else { return };
        let over: Vec<_> = l.waits.iter().filter(|w| w.1 .0 <= now).map(|w| *w.0).collect();
        for id in over {
            let Some(l) = &mut self.live else { return };
            match l.waits.remove(&id).and_then(|w| w.1) {
                // An action: maybe only that one takes long. Is anybody there?
                Some(name) => {
                    l.next += 1;
                    let id = l.next;
                    l.waits.insert(id, (now + PATIENCE, None));
                    self.say(News::Failed(name, "no-answer".into()));
                    self.send(&ToNode::Ping { id });
                }
                None => return self.fell(),
            }
        }
    }
    fn hear(&mut self, line: &[u8]) {
        let Some(l) = &mut self.live else { return };
        let m = parse(line);
        if !l.welcome {
            match m {
                Some(FromNode::Hello { key }) if key == l.c.key => {
                    l.welcome = true;
                    l.waits.remove(&0);
                    let on = self.on.clone();
                    self.send(&ToNode::Welcome { on });
                    if self.live.is_some() {
                        self.say(News::Mate(Mate::On));
                    }
                }
                Some(_) => self.fell(),
                None => {
                    self.end(false);
                    self.say(News::Mate(Mate::Mismatch));
                }
            }
            return;
        }
        let ours = |n: &String| self.on.contains(n);
        match m {
            Some(FromNode::State { name, state, code }) if ours(&name) || state == Phase::Off => self.say(News::Part(name, state, code)),
            Some(FromNode::Data { name, data }) if ours(&name) => self.say(News::Data(name, data)),
            Some(FromNode::Result { id, ok, code }) => {
                if let Some(name) = l.waits.remove(&id).and_then(|w| w.1).filter(|_| !ok) {
                    self.say(News::Failed(name, code.unwrap_or_default()));
                }
            }
            Some(FromNode::Pong { id }) => {
                l.waits.remove(&id);
            }
            Some(FromNode::SecretGet { id, name, key }) if ours(&name) => {
                let value = secrets().get(&format!("{name}/{key}")).and_then(|s| secret::open(s).ok());
                self.send(&ToNode::Secret { id, value });
            }
            Some(FromNode::SecretSet { name, key, value }) if ours(&name) => {
                let mut all = secrets();
                let id = format!("{name}/{key}");
                let few = all.contains_key(&id) || all.keys().filter(|k| k.starts_with(&format!("{name}/"))).count() < 16;
                if let Some(s) = secret::seal(&value).ok().filter(|_| few) {
                    all.insert(id, s);
                    keep(&all);
                }
            }
            Some(FromNode::SecretDelete { name, key }) if ours(&name) => {
                let mut all = secrets();
                if all.remove(&format!("{name}/{key}")).is_some() {
                    keep(&all);
                }
            }
            _ => {}
        }
    }
}

/// `integration/key` and the value as `secret::seal` writes it.
type Secrets = BTreeMap<String, String>;
fn file() -> PathBuf {
    data_dir().join("secrets.json")
}
fn secrets() -> Secrets {
    load(&file())
}
fn keep(all: &Secrets) {
    let _ = serde_json::to_vec(all).map(|b| write_atomic(&file(), &b));
}

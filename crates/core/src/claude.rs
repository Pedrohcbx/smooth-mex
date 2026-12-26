//! Claude Code can start a program when it is done or needs the user: its hooks. Here is what goes into its
//! settings for that, what comes out again, and the few words the started program passes on.
use crate::agents::Phase;
use crate::config::Agents;
use serde_json::{json, Map, Value};

/// Marks our hooks among those of others.
pub const FLAG: &str = "--claude-hook";

/// Event, what it has to be about, and what it means.
const HOOKS: [(&str, &str, Phase); 5] = [
    ("Notification", "permission_prompt", Phase::Approval),
    ("Notification", "elicitation_dialog|elicitation_url_dialog|agent_needs_input", Phase::Question),
    ("PreToolUse", "AskUserQuestion", Phase::Question),
    ("StopFailure", "", Phase::Failed),
    ("Stop", "", Phase::Done),
];

fn word(p: Phase) -> &'static str {
    match p {
        Phase::Approval => "permission",
        Phase::Question => "question",
        Phase::Failed => "failed",
        _ => "done",
    }
}
/// What the argument after the flag stands for.
pub fn phase(word_: &str) -> Option<Phase> {
    HOOKS.iter().map(|h| h.2).find(|p| word(*p) == word_)
}

fn ours(hook: &Value) -> bool {
    hook["command"].as_str().is_some_and(|c| c.contains(FLAG))
}

/// Which news the settings of Claude Code send here.
pub fn connected(settings: &Map<String, Value>) -> Agents {
    let has = |event: &str| {
        let groups = settings.get("hooks").and_then(|h| h.get(event)).and_then(Value::as_array);
        groups.into_iter().flatten().filter_map(|g| g["hooks"].as_array()).flatten().any(ours)
    };
    if has("Stop") {
        Agents::All
    } else if HOOKS.iter().any(|h| has(h.0)) {
        Agents::Needed
    } else {
        Agents::Off
    }
}

/// Take our hooks out, and leave everything else as it is.
fn disconnect(settings: &mut Map<String, Value>) {
    let Some(events) = settings.get_mut("hooks").and_then(Value::as_object_mut) else { return };
    let mut touched = false;
    events.retain(|_, groups| {
        let Some(groups) = groups.as_array_mut() else { return true };
        let mut here = false;
        groups.retain_mut(|g| {
            let Some(hooks) = g.get_mut("hooks").and_then(Value::as_array_mut) else { return true };
            let before = hooks.len();
            hooks.retain(|h| !ours(h));
            let gone = hooks.len() < before;
            here |= gone;
            !gone || !hooks.is_empty()
        });
        touched |= here;
        !here || !groups.is_empty()
    });
    if touched && events.is_empty() {
        settings.shift_remove("hooks");
    }
}

/// Make Claude Code start `program` for the news that are wanted, and for no others. `false`: there is something
/// in the settings that this does not understand, and nothing was changed.
#[must_use]
pub fn connect(settings: &mut Map<String, Value>, program: &str, wanted: Agents) -> bool {
    let mut new = settings.clone();
    disconnect(&mut new);
    for (event, about, phase) in HOOKS.into_iter().filter(|h| h.2.wanted(wanted)) {
        let Some(events) = new.entry("hooks").or_insert_with(|| json!({})).as_object_mut() else { return false };
        let Some(groups) = events.entry(event).or_insert_with(|| json!([])).as_array_mut() else { return false };
        // Claude Code does not wait for it, and goes on whatever becomes of it.
        let mut hook = json!({ "type": "command", "command": format!("{program} {FLAG} {}", word(phase)), "async": true, "timeout": 10, "onFailure": "continue" });
        if program.starts_with('&') {
            hook["shell"] = "powershell".into();
        }
        groups.push(if about.is_empty() { json!({ "hooks": [hook] }) } else { json!({ "matcher": about, "hooks": [hook] }) });
    }
    *settings = new;
    true
}

/// How to write a program so that the shell of a hook starts it: usually Git Bash, else PowerShell.
pub fn program(path: &str) -> String {
    let path = path.replace('\\', "/");
    // PowerShell would only print something in quotes, and Git Bash does not know its way around that.
    if path.contains([' ', '\'', '(', ')', '&', '$']) {
        format!("& '{}'", path.replace('\'', "''"))
    } else {
        path
    }
}

/// What the program a hook has started tells the running one. Nothing of the conversation is in it.
#[derive(Clone, Debug, PartialEq)]
pub struct Told {
    pub phase: Phase,
    /// The processes Claude Code runs in, the closest first. One of them has the window.
    pub inside: Vec<u32>,
    /// The name of the folder it works in.
    pub project: String,
}
impl Told {
    pub fn text(&self) -> String {
        let inside: Vec<_> = self.inside.iter().map(u32::to_string).collect();
        format!("{}\n{}\n{}", word(self.phase), inside.join(" "), self.project)
    }
    /// Any program could send this, so anything may be in it.
    pub fn read(text: &str) -> Option<Told> {
        let mut parts = text.splitn(3, '\n');
        let phase = phase(parts.next()?)?;
        let inside = parts.next()?.split(' ').filter_map(|n| n.parse().ok()).take(32).collect();
        let project = parts.next()?.chars().filter(|c| !c.is_control()).take(80).collect::<String>().trim().to_string();
        Some(Told { phase, inside, project })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn map(s: &str) -> Map<String, Value> {
        serde_json::from_str(s).unwrap()
    }
    const EXE: &str = "C:/Users/x/smooth.exe";
    #[test]
    fn hooks_come_and_go_without_a_trace() {
        for before in [
            "{}",
            r#"{"model":"opus","hooks":{}}"#,
            r#"{"hooks":{"Stop":[{"hooks":[{"type":"command","command":"beep"}]}]},"theme":"dark"}"#,
            r#"{"hooks":{"Notification":[{"matcher":"","hooks":[]}],"Other":"odd"}}"#,
        ] {
            let mut m = map(before);
            for wanted in [Agents::All, Agents::Needed, Agents::All] {
                assert!(connect(&mut m, EXE, wanted));
                assert_eq!(connected(&m), wanted);
            }
            let once = m.clone();
            assert!(connect(&mut m, EXE, Agents::All));
            assert_eq!(m, once, "twice is once");
            assert!(connect(&mut m, EXE, Agents::Off));
            assert_eq!(connected(&m), Agents::Off);
            let was = map(before);
            if was.get("hooks").is_none_or(|h| h != &json!({})) {
                assert_eq!(serde_json::to_string(&m).unwrap(), serde_json::to_string(&was).unwrap());
            }
        }
    }
    #[test]
    fn hooks_of_others_stay_in_a_shared_group() {
        let mut m = map(&format!(r#"{{"hooks":{{"Stop":[{{"hooks":[{{"command":"beep"}},{{"command":"old.exe {FLAG} done"}}]}}]}}}}"#));
        assert!(connect(&mut m, EXE, Agents::Off));
        assert_eq!(m, map(r#"{"hooks":{"Stop":[{"hooks":[{"command":"beep"}]}]}}"#));
    }
    #[test]
    fn what_it_does_not_understand_is_left_alone() {
        for odd in [r#"{"hooks":[]}"#, r#"{"hooks":{"Stop":{"a":1}}}"#, r#"{"hooks":"x"}"#] {
            let mut m = map(odd);
            assert!(!connect(&mut m, EXE, Agents::All), "{odd}");
            assert_eq!(m, map(odd));
            assert_eq!(connected(&m), Agents::Off);
        }
    }
    #[test]
    fn only_what_is_wanted_starts_a_program() {
        let mut m = map("{}");
        assert!(connect(&mut m, EXE, Agents::Needed));
        assert!(m["hooks"].get("Stop").is_none());
        let h = &m["hooks"]["Notification"][0];
        assert_eq!((&h["matcher"], &h["hooks"][0]["command"]), (&json!("permission_prompt"), &json!("C:/Users/x/smooth.exe --claude-hook permission")));
        assert_eq!((&h["hooks"][0]["async"], h["hooks"][0].get("shell")), (&json!(true), None));
    }
    #[test]
    fn a_path_with_spaces_needs_powershell() {
        assert_eq!(program(r"C:\a\smooth.exe"), "C:/a/smooth.exe");
        assert_eq!(program(r"C:\It's me\smooth.exe"), "& 'C:/It''s me/smooth.exe'");
        let mut m = map("{}");
        assert!(connect(&mut m, &program(r"C:\a b\smooth.exe"), Agents::All));
        assert_eq!(m["hooks"]["Stop"][0]["hooks"][0]["shell"], "powershell");
    }
    #[test]
    fn words_arrive_as_they_were_sent() {
        for (_, _, phase) in HOOKS {
            let t = Told { phase, inside: vec![12, 7], project: "smooth mex".into() };
            assert_eq!(Told::read(&t.text()), Some(t));
        }
        assert_eq!(Told::read("done\n\n\u{7}a\nb").unwrap(), Told { phase: Phase::Done, inside: vec![], project: "ab".into() });
        for odd in ["", "done", "done\n1", "idle\n1\nx", "x\n1\nx"] {
            assert_eq!(Told::read(odd), None, "{odd}");
        }
    }
}

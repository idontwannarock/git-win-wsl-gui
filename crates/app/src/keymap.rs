use gitcore::trace;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Region {
    Window,
    BranchList,
    HistoryList,
    FilesList,
    StagedList,
    UnstagedList,
}

struct Row {
    name: &'static str,
    key: &'static str,
    regions: &'static [Region],
}

const ALL_LISTS: &[Region] = &[
    Region::BranchList,
    Region::HistoryList,
    Region::FilesList,
    Region::StagedList,
    Region::UnstagedList,
];
const CHANGE_LISTS: &[Region] = &[Region::StagedList, Region::UnstagedList];

const TABLE: &[Row] = &[
    Row { name: "focus.next", key: "tab", regions: &[Region::Window] },
    Row { name: "focus.previous", key: "shift-tab", regions: &[Region::Window] },
    Row { name: "list.previous", key: "up", regions: ALL_LISTS },
    Row { name: "list.next", key: "down", regions: ALL_LISTS },
    Row { name: "branch.checkout", key: "enter", regions: &[Region::BranchList] },
    Row { name: "branch.delete", key: "delete", regions: &[Region::BranchList] },
    Row { name: "branch.rename", key: "f2", regions: &[Region::BranchList] },
    Row { name: "branch.create", key: "insert", regions: &[Region::BranchList] },
    Row { name: "working.toggle", key: "space", regions: CHANGE_LISTS },
    Row { name: "working.discard", key: "delete", regions: &[Region::UnstagedList] },
];

const MODIFIERS: [&str; 3] = ["ctrl", "alt", "shift"];
const NAMED_KEYS: &[&str] = &[
    "up", "down", "left", "right", "enter", "space", "tab", "delete", "insert", "home", "end",
    "pageup", "pagedown", "escape", "backspace", "f1", "f2", "f3", "f4", "f5", "f6", "f7", "f8",
    "f9", "f10", "f11", "f12",
];

#[derive(Clone, Debug)]
pub struct Binding {
    pub name: &'static str,
    pub key: Option<String>,
    pub regions: &'static [Region],
}

pub struct Keymap {
    pub enabled: bool,
    pub bindings: Vec<Binding>,
    pub problems: Vec<String>,
}

fn is_key_name(part: &str) -> bool {
    let mut chars = part.chars();
    let single = matches!((chars.next(), chars.next()), (Some(c), None) if c.is_ascii_lowercase() || c.is_ascii_digit());
    single || NAMED_KEYS.contains(&part)
}

fn normalized(text: &str) -> Option<String> {
    let lower = text.trim().to_ascii_lowercase();
    let mut parts: Vec<&str> = lower.split('-').collect();
    let key = parts.pop().filter(|key| is_key_name(key))?;
    let mut modifiers = Vec::new();
    for part in parts {
        let index = MODIFIERS.iter().position(|modifier| *modifier == part)?;
        if modifiers.contains(&index) {
            return None;
        }
        modifiers.push(index);
    }
    modifiers.sort_unstable();
    let mut sorted: Vec<&str> = modifiers.into_iter().map(|index| MODIFIERS[index]).collect();
    sorted.push(key);
    Some(sorted.join("-"))
}

fn shares_group(first: &[Region], second: &[Region]) -> bool {
    first.contains(&Region::Window)
        || second.contains(&Region::Window)
        || first.iter().any(|region| second.contains(region))
}

fn clashing(bindings: &[Binding]) -> Vec<(usize, usize)> {
    let mut pairs = Vec::new();
    for (first, one) in bindings.iter().enumerate() {
        for (second, other) in bindings.iter().enumerate().skip(first + 1) {
            if one.key.is_some() && one.key == other.key && shares_group(one.regions, other.regions) {
                pairs.push((first, second));
            }
        }
    }
    pairs
}

impl Keymap {
    fn revert_clashes(&mut self, changed: &mut Vec<usize>) {
        loop {
            let mut reverting: Vec<usize> = clashing(&self.bindings)
                .into_iter()
                .flat_map(|(first, second)| [first, second])
                .filter(|index| changed.contains(index))
                .collect();
            reverting.sort_unstable();
            reverting.dedup();
            if reverting.is_empty() {
                return;
            }
            for index in reverting {
                let binding = &mut self.bindings[index];
                let key = binding.key.take().unwrap_or_default();
                self.problems.push(format!(
                    "{} = {key} clashes with another action; the default key {} stays",
                    binding.name, TABLE[index].key
                ));
                binding.key = Some(TABLE[index].key.to_owned());
                changed.retain(|other| *other != index);
            }
        }
    }
}

pub fn decode(text: &str) -> Keymap {
    let mut keymap = Keymap {
        enabled: true,
        bindings: TABLE
            .iter()
            .map(|row| Binding { name: row.name, key: Some(row.key.to_owned()), regions: row.regions })
            .collect(),
        problems: Vec::new(),
    };
    let mut changed = Vec::new();
    for line in text.trim_start_matches('\u{feff}').lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((name, value)) = line.split_once('=') else {
            keymap.problems.push(format!("line \"{line}\" has no \"=\""));
            continue;
        };
        let (name, value) = (name.trim(), value.trim());
        if name == "enabled" {
            match value {
                "true" => keymap.enabled = true,
                "false" => keymap.enabled = false,
                _ => keymap.problems.push(format!("enabled = {value}: use true or false")),
            }
            continue;
        }
        let Some(index) = keymap.bindings.iter().position(|binding| binding.name == name) else {
            keymap.problems.push(format!("unknown action {name}"));
            continue;
        };
        let key = if value == "none" {
            None
        } else if let Some(key) = normalized(value) {
            Some(key)
        } else {
            keymap.problems.push(format!("{name} = {value}: unknown key"));
            continue;
        };
        keymap.bindings[index].key = key;
        if !changed.contains(&index) {
            changed.push(index);
        }
    }
    keymap.revert_clashes(&mut changed);
    keymap
}

pub fn decode_bytes(bytes: &[u8]) -> Keymap {
    match std::str::from_utf8(bytes) {
        Ok(text) => decode(text),
        Err(error) => {
            let mut keymap = decode("");
            keymap
                .problems
                .push(format!("keymap.txt is not valid UTF-8 ({error}); the default keymap is used"));
            keymap
        }
    }
}

fn file_path() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")?;
    Some(PathBuf::from(base).join("git-win-wsl-gui").join("keymap.txt"))
}

pub fn load() -> Keymap {
    let Some(path) = file_path() else {
        return decode("");
    };
    match std::fs::read(path) {
        Ok(bytes) => decode_bytes(&bytes),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => decode(""),
        Err(error) => {
            let mut keymap = decode("");
            keymap.problems.push(format!("cannot read keymap.txt: {error}; the default keymap is used"));
            keymap
        }
    }
}

pub fn record(keymap: &Keymap) {
    trace::record(|| {
        format!("keymap: {} actions, keys {}", keymap.bindings.len(), if keymap.enabled { "on" } else { "off" })
    });
    for problem in &keymap.problems {
        trace::record(|| format!("keymap: {problem}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(keymap: &Keymap, name: &str) -> Option<String> {
        keymap.bindings.iter().find(|binding| binding.name == name).and_then(|binding| binding.key.clone())
    }

    fn mentions(keymap: &Keymap, word: &str) -> bool {
        keymap.problems.iter().any(|problem| problem.contains(word))
    }

    #[test]
    fn no_file_text_gives_the_default_keymap() {
        let keymap = decode("");

        assert!(keymap.enabled);
        assert!(keymap.problems.is_empty());
        assert_eq!(key(&keymap, "branch.rename").as_deref(), Some("f2"));
        assert_eq!(key(&keymap, "focus.next").as_deref(), Some("tab"));
        assert_eq!(key(&keymap, "working.discard").as_deref(), Some("delete"));
    }

    #[test]
    fn the_default_keys_do_not_clash_and_are_already_normal() {
        let keymap = decode("");

        assert!(clashing(&keymap.bindings).is_empty());
        for binding in &keymap.bindings {
            let key = binding.key.as_deref().unwrap();
            assert_eq!(normalized(key).as_deref(), Some(key), "{}", binding.name);
        }
    }

    #[test]
    fn a_line_changes_the_key_of_an_action() {
        let keymap = decode("branch.rename = f3");

        assert_eq!(key(&keymap, "branch.rename").as_deref(), Some("f3"));
        assert_eq!(key(&keymap, "branch.checkout").as_deref(), Some("enter"));
        assert!(keymap.problems.is_empty());
    }

    #[test]
    fn none_removes_the_key_of_an_action() {
        let keymap = decode("working.discard = none");

        assert_eq!(key(&keymap, "working.discard"), None);
        assert_eq!(key(&keymap, "branch.delete").as_deref(), Some("delete"));
        assert!(keymap.problems.is_empty());
    }

    #[test]
    fn enabled_takes_only_true_or_false() {
        assert!(!decode("enabled = false").enabled);
        assert!(decode("enabled = true").enabled);

        let keymap = decode("enabled = flase");
        assert!(keymap.enabled);
        assert!(mentions(&keymap, "flase"));

        let keymap = decode("enabled = False");
        assert!(keymap.enabled);
        assert_eq!(keymap.problems.len(), 1);
    }

    #[test]
    fn a_leading_bom_is_ignored() {
        assert!(!decode("\u{feff}enabled = false").enabled);
        assert!(!decode_bytes("\u{feff}enabled = false".as_bytes()).enabled);
    }

    #[test]
    fn a_file_that_is_not_utf8_gives_the_default_keymap_and_a_problem() {
        let keymap = decode_bytes(&[0xff, 0xfe, b'e', 0, b'n', 0]);

        assert!(keymap.enabled);
        assert_eq!(key(&keymap, "branch.rename").as_deref(), Some("f2"));
        assert!(mentions(&keymap, "UTF-8"));
    }

    #[test]
    fn blank_lines_and_comment_lines_are_skipped() {
        let keymap = decode("# my keys\n\n  \nbranch.rename = f3\n");

        assert_eq!(key(&keymap, "branch.rename").as_deref(), Some("f3"));
        assert!(keymap.problems.is_empty());
    }

    #[test]
    fn a_line_without_an_equal_sign_is_a_problem() {
        let keymap = decode("garbage");

        assert_eq!(keymap.problems.len(), 1);
        assert!(mentions(&keymap, "garbage"));
    }

    #[test]
    fn an_unknown_action_is_ignored_and_named_in_the_problem() {
        let keymap = decode("branch.fly = f5");

        assert!(mentions(&keymap, "branch.fly"));
        assert_eq!(key(&keymap, "branch.rename").as_deref(), Some("f2"));
        assert!(keymap.enabled);
    }

    #[test]
    fn an_unknown_key_keeps_the_default_key() {
        let keymap = decode("branch.rename = entr");

        assert_eq!(key(&keymap, "branch.rename").as_deref(), Some("f2"));
        assert!(mentions(&keymap, "entr"));
    }

    #[test]
    fn a_modifier_alone_or_a_key_sequence_is_an_unknown_key() {
        for text in ["ctrl", "ctrl-", "g g", "ctrl-ctrl-x", "-x", ""] {
            let keymap = decode(&format!("branch.rename = {text}"));
            assert_eq!(key(&keymap, "branch.rename").as_deref(), Some("f2"), "{text:?}");
            assert_eq!(keymap.problems.len(), 1, "{text:?}");
        }
    }

    #[test]
    fn a_key_is_lowercased_and_its_modifiers_are_sorted() {
        assert_eq!(normalized("Shift-Ctrl-X").as_deref(), Some("ctrl-shift-x"));
        assert_eq!(normalized("alt-shift-ctrl-f5").as_deref(), Some("ctrl-alt-shift-f5"));
        assert_eq!(normalized("F2").as_deref(), Some("f2"));
        assert_eq!(normalized("nope"), None);

        let keymap = decode("branch.rename = Shift-Ctrl-X");
        assert_eq!(key(&keymap, "branch.rename").as_deref(), Some("ctrl-shift-x"));
    }

    #[test]
    fn two_lines_with_one_key_in_two_spellings_are_both_ignored() {
        let keymap = decode("branch.create = ctrl-shift-x\nbranch.rename = shift-ctrl-x");

        assert_eq!(key(&keymap, "branch.create").as_deref(), Some("insert"));
        assert_eq!(key(&keymap, "branch.rename").as_deref(), Some("f2"));
        assert!(mentions(&keymap, "ctrl-shift-x"));
    }

    #[test]
    fn two_keys_can_be_swapped_in_either_order_of_the_lines() {
        for text in [
            "branch.checkout = f2\nbranch.rename = enter",
            "branch.rename = enter\nbranch.checkout = f2",
        ] {
            let keymap = decode(text);

            assert_eq!(key(&keymap, "branch.checkout").as_deref(), Some("f2"), "{text}");
            assert_eq!(key(&keymap, "branch.rename").as_deref(), Some("enter"), "{text}");
            assert!(keymap.problems.is_empty(), "{text}");
        }
    }

    #[test]
    fn a_key_that_another_action_keeps_in_the_same_region_is_ignored() {
        let keymap = decode("branch.checkout = f2");

        assert_eq!(key(&keymap, "branch.checkout").as_deref(), Some("enter"));
        assert_eq!(key(&keymap, "branch.rename").as_deref(), Some("f2"));
        assert!(mentions(&keymap, "f2"));
    }

    #[test]
    fn a_region_key_against_a_window_key_is_ignored() {
        let keymap = decode("branch.checkout = tab");

        assert_eq!(key(&keymap, "branch.checkout").as_deref(), Some("enter"));
        assert_eq!(key(&keymap, "focus.next").as_deref(), Some("tab"));
        assert!(mentions(&keymap, "tab"));
    }

    #[test]
    fn one_key_may_serve_actions_of_different_regions() {
        let keymap = decode("working.toggle = f7\nbranch.checkout = f7");

        assert_eq!(key(&keymap, "working.toggle").as_deref(), Some("f7"));
        assert_eq!(key(&keymap, "branch.checkout").as_deref(), Some("f7"));
        assert!(keymap.problems.is_empty());
    }

    #[test]
    fn a_reverted_line_does_not_leave_a_clash_behind() {
        let keymap = decode("branch.rename = f3\nbranch.checkout = f3\nbranch.delete = f2");

        assert!(clashing(&keymap.bindings).is_empty());
        assert_eq!(key(&keymap, "branch.rename").as_deref(), Some("f2"));
    }
}

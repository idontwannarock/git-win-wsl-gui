use gitcore::trace;
use gpui::{Action, App, Global, KeyBinding, KeyBindingContextPredicate, Keystroke, NoAction, actions};
use std::path::{Path, PathBuf};
use std::rc::Rc;

actions!(
    keymap,
    [
        FocusNext,
        FocusPrevious,
        ListPrevious,
        ListNext,
        BranchCheckout,
        BranchDelete,
        BranchRename,
        BranchMerge,
        BranchCreate,
        BranchCreateHere,
        WorkingToggle,
        WorkingDiscard,
        WorkingDiscardAll,
        WorkingRemoveUntracked,
        WorkingDiscardHunk,
        WorkingDiscardLines,
        TabNext,
        TabPrevious,
        TabClose,
        TabOpen,
        SettingsOpen,
    ]
);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Region {
    Window,
    BranchList,
    HistoryList,
    FilesList,
    StagedList,
    UnstagedList,
    ChangesDiff,
}

impl Region {
    pub fn context(self) -> &'static str {
        match self {
            Self::Window => "Window",
            Self::BranchList => "BranchList",
            Self::HistoryList => "HistoryList",
            Self::FilesList => "FilesList",
            Self::StagedList => "StagedList",
            Self::UnstagedList => "UnstagedList",
            Self::ChangesDiff => "ChangesDiff",
        }
    }
}

pub struct Row {
    pub name: &'static str,
    pub action: fn() -> Box<dyn Action>,
    pub key: Option<&'static str>,
    pub regions: &'static [Region],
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
    Row { name: "focus.next", action: || Box::new(FocusNext), key: Some("tab"), regions: &[Region::Window] },
    Row {
        name: "focus.previous",
        action: || Box::new(FocusPrevious),
        key: Some("shift-tab"),
        regions: &[Region::Window],
    },
    Row { name: "list.previous", action: || Box::new(ListPrevious), key: Some("up"), regions: ALL_LISTS },
    Row { name: "list.next", action: || Box::new(ListNext), key: Some("down"), regions: ALL_LISTS },
    Row {
        name: "branch.checkout",
        action: || Box::new(BranchCheckout),
        key: Some("enter"),
        regions: &[Region::BranchList],
    },
    Row {
        name: "branch.delete",
        action: || Box::new(BranchDelete),
        key: Some("delete"),
        regions: &[Region::BranchList],
    },
    Row {
        name: "branch.rename",
        action: || Box::new(BranchRename),
        key: Some("f2"),
        regions: &[Region::BranchList],
    },
    Row {
        name: "branch.merge",
        action: || Box::new(BranchMerge),
        key: None,
        regions: &[Region::BranchList],
    },
    Row {
        name: "branch.create",
        action: || Box::new(BranchCreate),
        key: None,
        regions: &[Region::BranchList],
    },
    Row {
        name: "branch.create_here",
        action: || Box::new(BranchCreateHere),
        key: None,
        regions: &[Region::BranchList, Region::HistoryList],
    },
    Row { name: "working.toggle", action: || Box::new(WorkingToggle), key: Some("space"), regions: CHANGE_LISTS },
    Row {
        name: "working.discard",
        action: || Box::new(WorkingDiscard),
        key: Some("delete"),
        regions: &[Region::UnstagedList],
    },
    Row {
        name: "working.discard_all",
        action: || Box::new(WorkingDiscardAll),
        key: None,
        regions: &[Region::UnstagedList],
    },
    Row {
        name: "working.remove_untracked",
        action: || Box::new(WorkingRemoveUntracked),
        key: None,
        regions: &[Region::UnstagedList],
    },
    Row {
        name: "working.discard_hunk",
        action: || Box::new(WorkingDiscardHunk),
        key: None,
        regions: &[Region::ChangesDiff],
    },
    Row {
        name: "working.discard_lines",
        action: || Box::new(WorkingDiscardLines),
        key: None,
        regions: &[Region::ChangesDiff],
    },
    Row { name: "tab.next", action: || Box::new(TabNext), key: Some("ctrl-tab"), regions: &[Region::Window] },
    Row {
        name: "tab.previous",
        action: || Box::new(TabPrevious),
        key: Some("ctrl-shift-tab"),
        regions: &[Region::Window],
    },
    Row { name: "tab.close", action: || Box::new(TabClose), key: Some("ctrl-w"), regions: &[Region::Window] },
    Row { name: "tab.open", action: || Box::new(TabOpen), key: Some("ctrl-t"), regions: &[Region::Window] },
    Row {
        name: "settings.open",
        action: || Box::new(SettingsOpen),
        key: Some("ctrl-,"),
        regions: &[Region::Window],
    },
];

const MODIFIERS: [&str; 3] = ["ctrl", "alt", "shift"];
const NAMED_KEYS: &[&str] = &[
    "up", "down", "left", "right", "enter", "space", "tab", "delete", "insert", "home", "end",
    "pageup", "pagedown", "escape", "backspace", "f1", "f2", "f3", "f4", "f5", "f6", "f7", "f8",
    "f9", "f10", "f11", "f12",
];

#[derive(Clone)]
pub struct Binding {
    pub row: &'static Row,
    pub key: Option<String>,
    edited: bool,
}

#[derive(Clone)]
pub struct Keymap {
    pub enabled: bool,
    pub bindings: Vec<Binding>,
    pub problems: Vec<String>,
}

fn is_key_name(part: &str) -> bool {
    let mut chars = part.chars();
    let single = matches!((chars.next(), chars.next()), (Some(c), None) if c.is_ascii_lowercase() || c.is_ascii_digit() || c == ',');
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

fn overlaps(first: &[Region], second: &[Region]) -> bool {
    first.contains(&Region::Window)
        || second.contains(&Region::Window)
        || first.iter().any(|region| second.contains(region))
}

fn clashing(bindings: &[Binding]) -> Vec<usize> {
    let mut involved = Vec::new();
    for (first, one) in bindings.iter().enumerate() {
        for (second, other) in bindings.iter().enumerate().skip(first + 1) {
            if one.key.is_some() && one.key == other.key && overlaps(one.row.regions, other.row.regions) {
                involved.extend([first, second]);
            }
        }
    }
    involved.sort_unstable();
    involved.dedup();
    involved
}

impl Keymap {
    fn revert_clashes(&mut self) {
        loop {
            let reverting: Vec<usize> = clashing(&self.bindings)
                .into_iter()
                .filter(|index| self.bindings[*index].edited)
                .collect();
            if reverting.is_empty() {
                return;
            }
            for index in reverting {
                let binding = &mut self.bindings[index];
                self.problems.push(format!(
                    "{} = {} clashes with another action; the action goes back to its default: {}",
                    binding.row.name,
                    binding.key.as_deref().unwrap_or_default(),
                    binding.row.key.unwrap_or("none")
                ));
                binding.key = binding.row.key.map(str::to_owned);
                binding.edited = false;
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Refusal {
    Action(&'static str),
    Library(String),
    Unsupported,
}

#[derive(Debug)]
pub enum Failure {
    Refused(Refusal),
    Save(std::io::Error),
}

impl Keymap {
    pub fn set_key(&mut self, name: &str, key: Option<&str>, library: &[LibraryKey]) -> Result<(), Refusal> {
        let index = self
            .bindings
            .iter()
            .position(|binding| binding.row.name == name)
            .expect("the name comes from TABLE");
        let key = match key {
            Some(raw) => Some(normalized(raw).ok_or(Refusal::Unsupported)?),
            None => None,
        };
        if let Some(key) = &key {
            let row = self.bindings[index].row;
            let taken = self.bindings.iter().enumerate().find(|(other, binding)| {
                *other != index && binding.key.as_ref() == Some(key) && overlaps(binding.row.regions, row.regions)
            });
            if let Some((_, owner)) = taken {
                return Err(Refusal::Action(owner.row.name));
            }
            let contexts = library_contexts(library, key);
            if Some(key.as_str()) != row.key && !contexts.is_empty() {
                return Err(Refusal::Library(contexts.join(", ")));
            }
        }
        self.bindings[index].key = key;
        Ok(())
    }
}

fn library_contexts<'a>(library: &'a [LibraryKey], key: &str) -> Vec<&'a str> {
    library.iter().filter(|bound| bound.key == key).map(|bound| bound.context.as_str()).collect()
}

pub fn edit(text: &str, name: &str, value: &str) -> String {
    let (bom, body) = match text.strip_prefix('\u{feff}') {
        Some(body) => ("\u{feff}", body),
        None => ("", text),
    };
    let newline = if body.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = body.split_inclusive('\n').map(str::to_owned).collect();
    let target = lines.iter().rposition(|line| line.split_once('=').is_some_and(|(left, _)| left.trim() == name));
    let line = format!("{name} = {value}");
    match target {
        Some(index) => {
            let current = &lines[index];
            let terminator = current[current.trim_end_matches(['\r', '\n']).len()..].to_owned();
            lines[index] = format!("{line}{terminator}");
        }
        None => {
            if let Some(last) = lines.last_mut()
                && !last.ends_with('\n')
            {
                last.push_str(newline);
            }
            lines.push(format!("{line}{newline}"));
        }
    }
    format!("{bom}{}", lines.concat())
}

fn save(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let temp = path.with_extension("txt.tmp");
    std::fs::write(&temp, text)?;
    std::fs::rename(&temp, path).inspect_err(|_| {
        let _ = std::fs::remove_file(&temp);
    })
}

fn write_line(path: &Path, name: &str, value: &str) -> std::io::Result<()> {
    let text = match std::fs::read(path) {
        Ok(bytes) => String::from_utf8(bytes)
            .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error),
    };
    save(path, &edit(&text, name, value))
}

pub fn change_key(
    keymap: &Keymap,
    path: &Path,
    name: &str,
    key: Option<&str>,
    library: &[LibraryKey],
) -> Result<Keymap, Failure> {
    let mut next = keymap.clone();
    next.set_key(name, key, library).map_err(Failure::Refused)?;
    let value = next.bindings.iter().find(|binding| binding.row.name == name).and_then(|binding| binding.key.clone());
    write_line(path, name, value.as_deref().unwrap_or("none")).map_err(Failure::Save)?;
    Ok(next)
}

pub fn change_enabled(keymap: &Keymap, path: &Path, enabled: bool) -> std::io::Result<Keymap> {
    write_line(path, "enabled", if enabled { "true" } else { "false" })?;
    Ok(Keymap { enabled, ..keymap.clone() })
}

fn decode(text: &str) -> Keymap {
    let mut keymap = Keymap {
        enabled: true,
        bindings: TABLE
            .iter()
            .map(|row| Binding { row, key: row.key.map(str::to_owned), edited: false })
            .collect(),
        problems: Vec::new(),
    };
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
            match value.to_ascii_lowercase().as_str() {
                "true" => keymap.enabled = true,
                "false" => keymap.enabled = false,
                _ => keymap.problems.push(format!("enabled = {value}: use true or false")),
            }
            continue;
        }
        let Some(binding) = keymap.bindings.iter_mut().find(|binding| binding.row.name == name) else {
            keymap.problems.push(format!("unknown action {name}"));
            continue;
        };
        let key = if value.eq_ignore_ascii_case("none") {
            None
        } else if let Some(key) = normalized(value) {
            Some(key)
        } else {
            keymap.problems.push(format!("{name} = {value}: unknown key"));
            continue;
        };
        binding.key = key;
        binding.edited = true;
    }
    keymap.revert_clashes();
    keymap
}

fn defaults_with(problem: String) -> Keymap {
    let mut keymap = decode("");
    keymap.problems.push(problem);
    keymap
}

fn decode_bytes(bytes: &[u8]) -> Keymap {
    match std::str::from_utf8(bytes) {
        Ok(text) => decode(text),
        Err(error) => defaults_with(format!(
            "keymap.txt is not valid UTF-8 ({error}); the default keymap is used"
        )),
    }
}

pub fn file_path() -> Option<PathBuf> {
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
        Err(error) => defaults_with(format!("cannot read keymap.txt: {error}; the default keymap is used")),
    }
}

fn key_binding(row: &Row, key: &str, region: Region, cx: &App) -> Result<KeyBinding, String> {
    let context = match region {
        Region::Window => None,
        _ => Some(Rc::new(
            KeyBindingContextPredicate::parse(region.context()).map_err(|error| error.to_string())?,
        )),
    };
    KeyBinding::load(key, (row.action)(), context, false, None, cx).map_err(|error| error.to_string())
}

const ROOT_FOCUS: [&str; 2] = ["tab", "shift-tab"];
const DIFF_NAVIGATION: [&str; 10] =
    ["up", "down", "left", "right", "pageup", "pagedown", "home", "end", "shift-up", "shift-down"];

fn unbound(context: &str, keys: &[&'static str]) -> Vec<KeyBinding> {
    keys.iter().map(|key| KeyBinding::new(key, NoAction, Some(context))).collect()
}

fn library_unbindings(keymap_enabled: bool) -> Vec<KeyBinding> {
    let mut bindings = unbound("Root", &ROOT_FOCUS);
    if !keymap_enabled {
        bindings.extend(unbound("Diff", &DIFF_NAVIGATION));
    }
    bindings
}

const MENU_CONTEXT: &str = "PopupMenu";

fn swallowed_by_menu(keymap: &Keymap, menu_keys: &[String]) -> Vec<String> {
    let mut keys: Vec<String> = keymap
        .bindings
        .iter()
        .filter_map(|binding| binding.key.clone())
        .filter(|key| !menu_keys.contains(key))
        .collect();
    keys.sort_unstable();
    keys.dedup();
    keys
}

fn menu_unbindings(keymap: &Keymap, menu_keys: &[String], cx: &App) -> Vec<KeyBinding> {
    let context = Rc::new(KeyBindingContextPredicate::parse(MENU_CONTEXT).expect("the menu context parses"));
    swallowed_by_menu(keymap, menu_keys)
        .iter()
        .filter_map(|key| {
            KeyBinding::load(key, Box::new(NoAction), Some(context.clone()), false, None, cx).ok()
        })
        .collect()
}

fn menu_keys(cx: &App) -> Vec<String> {
    library_keys(cx).into_iter().filter(|bound| bound.context == MENU_CONTEXT).map(|bound| bound.key).collect()
}

pub fn key_bindings(keymap: &Keymap, cx: &App) -> Vec<KeyBinding> {
    let mut bindings = library_unbindings(keymap.enabled);
    if !keymap.enabled {
        return bindings;
    }
    for binding in &keymap.bindings {
        let Some(key) = &binding.key else {
            continue;
        };
        for region in binding.row.regions {
            match key_binding(binding.row, key, *region, cx) {
                Ok(bound) => bindings.push(bound),
                Err(reason) => trace::record(|| {
                    format!("keymap: cannot bind {} = {key} in {region:?}: {reason}", binding.row.name)
                }),
            }
        }
    }
    bindings.extend(menu_unbindings(keymap, &menu_keys(cx), cx));
    bindings
}

fn same_place(first: &KeyBinding, second: &KeyBinding) -> bool {
    first.keystrokes() == second.keystrokes()
        && first.predicate().map(|predicate| predicate.to_string())
            == second.predicate().map(|predicate| predicate.to_string())
}

fn is_menu_context(binding: &KeyBinding) -> bool {
    binding.predicate().is_some_and(|predicate| predicate.to_string() == MENU_CONTEXT)
}

fn kept_library<'a>(bindings: impl Iterator<Item = &'a KeyBinding>) -> Vec<KeyBinding> {
    let actions: Vec<Box<dyn Action>> = TABLE.iter().map(|row| (row.action)()).collect();
    let unbindings = library_unbindings(false);
    let is_ours = |binding: &KeyBinding| {
        actions.iter().any(|action| action.partial_eq(binding.action()))
            || (binding.action().partial_eq(&NoAction)
                && (unbindings.iter().any(|unbinding| same_place(unbinding, binding))
                    || is_menu_context(binding)))
    };
    bindings.filter(|binding| !is_ours(binding)).cloned().collect()
}

pub fn library_keys(cx: &App) -> Vec<LibraryKey> {
    let keymap = cx.key_bindings();
    let keymap = keymap.borrow();
    kept_library(keymap.bindings()).iter().filter_map(library_key).collect()
}

pub fn rebind(keymap: &Keymap, cx: &mut App) {
    let kept = kept_library(cx.key_bindings().borrow().bindings());
    cx.clear_key_bindings();
    cx.bind_keys(kept);
    let ours = key_bindings(keymap, cx);
    cx.bind_keys(ours);
}

#[derive(Debug, PartialEq)]
pub struct LibraryKey {
    context: String,
    key: String,
}

pub struct Current(pub Keymap);

impl Global for Current {}

pub fn keystroke_text(stroke: &Keystroke) -> Option<String> {
    let modifiers = &stroke.modifiers;
    if modifiers.platform || modifiers.function {
        return None;
    }
    let mut raw = String::new();
    for (pressed, name) in [(modifiers.control, "ctrl-"), (modifiers.alt, "alt-"), (modifiers.shift, "shift-")] {
        if pressed {
            raw.push_str(name);
        }
    }
    raw.push_str(&stroke.key);
    normalized(&raw)
}

fn library_key(binding: &KeyBinding) -> Option<LibraryKey> {
    let [stroke] = binding.keystrokes() else {
        return None;
    };
    if binding.action().partial_eq(&NoAction) {
        return None;
    }
    let key = keystroke_text(stroke.inner())?;
    let context = binding
        .predicate()
        .map_or_else(|| "any context".to_owned(), |predicate| predicate.to_string());
    if context == "Root" && ROOT_FOCUS.contains(&key.as_str()) {
        return None;
    }
    Some(LibraryKey { context, key })
}

fn library_clashes(keymap: &Keymap, library: &[LibraryKey]) -> Vec<String> {
    let mut lines = Vec::new();
    if !keymap.enabled {
        return lines;
    }
    let changed = keymap.bindings.iter().filter(|binding| {
        binding.edited && binding.key.as_deref() != binding.row.key
    });
    for binding in changed {
        let Some(key) = &binding.key else {
            continue;
        };
        let contexts = library_contexts(library, key);
        if !contexts.is_empty() {
            lines.push(format!(
                "keymap: {} = {key} is also bound by a UI library in {}; both may run",
                binding.row.name,
                contexts.join(", ")
            ));
        }
    }
    lines
}

pub fn record_library_clashes(keymap: &Keymap, cx: &App) {
    let library: Vec<_> = cx.key_bindings().borrow().bindings().filter_map(library_key).collect();
    for line in library_clashes(keymap, &library) {
        trace::record(|| line);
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
        keymap.bindings.iter().find(|binding| binding.row.name == name).and_then(|binding| binding.key.clone())
    }

    fn mentions(keymap: &Keymap, word: &str) -> bool {
        keymap.problems.iter().any(|problem| problem.contains(word))
    }

    fn library(context: &str, key: &str) -> LibraryKey {
        LibraryKey { context: context.to_owned(), key: key.to_owned() }
    }

    #[test]
    fn the_settings_action_has_a_window_key() {
        let keymap = decode("");

        assert_eq!(key(&keymap, "settings.open").as_deref(), Some("ctrl-,"));
        let row = TABLE.iter().find(|row| row.name == "settings.open").unwrap();
        assert_eq!(row.regions, [Region::Window]);
        let stroke = gpui::Keystroke::parse("ctrl-,").unwrap();
        assert!(stroke.modifiers.control && stroke.key == ",");
    }

    #[test]
    fn a_pressed_key_becomes_the_text_of_the_keymap_file() {
        let text = |raw: &'static str| keystroke_text(&gpui::Keystroke::parse(raw).unwrap());

        assert_eq!(text("shift-ctrl-d").as_deref(), Some("ctrl-shift-d"));
        assert_eq!(text("escape").as_deref(), Some("escape"));
        assert_eq!(text("ctrl-,").as_deref(), Some("ctrl-,"));
        assert_eq!(text("cmd-c"), None);
        assert_eq!(text("ctrl-/"), None);
    }

    #[test]
    fn a_free_key_is_accepted_in_the_normal_form() {
        let mut keymap = decode("");

        assert_eq!(keymap.set_key("branch.rename", Some("Shift-Ctrl-X"), &[]), Ok(()));
        assert_eq!(key(&keymap, "branch.rename").as_deref(), Some("ctrl-shift-x"));
    }

    #[test]
    fn a_key_that_another_action_has_in_an_overlapping_region_is_refused_with_its_name() {
        let mut keymap = decode("");

        assert_eq!(keymap.set_key("branch.rename", Some("ctrl-w"), &[]), Err(Refusal::Action("tab.close")));
        assert_eq!(keymap.set_key("branch.rename", Some("enter"), &[]), Err(Refusal::Action("branch.checkout")));
        assert_eq!(key(&keymap, "branch.rename").as_deref(), Some("f2"));
    }

    #[test]
    fn a_key_of_another_region_is_free() {
        let mut keymap = decode("");

        assert_eq!(keymap.set_key("working.discard_hunk", Some("f2"), &[]), Ok(()));
    }

    #[test]
    fn the_key_that_a_row_already_has_is_not_a_clash() {
        let mut keymap = decode("");

        assert_eq!(keymap.set_key("tab.close", Some("ctrl-w"), &[]), Ok(()));
    }

    #[test]
    fn a_key_that_a_library_binds_is_refused_unless_it_is_the_default_of_the_row() {
        let mut keymap = decode("");
        let bound = [library("PopupMenu", "f3"), library("PopupMenu", "enter")];

        assert_eq!(
            keymap.set_key("branch.rename", Some("f3"), &bound),
            Err(Refusal::Library("PopupMenu".to_owned()))
        );
        assert_eq!(keymap.set_key("branch.checkout", Some("enter"), &bound), Ok(()));
    }

    #[test]
    fn a_key_that_gpui_cannot_take_is_refused_and_clear_is_always_accepted() {
        let mut keymap = decode("");

        assert_eq!(keymap.set_key("branch.rename", Some("ctrl-/"), &[]), Err(Refusal::Unsupported));
        assert_eq!(keymap.set_key("branch.rename", None, &[]), Ok(()));
        assert_eq!(key(&keymap, "branch.rename"), None);
    }

    #[test]
    fn a_cleared_key_can_be_taken_by_another_action() {
        let mut keymap = decode("branch.rename = none");

        assert_eq!(keymap.set_key("branch.checkout", Some("f2"), &[]), Ok(()));
    }

    #[test]
    fn an_edit_replaces_the_last_line_of_the_action_and_keeps_every_other_line() {
        let text = "# mine\nbranch.rename = f3\nodd line\n\nbranch.rename = f4\nenabled = true\n";

        assert_eq!(
            edit(text, "branch.rename", "f5"),
            "# mine\nbranch.rename = f3\nodd line\n\nbranch.rename = f5\nenabled = true\n"
        );
    }

    #[test]
    fn an_edit_appends_a_line_when_the_action_has_none() {
        assert_eq!(edit("# mine\n", "branch.rename", "f5"), "# mine\nbranch.rename = f5\n");
        assert_eq!(edit("# mine", "branch.rename", "f5"), "# mine\nbranch.rename = f5\n");
        assert_eq!(edit("", "enabled", "false"), "enabled = false\n");
    }

    #[test]
    fn an_edit_keeps_the_bom_and_the_line_ends_of_the_file() {
        assert_eq!(
            edit("\u{feff}branch.rename = f3\r\n# x\r\n", "branch.rename", "none"),
            "\u{feff}branch.rename = none\r\n# x\r\n"
        );
        assert_eq!(edit("# x\r\n", "branch.rename", "f5"), "# x\r\nbranch.rename = f5\r\n");
    }

    #[test]
    fn an_edit_does_not_touch_a_comment_that_names_the_action() {
        assert_eq!(
            edit("# branch.rename = f3\n", "branch.rename", "f5"),
            "# branch.rename = f3\nbranch.rename = f5\n"
        );
    }

    #[test]
    fn what_an_edit_writes_decodes_to_the_same_value() {
        let text = edit(&edit("", "working.discard", "none"), "enabled", "false");
        let keymap = decode(&text);

        assert_eq!(key(&keymap, "working.discard"), None);
        assert!(!keymap.enabled);
        assert!(keymap.problems.is_empty());
    }

    #[test]
    fn a_change_is_written_and_then_applied() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("keymap.txt");
        std::fs::write(&path, "# mine\n").unwrap();
        let keymap = decode("# mine\n");

        let changed = change_key(&keymap, &path, "branch.rename", Some("f3"), &[]).unwrap();

        assert_eq!(key(&changed, "branch.rename").as_deref(), Some("f3"));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "# mine\nbranch.rename = f3\n");
    }

    #[test]
    fn a_change_creates_the_folder_and_the_file() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("deeper").join("keymap.txt");
        let keymap = decode("");

        change_key(&keymap, &path, "working.discard", None, &[]).unwrap();

        assert_eq!(std::fs::read_to_string(&path).unwrap(), "working.discard = none\n");
        assert!(!path.with_extension("txt.tmp").exists());
    }

    #[test]
    fn a_refused_change_writes_nothing_and_applies_nothing() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("keymap.txt");
        let keymap = decode("");

        let result = change_key(&keymap, &path, "branch.rename", Some("ctrl-w"), &[]);

        assert!(matches!(result, Err(Failure::Refused(Refusal::Action("tab.close")))));
        assert!(!path.exists());
    }

    #[test]
    fn a_change_that_cannot_be_saved_applies_nothing() {
        let folder = tempfile::tempdir().unwrap();
        let blocker = folder.path().join("blocker");
        std::fs::write(&blocker, "a file, not a folder").unwrap();
        let path = blocker.join("keymap.txt");
        let keymap = decode("");

        let result = change_key(&keymap, &path, "branch.rename", Some("f3"), &[]);

        assert!(matches!(result, Err(Failure::Save(_))));
    }

    #[test]
    fn the_enabled_switch_is_written_and_then_applied() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("keymap.txt");
        let keymap = decode("branch.rename = f3");

        let changed = change_enabled(&keymap, &path, false).unwrap();

        assert!(!changed.enabled);
        assert_eq!(key(&changed, "branch.rename").as_deref(), Some("f3"));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "enabled = false\n");
    }

    #[test]
    fn a_text_that_is_not_utf8_is_not_overwritten_by_a_change() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("keymap.txt");
        std::fs::write(&path, [0xff, 0xfe, 0x00]).unwrap();
        let keymap = decode("");

        let result = change_key(&keymap, &path, "branch.rename", Some("f3"), &[]);

        assert!(matches!(result, Err(Failure::Save(_))));
        assert_eq!(std::fs::read(&path).unwrap(), [0xff, 0xfe, 0x00]);
    }

    #[test]
    fn a_rebind_keeps_the_library_bindings_and_drops_only_the_ones_of_the_app() {
        let library_bindings = vec![
            KeyBinding::new("ctrl-c", LibraryScroll, Some("Diff")),
            KeyBinding::new("enter", LibraryScroll, Some("PopupMenu")),
            KeyBinding::new("up", LibraryScroll, Some("Diff")),
            KeyBinding::new("tab", NoAction, Some("Input")),
        ];
        let mut all = library_bindings.clone();
        all.extend(library_unbindings(true));
        all.push(KeyBinding::new("f2", BranchRename, Some("BranchList")));
        all.push(KeyBinding::new("ctrl-w", TabClose, None));
        all.extend(library_unbindings(false));

        let kept = kept_library(all.iter());

        let names = |list: &[KeyBinding]| -> Vec<String> {
            list.iter().map(|binding| format!("{}:{:?}", binding.action().name(), binding.predicate().map(|p| p.to_string()))).collect()
        };
        assert_eq!(names(&kept), names(&library_bindings));
    }

    fn bound_by_menu() -> Vec<String> {
        ["up", "down", "left", "right", "enter", "escape"].map(str::to_owned).to_vec()
    }

    #[test]
    fn an_open_menu_swallows_the_keys_of_every_region_that_it_does_not_bind_itself() {
        let swallowed = swallowed_by_menu(&decode(""), &bound_by_menu());

        for key in ["delete", "f2", "space", "ctrl-w", "ctrl-t", "tab", "ctrl-tab", "ctrl-,"] {
            assert!(swallowed.iter().any(|swallowed| swallowed == key), "{key} reaches the list behind the menu");
        }
        for key in bound_by_menu() {
            assert!(!swallowed.contains(&key), "{key} is a key of the menu");
        }
    }

    #[test]
    fn an_open_menu_swallows_a_key_that_the_user_moved_to_and_not_the_one_left() {
        let swallowed = swallowed_by_menu(&decode("branch.delete = f9"), &bound_by_menu());

        assert!(swallowed.iter().any(|key| key == "f9"));
        assert!(swallowed.iter().any(|key| key == "delete"));
        let removed = swallowed_by_menu(&decode("branch.rename = none"), &bound_by_menu());
        assert!(!removed.iter().any(|key| key == "f2"));
    }

    #[test]
    fn the_context_of_the_menu_is_one_that_gpui_parses() {
        assert!(KeyBindingContextPredicate::parse(MENU_CONTEXT).is_ok());
    }

    #[test]
    fn a_key_that_two_actions_share_is_swallowed_once() {
        let swallowed = swallowed_by_menu(&decode(""), &bound_by_menu());

        assert_eq!(swallowed.iter().filter(|key| *key == "delete").count(), 1);
    }

    #[test]
    fn the_swallowing_bindings_are_the_ones_of_the_app_and_a_rebind_drops_them() {
        let all = [
            KeyBinding::new("enter", LibraryScroll, Some("PopupMenu")),
            KeyBinding::new("delete", NoAction, Some("PopupMenu")),
            KeyBinding::new("f2", NoAction, Some("PopupMenu")),
        ];

        let kept = kept_library(all.iter());

        assert_eq!(kept.len(), 1);
        assert!(kept[0].action().partial_eq(&LibraryScroll));
    }

    #[test]
    fn a_changed_key_that_a_library_binds_is_reported_with_the_action_the_key_and_the_context() {
        let keymap = decode("branch.rename = f3");

        let lines = library_clashes(&keymap, &[library("PopupMenu", "f3")]);

        assert_eq!(lines.len(), 1);
        for word in ["branch.rename", "f3", "PopupMenu"] {
            assert!(lines[0].contains(word), "{word}: {}", lines[0]);
        }
    }

    #[test]
    fn a_key_that_several_library_contexts_bind_gives_one_line_with_all_contexts() {
        let keymap = decode("branch.rename = f3");

        let lines = library_clashes(&keymap, &[library("Dialog", "f3"), library("Input", "f3")]);

        assert_eq!(lines.len(), 1);
        assert!(lines[0].contains("Dialog") && lines[0].contains("Input"), "{}", lines[0]);
    }

    #[test]
    fn with_the_keymap_off_no_library_line_is_written() {
        let keymap = decode("enabled = false\nbranch.rename = f3");

        assert!(library_clashes(&keymap, &[library("PopupMenu", "f3")]).is_empty());
    }

    #[test]
    fn a_line_that_repeats_the_default_key_is_not_a_changed_key() {
        let keymap = decode("branch.checkout = enter");

        assert!(library_clashes(&keymap, &[library("PopupMenu", "enter")]).is_empty());
    }

    #[test]
    fn a_library_binding_that_does_nothing_or_that_the_app_unbinds_is_skipped() {
        assert_eq!(library_key(&KeyBinding::new("enter", NoAction, Some("PopoverContent"))), None);
        assert_eq!(library_key(&KeyBinding::new("tab", FocusNext, Some("Root"))), None);
        assert_eq!(library_key(&KeyBinding::new("shift-tab", FocusNext, Some("Root"))), None);
        assert!(library_key(&KeyBinding::new("tab", FocusNext, Some("Input"))).is_some());
    }

    #[test]
    fn the_default_keys_give_no_library_line() {
        let every_default: Vec<_> =
            TABLE.iter().filter_map(|row| row.key).map(|key| library("PopupMenu", key)).collect();

        assert!(library_clashes(&decode(""), &every_default).is_empty());
    }

    #[test]
    fn a_changed_key_that_no_library_binds_gives_no_line() {
        let keymap = decode("branch.rename = f3");

        assert!(library_clashes(&keymap, &[library("PopupMenu", "f4")]).is_empty());
    }

    #[test]
    fn a_changed_key_matches_a_library_key_in_the_normal_form() {
        let keymap = decode("working.discard_all = Shift-Ctrl-X");

        assert_eq!(library_clashes(&keymap, &[library("Input", "ctrl-shift-x")]).len(), 1);
    }

    #[test]
    fn a_removed_key_gives_no_library_line() {
        let keymap = decode("branch.delete = none");

        assert!(library_clashes(&keymap, &[library("PopupMenu", "delete")]).is_empty());
    }

    #[test]
    fn a_library_binding_becomes_its_context_and_its_normal_key() {
        let binding = KeyBinding::new("shift-ctrl-d", FocusNext, Some("Input"));

        assert_eq!(library_key(&binding), Some(library("Input", "ctrl-shift-d")));
        assert_eq!(
            library_key(&KeyBinding::new("enter", FocusNext, None)),
            Some(library("any context", "enter"))
        );
    }

    #[test]
    fn a_library_binding_that_no_table_key_can_equal_is_skipped() {
        assert_eq!(library_key(&KeyBinding::new("ctrl-k ctrl-s", FocusNext, None)), None);
        assert_eq!(library_key(&KeyBinding::new("cmd-c", FocusNext, None)), None);
        assert_eq!(library_key(&KeyBinding::new("ctrl-/", FocusNext, None)), None);
    }

    #[test]
    fn the_readme_table_lists_every_action_with_its_default_key_and_regions() {
        let readme = include_str!("../../../README.md");
        let documented: Vec<&str> = readme.lines().filter(|line| line.starts_with("| `")).collect();

        let defaults: Vec<String> = TABLE
            .iter()
            .map(|row| {
                let regions: Vec<&str> = row.regions.iter().map(|region| region.context()).collect();
                format!("| `{}` | `{}` | {} |", row.name, row.key.unwrap_or("none"), regions.join(", "))
            })
            .collect();

        assert_eq!(documented, defaults);
    }

    #[test]
    fn every_region_has_its_own_context_that_gpui_parses() {
        let regions = [
            Region::Window,
            Region::BranchList,
            Region::HistoryList,
            Region::FilesList,
            Region::StagedList,
            Region::UnstagedList,
            Region::ChangesDiff,
        ];

        for (index, region) in regions.iter().enumerate() {
            assert!(KeyBindingContextPredicate::parse(region.context()).is_ok(), "{region:?}");
            assert!(
                regions[index + 1..].iter().all(|other| other.context() != region.context()),
                "{region:?}"
            );
        }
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

    actions!(keymap_test, [LibraryScroll]);

    const DIFF_KEYS: [&str; 12] = [
        "up", "down", "left", "right", "pageup", "pagedown", "home", "end", "shift-up", "shift-down", "ctrl-c",
        "ctrl-a",
    ];

    fn matches(keymap: &gpui::Keymap, key: &'static str, context: &str) -> usize {
        let context = gpui::KeyContext::parse(context).unwrap();
        let keystroke = gpui::Keystroke::parse(key).unwrap();
        keymap.bindings_for_input(&[keystroke], &[context]).0.len()
    }

    fn library_keymap(unbindings: Vec<KeyBinding>) -> gpui::Keymap {
        let diff = DIFF_KEYS.into_iter().map(|key| KeyBinding::new(key, LibraryScroll, Some("Diff")));
        let root = ["tab", "shift-tab"].into_iter().map(|key| KeyBinding::new(key, LibraryScroll, Some("Root")));
        let mut keymap = gpui::Keymap::new(diff.chain(root).collect());
        keymap.add_bindings(unbindings);
        keymap
    }

    #[test]
    fn with_the_keymap_off_the_library_navigation_keys_do_nothing() {
        let keymap = library_keymap(library_unbindings(false));

        for key in &DIFF_KEYS[..10] {
            assert_eq!(matches(&keymap, key, "Diff"), 0, "{key}");
        }
        assert_eq!(matches(&keymap, "ctrl-c", "Diff"), 1);
        assert_eq!(matches(&keymap, "ctrl-a", "Diff"), 1);
        assert_eq!(matches(&keymap, "tab", "Root"), 0);
        assert_eq!(matches(&keymap, "shift-tab", "Root"), 0);
    }

    #[test]
    fn with_the_keymap_on_only_the_tab_of_the_library_root_is_unbound() {
        let keymap = library_keymap(library_unbindings(true));

        for key in DIFF_KEYS {
            assert_eq!(matches(&keymap, key, "Diff"), 1, "{key}");
        }
        assert_eq!(matches(&keymap, "tab", "Root"), 0);
        assert_eq!(matches(&keymap, "shift-tab", "Root"), 0);
    }

    #[test]
    fn the_own_tab_binding_still_runs_when_the_tab_of_the_library_root_is_unbound() {
        let mut keymap = library_keymap(library_unbindings(true));
        keymap.add_bindings([KeyBinding::new("tab", FocusNext, None)]);

        let context = gpui::KeyContext::parse("Root").unwrap();
        let keystroke = gpui::Keystroke::parse("tab").unwrap();
        let (found, _) = keymap.bindings_for_input(&[keystroke], &[context]);

        assert_eq!(found.len(), 1);
        assert!(found[0].action().as_any().is::<FocusNext>());
    }

    #[test]
    fn the_rare_actions_have_no_default_key_and_keep_their_regions() {
        let keymap = decode("");

        for (name, regions) in [
            ("branch.merge", &[Region::BranchList][..]),
            ("branch.create", &[Region::BranchList][..]),
            ("branch.create_here", &[Region::BranchList, Region::HistoryList][..]),
            ("working.discard_all", &[Region::UnstagedList][..]),
            ("working.remove_untracked", &[Region::UnstagedList][..]),
            ("working.discard_hunk", &[Region::ChangesDiff][..]),
            ("working.discard_lines", &[Region::ChangesDiff][..]),
        ] {
            assert_eq!(key(&keymap, name), None, "{name}");
            let row = TABLE.iter().find(|row| row.name == name).unwrap();
            assert_eq!(row.regions, regions, "{name}");
        }
    }

    #[test]
    fn a_line_gives_a_key_to_an_action_without_a_default_key() {
        let keymap = decode("working.discard_all = ctrl-shift-d");

        assert_eq!(key(&keymap, "working.discard_all").as_deref(), Some("ctrl-shift-d"));
        assert!(keymap.problems.is_empty());
    }

    #[test]
    fn a_key_that_a_library_binds_is_refused_for_an_action_without_a_default_key() {
        let mut keymap = decode("");

        let refused = keymap.set_key("branch.create", Some("f3"), &[library("PopupMenu", "f3")]);

        assert_eq!(refused, Err(Refusal::Library("PopupMenu".to_owned())));
        assert_eq!(key(&keymap, "branch.create"), None);
    }

    #[test]
    fn the_tab_actions_have_browser_keys_in_the_window_region() {
        let keymap = decode("");

        for (name, expected) in [
            ("tab.next", "ctrl-tab"),
            ("tab.previous", "ctrl-shift-tab"),
            ("tab.close", "ctrl-w"),
            ("tab.open", "ctrl-t"),
        ] {
            assert_eq!(key(&keymap, name).as_deref(), Some(expected), "{name}");
            let row = TABLE.iter().find(|row| row.name == name).unwrap();
            assert_eq!(row.regions, [Region::Window], "{name}");
        }
    }

    #[test]
    fn the_default_keys_do_not_clash_and_are_already_normal() {
        let keymap = decode("");

        assert!(clashing(&keymap.bindings).is_empty());
        for binding in keymap.bindings.iter().filter(|binding| binding.key.is_some()) {
            let key = binding.key.as_deref().unwrap();
            assert_eq!(normalized(key).as_deref(), Some(key), "{}", binding.row.name);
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
    fn none_removes_the_key_of_an_action_in_any_letter_case() {
        for value in ["none", "None", "NONE"] {
            let keymap = decode(&format!("working.discard = {value}"));

            assert_eq!(key(&keymap, "working.discard"), None, "{value}");
            assert_eq!(key(&keymap, "branch.delete").as_deref(), Some("delete"), "{value}");
            assert!(keymap.problems.is_empty(), "{value}");
        }
    }

    #[test]
    fn enabled_takes_only_true_or_false_in_any_letter_case() {
        assert!(!decode("enabled = false").enabled);
        assert!(!decode("enabled = False").enabled);
        assert!(decode("enabled = TRUE").enabled);

        let keymap = decode("enabled = flase");
        assert!(keymap.enabled);
        assert_eq!(keymap.problems.len(), 1);
        assert!(mentions(&keymap, "flase"));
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
    fn an_ignored_line_has_no_effect_and_the_last_good_line_of_an_action_wins() {
        let keymap = decode("branch.rename = f3\nbranch.rename = entr");
        assert_eq!(key(&keymap, "branch.rename").as_deref(), Some("f3"));
        assert_eq!(keymap.problems.len(), 1);

        let keymap = decode("branch.rename = f3\nbranch.rename = f4");
        assert_eq!(key(&keymap, "branch.rename").as_deref(), Some("f4"));
        assert!(keymap.problems.is_empty());
    }

    #[test]
    fn two_lines_with_one_key_in_two_spellings_are_both_ignored() {
        let keymap = decode("branch.create = ctrl-shift-x\nbranch.rename = shift-ctrl-x");

        assert_eq!(key(&keymap, "branch.create"), None);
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
    fn a_revert_that_makes_a_new_clash_reverts_that_line_too() {
        let keymap = decode("branch.rename = f3\nbranch.checkout = f3\nbranch.delete = f2");

        assert!(clashing(&keymap.bindings).is_empty());
        assert_eq!(key(&keymap, "branch.rename").as_deref(), Some("f2"));
        assert_eq!(key(&keymap, "branch.checkout").as_deref(), Some("enter"));
        assert_eq!(key(&keymap, "branch.delete").as_deref(), Some("delete"));
        assert_eq!(keymap.problems.len(), 3);
    }
}

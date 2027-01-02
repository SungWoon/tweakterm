//! The settings screen: which controls it has, where they are and what they change.
use serde_json::{Value, json};
use winit::keyboard::NamedKey;

use crate::canvas::cells;
use crate::config::{Config, KeyPath, color};
use crate::input::TextInput;
use crate::language::{Words, tr};
use crate::strip::Rect;
use crate::theme::SCHEME_COLORS;

pub const SECTIONS: [Words; 5] =
    [["Look", "모양"], ["Colors", "색"], ["Profiles", "프로필"], ["Behavior", "동작"], ["Shortcuts", "단축키"]];
const FONTS: [(&str, Words); 4] = [
    ("Monoplex KR", ["Monoplex KR (included)", "Monoplex KR (앱에 포함)"]),
    ("D2Coding", ["D2Coding (included)", "D2Coding (앱에 포함)"]),
    ("Cascadia Mono", ["Cascadia Mono"; 2]),
    ("Consolas", ["Consolas"; 2]),
];
const FONT_FALLBACKS: [&str; 4] = ["Cascadia Mono", "Consolas", "Malgun Gothic", "monospace"];
const HIDING: [(&str, Words); 5] = [
    ("autoHide", ["Auto-hide below the input box", "입력 상자 아래 자동으로 숨기기"]),
    ("autoHideKeep", ["Rows to keep when auto-hiding", "자동으로 숨길 때 남길 줄 수"]),
    ("hideTop", ["Rows to hide at the top", "위에서 숨길 줄 수"]),
    ("hideBottom", ["Rows to hide at the bottom", "아래에서 숨길 줄 수"]),
    ("revealCursor", ["Show hidden rows at the cursor", "커서가 숨긴 줄에 있으면 보이기"]),
];
const WINDOW: [(&str, Words); 5] = [
    ("titleBar", ["Title bar and tabs", "제목 표시줄과 탭"]),
    ("padding", ["Padding (px)", "안쪽 여백(px)"]),
    ("opacity", ["Window opacity", "창 투명도"]),
    ("backgroundImage", ["Background image", "배경 이미지"]),
    ("backgroundImageOpacity", ["Background image opacity", "배경 이미지 진하기"]),
];
const TEXT: [(&str, Words); 7] = [
    ("colorScheme", ["Color scheme", "색상표"]),
    ("fontFamily", ["Fonts (first one wins)", "글꼴 (앞에서부터 우선)"]),
    ("fontSize", ["Font size", "글자 크기"]),
    ("lineHeight", ["Line height", "줄 간격"]),
    ("cursorStyle", ["Cursor shape", "커서 모양"]),
    ("cursorBlink", ["Blinking cursor", "커서 깜빡임"]),
    ("scrollback", ["Scrollback rows", "스크롤로 되돌려 볼 줄 수"]),
];
const COLOR_LABELS: [Words; 20] = [
    ["Background", "배경"],
    ["Text", "글자"],
    ["Cursor", "커서"],
    ["Selection", "선택 영역"],
    ["Black", "검정"],
    ["Red", "빨강"],
    ["Green", "초록"],
    ["Yellow", "노랑"],
    ["Blue", "파랑"],
    ["Magenta", "자홍"],
    ["Cyan", "청록"],
    ["White", "흰색"],
    ["Bright black", "밝은 검정"],
    ["Bright red", "밝은 빨강"],
    ["Bright green", "밝은 초록"],
    ["Bright yellow", "밝은 노랑"],
    ["Bright blue", "밝은 파랑"],
    ["Bright magenta", "밝은 자홍"],
    ["Bright cyan", "밝은 청록"],
    ["Bright white", "밝은 흰색"],
];
const BEHAVIOR: [(&str, Words, Words); 2] = [
    (
        "restoreTabs",
        ["Reopen the last tabs", "이전 탭 다시 열기"],
        [
            "Brings back the order, names, profiles and folders of the tabs at startup. Programs that were running start anew.",
            "시작할 때 지난번 탭의 순서, 이름, 프로필, 폴더를 되살립니다. 실행 중이던 프로그램은 새로 시작합니다.",
        ],
    ),
    (
        "notifications",
        ["Notify when work is done", "작업 완료 알림"],
        [
            "Puts a dot on the tab and flashes the taskbar icon when claude finishes an answer or waits for approval in a tab you are not looking at.",
            "보고 있지 않은 탭에서 claude가 답변을 끝내거나 확인을 기다리면 탭에 점을 표시하고 작업 표시줄 아이콘을 깜빡입니다.",
        ],
    ),
];
const KEYS: [(&str, Words); 22] = [
    ("newTab", ["New tab", "새 탭"]),
    ("closeTab", ["Close tab", "탭 닫기"]),
    ("nextTab", ["Next tab", "다음 탭"]),
    ("previousTab", ["Previous tab", "이전 탭"]),
    ("renameTab", ["Rename tab", "탭 이름 바꾸기"]),
    ("moveTabLeft", ["Move tab left", "탭을 왼쪽으로"]),
    ("moveTabRight", ["Move tab right", "탭을 오른쪽으로"]),
    ("find", ["Find in output", "출력에서 찾기"]),
    ("toggleHide", ["Turn row hiding on or off", "줄 숨김 켜기/끄기"]),
    ("toggleTitleBar", ["Show or hide the title bar", "제목 표시줄 켜기/끄기"]),
    ("minimize", ["Minimize window", "창 내리기"]),
    ("windowTopLeft", ["Window to the top left", "창을 왼쪽 위 구석으로"]),
    ("windowTopRight", ["Window to the top right", "창을 오른쪽 위 구석으로"]),
    ("windowBottomLeft", ["Window to the bottom left", "창을 왼쪽 아래 구석으로"]),
    ("windowBottomRight", ["Window to the bottom right", "창을 오른쪽 아래 구석으로"]),
    ("windowCenter", ["Window to the center", "창을 화면 가운데로"]),
    ("windowNextMonitor", ["Window to the next monitor", "창을 다음 모니터로"]),
    ("newWindow", ["New window", "새 창"]),
    ("openSettings", ["Settings", "설정 화면"]),
    ("openConfig", ["Open the config file", "설정 파일 열기"]),
    ("copy", ["Copy", "복사"]),
    ("paste", ["Paste", "붙여넣기"]),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FileKind {
    Image,
    Icon,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    /// Writes a value to the config, or removes it.
    Set(KeyPath, Option<Value>),
    /// Chooses the profile that the appearance is edited for.
    Scope(Option<String>),
    Scheme(String),
    AddProfile,
    AddScheme,
    SaveGrid,
    PickFile(KeyPath, FileKind),
    PickColor(KeyPath, u32),
    OpenFile,
    Close,
    Nothing,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TextKind {
    Plain,
    /// Nothing is saved when the text is empty.
    Optional,
    Required,
    Arguments,
    Number {
        min: f64,
        max: f64,
        step: f64,
        whole: bool,
    },
    Color,
    /// The name of something to add; kept until its button is pressed.
    Name(Box<Action>),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Control {
    None,
    Heading,
    Help,
    Toggle(bool),
    Choice { options: Vec<(String, Action)>, selected: Option<usize> },
    Text { value: String, placeholder: &'static str, kind: TextKind },
    Shortcut(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub label: String,
    pub control: Control,
    pub path: KeyPath,
    pub buttons: Vec<(String, Action)>,
    pub can_reset: bool,
    pub note: String,
}

impl Item {
    fn new(label: &str, control: Control, path: KeyPath) -> Self {
        Self { label: label.into(), control, path, buttons: Vec::new(), can_reset: false, note: String::new() }
    }

    fn heading(label: &str) -> Self {
        Self::new(label, Control::Heading, Vec::new())
    }

    fn help(text: &str) -> Self {
        Self { note: text.into(), ..Self::new("", Control::Help, Vec::new()) }
    }

    fn text(label: &str, value: &str, placeholder: &'static str, kind: TextKind, path: KeyPath) -> Self {
        Self::new(label, Control::Text { value: value.into(), placeholder, kind }, path)
    }

    fn button(mut self, label: &str, action: Action) -> Self {
        self.buttons.push((label.into(), action));
        self
    }

    fn is_number(&self) -> bool {
        matches!(self.control, Control::Text { kind: TextKind::Number { .. }, .. })
    }

    pub fn color(&self) -> Option<u32> {
        match &self.control {
            Control::Text { value, kind: TextKind::Color, .. } => color(&json!(value)),
            _ => None,
        }
    }
}

/// Something on the screen that the mouse can be over.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    Close,
    OpenFile,
    Section(usize),
    Control(usize),
    Swatch(usize),
    Less(usize),
    More(usize),
    Button(usize, usize),
    Reset(usize),
    /// An entry of the open list.
    Entry(usize),
    Blank,
}

pub struct Editing {
    pub item: usize,
    pub input: TextInput,
    /// Enter was pressed on a value that cannot be saved.
    pub invalid: bool,
}

/// Where the screen is, and how large its text is, in device pixels.
#[derive(Clone, Copy)]
pub struct Frame {
    pub rect: Rect,
    pub scale: f64,
    pub cell: f64,
    pub line: f64,
}

pub struct Panel {
    pub section: usize,
    pub items: Vec<Item>,
    /// The item whose list is open.
    pub list: Option<usize>,
    pub editing: Option<Editing>,
    /// The item that waits for a new shortcut.
    pub recording: Option<usize>,
    /// Whether keys go here rather than to the terminal.
    pub focused: bool,
    scroll: f64,
    scope: Option<String>,
    scheme: String,
    name: String,
}

fn path(parts: &[&str]) -> KeyPath {
    parts.iter().map(|part| part.to_string()).collect()
}

/// Whole numbers are written without a decimal point.
fn number_value(number: f64) -> Value {
    if number.fract() == 0.0 { json!(number as i64) } else { json!((number * 100.0).round() / 100.0) }
}

/// Puts arguments on one line, those with spaces in quotes.
pub fn join_arguments(arguments: &[&str]) -> String {
    let quote = |argument: &&str| {
        if argument.is_empty() || argument.contains([' ', '"']) {
            format!("\"{}\"", argument.replace('"', "\"\""))
        } else {
            argument.to_string()
        }
    };
    arguments.iter().map(quote).collect::<Vec<_>>().join(" ")
}

/// Backslashes are ordinary characters, as they are common in paths. Returns nothing for an open quote.
pub fn split_arguments(text: &str) -> Option<Vec<String>> {
    let mut found = Vec::new();
    let mut current: Option<String> = None;
    let mut quoted = false;
    let mut rest = text.chars().peekable();
    while let Some(character) = rest.next() {
        match character {
            '"' if quoted && rest.peek() == Some(&'"') => {
                rest.next();
                current.get_or_insert_default().push('"');
            }
            '"' => {
                quoted = !quoted;
                current.get_or_insert_default();
            }
            ' ' if !quoted => found.extend(current.take()),
            _ => current.get_or_insert_default().push(character),
        }
    }
    found.extend(current);
    (!quoted).then_some(found)
}

/// The value to save for typed text, where `Some(None)` removes it and `None` means it is not valid.
fn parse(kind: &TextKind, text: &str) -> Option<Option<Value>> {
    let trimmed = text.trim();
    match kind {
        TextKind::Plain => Some(Some(json!(text))),
        TextKind::Optional => Some((!trimmed.is_empty()).then(|| json!(trimmed))),
        TextKind::Required => (!trimmed.is_empty()).then(|| Some(json!(trimmed))),
        TextKind::Arguments => {
            let arguments = split_arguments(text)?;
            Some((!arguments.is_empty()).then(|| json!(arguments)))
        }
        TextKind::Number { min, max, whole, .. } => {
            let number: f64 = trimmed.parse().ok()?;
            let valid = (*min..=*max).contains(&number) && (!whole || number.fract() == 0.0);
            valid.then(|| Some(number_value(number)))
        }
        TextKind::Color => {
            let text = format!("#{}", trimmed.trim_start_matches('#').to_ascii_lowercase());
            color(&json!(text)).map(|_| Some(json!(text)))
        }
        TextKind::Name(_) => None,
    }
}

/// Breaks text into lines, at spaces where possible.
pub fn wrap(text: &str, limit: usize) -> Vec<String> {
    let width = |text: &str| text.chars().map(cells).sum::<usize>();
    let mut lines = vec![String::new()];
    for word in text.split_inclusive(' ') {
        let used = width(lines.last().expect("there is always a line"));
        if used > 0 && used + width(word.trim_end()) > limit {
            lines.push(String::new());
        }
        lines.last_mut().expect("there is always a line").push_str(word);
    }
    lines
}

// What the sections contain

/// Path, value and whether it can be reset, for the settings of one profile or those shared by all.
fn appearance_entry(config: &Config, scope: Option<&str>, key: &str) -> (KeyPath, Value, bool) {
    let shared_path = path(&["appearance", key]);
    let base = config.default_value(&shared_path).cloned().unwrap_or_default();
    let shared = config.user_value(&shared_path).cloned();
    match scope {
        None => {
            let can_reset = shared.as_ref().is_some_and(|value| *value != base);
            (shared_path, shared.unwrap_or(base), can_reset)
        }
        Some(profile) => {
            let own = config.profile(profile).and_then(|profile| profile.get("appearance")?.get(key)).cloned();
            let can_reset = own.is_some();
            (path(&["profiles", profile, "appearance", key]), own.or(shared).unwrap_or(base), can_reset)
        }
    }
}

fn number_kind(key: &str) -> Option<TextKind> {
    let (min, max, step, whole) = match key {
        "hideTop" | "hideBottom" => (0.0, 50.0, 1.0, true),
        "autoHideKeep" => (0.0, 5.0, 1.0, true),
        "padding" => (0.0, 200.0, 1.0, false),
        "opacity" => (0.2, 1.0, 0.05, false),
        "backgroundImageOpacity" => (0.0, 1.0, 0.05, false),
        "fontSize" => (6.0, 72.0, 1.0, false),
        "lineHeight" => (1.0, 3.0, 0.05, false),
        "scrollback" => (0.0, 1_000_000.0, 1000.0, false),
        "cols" => (40.0, 500.0, 1.0, true),
        "rows" => (5.0, 200.0, 1.0, true),
        _ => return None,
    };
    Some(TextKind::Number { min, max, step, whole })
}

fn choice(options: impl Iterator<Item = (String, Action)>, is_selected: impl Fn(&str) -> bool) -> Control {
    let options: Vec<_> = options.collect();
    let selected = options.iter().position(|(label, _)| is_selected(label));
    Control::Choice { options, selected }
}

fn control(config: &Config, key: &str, value: &Value, path: &KeyPath) -> Control {
    let set = |name: &str| (name.to_owned(), Action::Set(path.clone(), Some(json!(name))));
    let selected = |name: &str| value.as_str() == Some(name);
    if key == "colorScheme" {
        return choice(config.schemes().iter().map(|name| set(name)), selected);
    }
    if key == "cursorStyle" {
        return choice(["bar", "block", "underline"].into_iter().map(set), selected);
    }
    if let Some(kind) = number_kind(key) {
        let text = value.as_f64().map(|number| number.to_string()).unwrap_or_default();
        return Control::Text { value: text, placeholder: "", kind };
    }
    match value {
        Value::Bool(on) => Control::Toggle(*on),
        _ => Control::Text {
            value: value.as_str().unwrap_or_default().into(),
            placeholder: tr(["None", "없음"]),
            kind: TextKind::Plain,
        },
    }
}

fn font_item(config: &Config, scope: Option<&str>) -> Item {
    let (path, list, _) = appearance_entry(config, scope, "fontFamily");
    let first = list.as_str().unwrap_or_default().split(',').next().unwrap_or_default();
    let first = first.trim().trim_matches(['"', '\'']);
    let options = FONTS.iter().map(|(name, label)| {
        let rest = FONT_FALLBACKS.into_iter().filter(|other| other != name);
        let list = std::iter::once(*name).chain(rest).collect::<Vec<_>>().join(", ");
        (tr(*label).to_owned(), Action::Set(path.clone(), Some(json!(list))))
    });
    let mut options: Vec<_> = options.collect();
    options.push((tr(["Typed below", "직접 입력"]).into(), Action::Nothing));
    let selected = FONTS.iter().position(|(name, _)| *name == first).unwrap_or(FONTS.len());
    Item::new(tr(["Font", "글꼴 고르기"]), Control::Choice { options, selected: Some(selected) }, Vec::new())
}

fn appearance_items(config: &Config, scope: Option<&str>, active: &str) -> Vec<Item> {
    let profiles = config.profiles();
    let mut options = vec![(tr(["All profiles", "모든 프로필"]).to_owned(), Action::Scope(None))];
    options.extend(
        profiles
            .iter()
            .map(|name| (tr(["Only {}", "{} 프로필만"]).replace("{}", name), Action::Scope(Some(name.clone())))),
    );
    let selected = scope.and_then(|scope| profiles.iter().position(|name| name == scope)).map_or(0, |at| at + 1);
    let mut items = vec![Item::new(
        tr(["Applies to", "적용 대상"]),
        Control::Choice { options, selected: Some(selected) },
        Vec::new(),
    )];
    for (title, fields) in
        [(tr(["Row hiding", "줄 숨김"]), &HIDING[..]), (tr(["Window", "창"]), &WINDOW), (tr(["Text", "글자"]), &TEXT)]
    {
        items.push(Item::heading(title));
        for (key, label) in fields {
            if *key == "fontFamily" {
                items.push(font_item(config, scope));
            }
            let (path, value, can_reset) = appearance_entry(config, scope, key);
            let mut item = Item::new(tr(*label), control(config, key, &value, &path), path.clone());
            item.can_reset = can_reset;
            if *key == "backgroundImage" {
                item = item.button(tr(["Browse", "찾기"]), Action::PickFile(path, FileKind::Image));
            }
            if scope.is_none() && appearance_entry(config, Some(active), key).2 {
                item.note = tr([
                    "The current tab uses the value set for the {} profile",
                    "현재 탭은 {} 프로필에 따로 정한 값을 씁니다",
                ])
                .replace("{}", active);
            }
            items.push(item);
        }
    }
    items.push(Item::heading(tr(["Window size (all profiles)", "창 크기 (모든 프로필)"])));
    for (key, label) in [
        ("cols", tr(["Width (columns)", "가로(글자 수)"])),
        ("rows", tr(["Height (visible rows)", "세로(줄 수, 숨긴 줄 제외)"])),
    ] {
        items.push(global_item(config, "window", key, label));
    }
    items.push(
        Item::new("", Control::None, Vec::new())
            .button(tr(["Save the current size", "지금 창 크기로 저장"]), Action::SaveGrid),
    );
    items
}

/// A setting outside the profiles.
fn global_item(config: &Config, section: &str, key: &str, label: &str) -> Item {
    let path = path(&[section, key]);
    let base = config.default_value(&path).cloned().unwrap_or_default();
    let value = config.user_value(&path).cloned().unwrap_or_else(|| base.clone());
    let mut item = Item::new(label, control(config, key, &value, &path), path);
    item.can_reset = value != base;
    item
}

fn color_items(config: &Config, scheme: &str) -> Vec<Item> {
    let names = config.schemes();
    let options = names.iter().map(|name| (name.clone(), Action::Scheme(name.clone())));
    let mut items =
        vec![Item::new(tr(["Scheme to edit", "편집할 색상표"]), choice(options, |name| name == scheme), Vec::new())];
    let colors = config.scheme_colors(scheme);
    for (key, label) in SCHEME_COLORS.iter().zip(COLOR_LABELS) {
        let value = colors.get(*key).and_then(Value::as_str).unwrap_or_default();
        items.push(Item::text(tr(label), value, "", TextKind::Color, path(&["colorSchemes", scheme, key])));
    }
    let own = path(&["colorSchemes", scheme]);
    if config.user_value(&own).is_some() {
        let built_in = config.default_value(&own).is_some();
        let label = if built_in {
            tr(["Restore the original colors", "원래 색으로 되돌리기"])
        } else {
            tr(["Delete this scheme", "이 색상표 삭제"])
        };
        items.push(Item::new("", Control::None, Vec::new()).button(label, Action::Set(own, None)));
    }
    let kind = TextKind::Name(Box::new(Action::AddScheme));
    items.push(
        Item::text(tr(["Name of a new scheme", "새 색상표 이름"]), "", "", kind, Vec::new())
            .button(tr(["Add a copy", "복사해서 추가"]), Action::AddScheme),
    );
    items
}

fn profile_items(config: &Config) -> Vec<Item> {
    let names = config.profiles();
    let default_path = path(&["defaultProfile"]);
    let default = config.user_value(&default_path).or_else(|| config.default_value(&default_path));
    let default = default.and_then(Value::as_str).unwrap_or_default();
    let options = names.iter().map(|name| (name.clone(), Action::Set(default_path.clone(), Some(json!(name)))));
    let new_tab_path = path(&["newTabProfile"]);
    let mut new_tab =
        vec![(tr(["Same as the current tab", "현재 탭과 같게"]).to_owned(), Action::Set(new_tab_path.clone(), None))];
    new_tab.extend(names.iter().map(|name| (name.clone(), Action::Set(new_tab_path.clone(), Some(json!(name))))));
    let selected = config.new_tab_profile().and_then(|chosen| names.iter().position(|name| name == chosen));
    let new_tab = Control::Choice { options: new_tab, selected: Some(selected.map_or(0, |at| at + 1)) };
    let mut items = vec![
        Item::new(
            tr(["Profile at startup", "시작할 때 열 프로필"]),
            choice(options, |name| name == default),
            Vec::new(),
        ),
        Item::new(tr(["Profile for new tabs", "새 탭으로 열 프로필"]), new_tab, Vec::new()),
        Item::help(tr([
            "Program, arguments and start folder apply to tabs opened from now on.",
            "실행 파일, 인수, 시작 폴더는 새로 여는 탭부터 적용됩니다.",
        ])),
    ];
    for name in &names {
        let profile = config.profile(name);
        let value = |key: &str| profile.and_then(|profile| profile.get(key));
        let text = |key: &str| value(key).and_then(Value::as_str).unwrap_or_default();
        let place = |key: &str| path(&["profiles", name, key]);
        let arguments: Vec<_> =
            value("args").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect();
        let arguments = join_arguments(&arguments);
        items.push(Item::heading(name));
        items.push(Item::text(tr(["Program", "실행 파일"]), text("command"), "", TextKind::Required, place("command")));
        let hint = tr(["Split by spaces, quote with \"\"", "공백으로 구분, \"\"로 묶기"]);
        items.push(Item::text(tr(["Arguments", "인수"]), &arguments, hint, TextKind::Arguments, place("args")));
        items.push(Item::text(
            tr(["Start folder", "시작 폴더"]),
            text("cwd"),
            tr(["Where tw was started", "tw를 실행한 폴더"]),
            TextKind::Optional,
            place("cwd"),
        ));
        let icon = Item::text(
            tr(["Tab icon", "탭 아이콘"]),
            text("icon"),
            tr(["Icon of the program", "실행 파일의 아이콘"]),
            TextKind::Optional,
            place("icon"),
        );
        items.push(icon.button(tr(["Browse", "찾기"]), Action::PickFile(place("icon"), FileKind::Icon)));
        if name != default {
            let remove = Action::Set(path(&["profiles", name]), None);
            items.push(
                Item::new("", Control::None, Vec::new()).button(tr(["Delete this profile", "이 프로필 삭제"]), remove),
            );
        }
    }
    items.push(Item::heading(tr(["New profile", "새 프로필"])));
    let kind = TextKind::Name(Box::new(Action::AddProfile));
    items.push(
        Item::text(tr(["Name of the new profile", "새 프로필 이름"]), "", "", kind, Vec::new())
            .button(tr(["Add", "추가"]), Action::AddProfile),
    );
    items
}

fn behavior_items(config: &Config) -> Vec<Item> {
    let item = |(key, label, help): &(&str, Words, Words)| Item {
        note: tr(*help).into(),
        can_reset: false,
        ..global_item(config, "behavior", key, tr(*label))
    };
    let path = path(&["behavior", "language"]);
    let options = [("auto", tr(["Same as Windows", "Windows와 같게"])), ("en", "English"), ("ko", "한국어")];
    let selected = options.iter().position(|(name, _)| *name == config.language());
    let options = options.map(|(name, label)| (label.to_owned(), Action::Set(path.clone(), Some(json!(name)))));
    let language = Control::Choice { options: options.into(), selected };
    // Both names, so that it can be found in a language one cannot read.
    std::iter::once(Item::new("Language / 언어", language, path)).chain(BEHAVIOR.iter().map(item)).collect()
}

fn key_items(config: &Config) -> Vec<Item> {
    let mut items = vec![Item::help(tr([
        "Click a field and press the new shortcut. Backspace removes it.",
        "칸을 누르고 새 단축키를 입력하세요. Backspace는 단축키를 없앱니다.",
    ]))];
    let shortcut = |key: &str| {
        let path = path(&["keys", key]);
        let base = config.default_value(&path).and_then(Value::as_str).unwrap_or_default();
        let value = config.user_value(&path).and_then(Value::as_str).unwrap_or(base);
        (path, value.to_owned(), value != base)
    };
    let used: Vec<_> = KEYS.iter().map(|(key, _)| shortcut(key).1).collect();
    for (key, label) in KEYS {
        let (path, value, can_reset) = shortcut(key);
        let shared = !value.is_empty() && used.iter().filter(|other| **other == value).count() > 1;
        let mut item = Item::new(tr(label), Control::Shortcut(value), path);
        item.can_reset = can_reset;
        item.note = if shared {
            tr(["Another action uses this too", "다른 동작과 겹칩니다"]).into()
        } else {
            String::new()
        };
        items.push(item);
    }
    items
}

impl Panel {
    pub fn open(config: &Config, active: &str) -> Self {
        let mut panel = Self {
            section: 0,
            items: Vec::new(),
            list: None,
            editing: None,
            recording: None,
            focused: true,
            scroll: 0.0,
            scope: None,
            scheme: String::new(),
            name: String::new(),
        };
        panel.refresh(config, active);
        panel
    }

    /// Reads the settings again. `active` is the profile of the active tab.
    pub fn refresh(&mut self, config: &Config, active: &str) {
        self.scope.take_if(|scope| !config.profiles().contains(scope));
        let schemes = config.schemes();
        if !schemes.contains(&self.scheme) {
            let current = appearance_entry(config, Some(active), "colorScheme").1;
            let current = current.as_str().filter(|name| schemes.iter().any(|scheme| scheme == name));
            self.scheme = current.unwrap_or(&schemes[0]).into();
        }
        let items = match self.section {
            0 => appearance_items(config, self.scope.as_deref(), active),
            1 => color_items(config, &self.scheme),
            2 => profile_items(config),
            3 => behavior_items(config),
            _ => key_items(config),
        };
        let before = std::mem::replace(&mut self.items, items);
        // A field keeps its unsaved text only while it is still the same field.
        let same = |index: usize| {
            let key = |items: &[Item]| items.get(index).map(|item| (item.label.clone(), item.path.clone()));
            key(&before).is_some() && key(&before) == key(&self.items)
        };
        self.editing.take_if(|editing| !same(editing.item));
        self.recording.take_if(|index| !same(*index));
        self.list.take_if(|index| !same(*index));
    }

    pub fn show_section(&mut self, section: usize) {
        self.section = section;
        self.leave();
    }

    pub fn set_scope(&mut self, scope: Option<String>) {
        self.scope = scope;
        self.leave_fields();
    }

    pub fn set_scheme(&mut self, scheme: String) {
        self.scheme = scheme;
        self.leave_fields();
    }

    pub fn scheme(&self) -> &str {
        &self.scheme
    }

    fn leave(&mut self) {
        self.scroll = 0.0;
        self.leave_fields();
    }

    fn leave_fields(&mut self) {
        self.name.clear();
        self.editing = None;
        self.recording = None;
        self.list = None;
    }

    // Editing

    /// Text shown in a field that is not being edited.
    pub fn shown_text<'a>(&'a self, item: &'a Item) -> &'a str {
        match &item.control {
            Control::Text { kind: TextKind::Name(_), .. } => &self.name,
            Control::Text { value, .. } | Control::Shortcut(value) => value,
            _ => "",
        }
    }

    pub fn edit(&mut self, index: usize) {
        let text = self.shown_text(&self.items[index]).to_owned();
        self.editing = Some(Editing { item: index, input: TextInput::new(&text), invalid: false });
    }

    /// Moves on to the next field that takes text.
    pub fn edit_next(&mut self, step: isize) {
        let count = self.items.len() as isize;
        let from = self.editing.as_ref().map_or(-1, |editing| editing.item as isize);
        let next = (1..=count).map(|by| (from + by * step).rem_euclid(count) as usize);
        let is_text = |index: &usize| matches!(self.items[*index].control, Control::Text { .. });
        if let Some(index) = next.into_iter().find(is_text) {
            self.edit(index);
        }
    }

    /// Ends the editing and returns what to save. Text that is not valid is dropped, unless `keep_invalid`.
    pub fn finish(&mut self, keep_invalid: bool) -> Option<Action> {
        let mut editing = self.editing.take()?;
        let item = &self.items[editing.item];
        let Control::Text { value, kind, .. } = &item.control else { return None };
        if let TextKind::Name(add) = kind {
            self.name = editing.input.text().trim().into();
            // Enter adds it, while leaving the field does not.
            return keep_invalid.then(|| (**add).clone());
        }
        if editing.input.text() == value {
            return None;
        }
        let parsed = parse(kind, editing.input.text());
        if parsed.is_none() && keep_invalid {
            editing.invalid = true;
            self.editing = Some(editing);
            return None;
        }
        Some(Action::Set(item.path.clone(), parsed?))
    }

    /// The name for a new profile or color scheme, if it can be used.
    pub fn new_name(&mut self, taken: &[String]) -> Result<String, &'static str> {
        if self.name.is_empty() {
            return Err(tr(["Type a name", "이름을 입력하세요"]));
        }
        if self.name == "__proto__" || taken.contains(&self.name) {
            return Err(tr(["That name is taken or cannot be used", "이미 있거나 쓸 수 없는 이름입니다"]));
        }
        Ok(std::mem::take(&mut self.name))
    }

    /// Makes a number larger or smaller by its step.
    pub fn step(&mut self, index: usize, direction: f64) -> Option<Action> {
        let item = self.items.get(index)?;
        let Control::Text { value, kind: TextKind::Number { min, max, step, .. }, .. } = &item.control else {
            return None;
        };
        let editing = self.editing.as_mut().filter(|editing| editing.item == index);
        let typed = editing.as_ref().and_then(|editing| editing.input.text().trim().parse().ok());
        let number: f64 = typed.or_else(|| value.parse().ok())?;
        let next = ((number + direction * step) * 100.0).round() / 100.0;
        let next = next.clamp(*min, *max);
        if let Some(editing) = editing {
            editing.input = TextInput::new(&next.to_string());
            editing.invalid = false;
        }
        Some(Action::Set(item.path.clone(), Some(number_value(next))))
    }

    /// A key in a field, apart from the ones that end the editing. Returns what to save at once.
    pub fn field_key(&mut self, key: NamedKey) -> Option<Action> {
        let index = self.editing.as_ref()?.item;
        match key {
            NamedKey::ArrowUp => self.step(index, 1.0),
            NamedKey::ArrowDown => self.step(index, -1.0),
            NamedKey::Tab => None,
            _ => {
                self.editing.as_mut()?.input.key(key);
                None
            }
        }
    }

    // Layout

    pub fn close_button(&self, frame: &Frame) -> Rect {
        let width = 36.0 * frame.scale;
        Rect { x: frame.rect.x + frame.rect.width - width, y: frame.rect.y, width, height: header(frame) }
    }

    pub fn file_button(&self, frame: &Frame) -> Rect {
        let width = button_width(tr(["Open file", "파일 열기"]), frame);
        let height = 26.0 * frame.scale;
        let x = self.close_button(frame).x - width - 4.0 * frame.scale;
        Rect { x, y: frame.rect.y + (header(frame) - height) / 2.0, width, height }
    }

    pub fn section_button(&self, index: usize, frame: &Frame) -> Rect {
        let width = frame.rect.width / SECTIONS.len() as f64;
        let y = frame.rect.y + header(frame);
        Rect { x: frame.rect.x + index as f64 * width, y, width, height: 34.0 * frame.scale }
    }

    /// The part that scrolls.
    pub fn content(&self, frame: &Frame) -> Rect {
        let top = header(frame) + 34.0 * frame.scale;
        Rect { y: frame.rect.y + top, height: (frame.rect.height - top).max(0.0), ..frame.rect }
    }

    fn item_height(&self, item: &Item, frame: &Frame) -> f64 {
        let row = match item.control {
            Control::Heading => 40.0,
            Control::Help => 8.0,
            _ => 34.0,
        };
        let notes = if item.note.is_empty() { 0 } else { self.note_lines(item, frame).len() };
        row * frame.scale + notes as f64 * frame.line + if notes > 0 { 6.0 * frame.scale } else { 0.0 }
    }

    pub fn note_lines(&self, item: &Item, frame: &Frame) -> Vec<String> {
        wrap(&item.note, ((frame.rect.width - 32.0 * frame.scale) / frame.cell) as usize)
    }

    /// Height of everything that can be scrolled to.
    pub fn total_height(&self, frame: &Frame) -> f64 {
        self.items.iter().map(|item| self.item_height(item, frame)).sum::<f64>() + 24.0 * frame.scale
    }

    pub fn scroll_offset(&self, frame: &Frame) -> f64 {
        self.scroll.clamp(0.0, (self.total_height(frame) - self.content(frame).height).max(0.0)).round()
    }

    pub fn scroll(&mut self, by: f64, frame: &Frame) {
        self.list = None;
        self.scroll = self.scroll_offset(frame) + by;
        self.scroll = self.scroll_offset(frame);
    }

    /// Scrolls to the field that is being edited.
    pub fn reveal(&mut self, frame: &Frame) {
        let Some(index) = self.editing.as_ref().map(|editing| editing.item) else { return };
        let (rect, content) = (self.rows(frame)[index], self.content(frame));
        let above = content.y - rect.y;
        let below = rect.y + rect.height - content.y - content.height;
        if above > 0.0 {
            self.scroll(-above, frame);
        } else if below > 0.0 {
            self.scroll(below, frame);
        }
    }

    pub fn rows(&self, frame: &Frame) -> Vec<Rect> {
        let content = self.content(frame);
        let mut y = content.y + 8.0 * frame.scale - self.scroll_offset(frame);
        let place = |item: &Item| {
            let height = self.item_height(item, frame);
            y += height;
            Rect { y: y - height, height, ..content }
        };
        self.items.iter().map(place).collect()
    }

    /// Everything in a row that can be clicked.
    pub fn parts(&self, index: usize, row: Rect, frame: &Frame) -> Vec<(Part, Rect)> {
        let item = &self.items[index];
        let scale = frame.scale;
        let mut found = Vec::new();
        let height = 26.0 * scale;
        let y = row.y + 4.0 * scale;
        let start = row.x + row.width * 0.47;
        let reset = 28.0 * scale;
        let mut end = row.x + row.width - 12.0 * scale - reset;
        if item.can_reset {
            found.push((Part::Reset(index), Rect { x: end, y, width: reset, height }));
        }
        for (at, (label, _)) in item.buttons.iter().enumerate().rev() {
            let width = button_width(label, frame);
            found.push((Part::Button(index, at), Rect { x: end - width, y, width, height }));
            end -= width + 6.0 * scale;
        }
        if matches!(item.control, Control::None | Control::Heading | Control::Help) {
            return found;
        }
        let mut control = Rect { x: start, y, width: end - start, height };
        if item.is_number() {
            for (part, x) in [(Part::More(index), end - height), (Part::Less(index), end - 2.0 * height)] {
                found.push((part, Rect { x, y, width: height, height }));
            }
            control.width -= 2.0 * height + 4.0 * scale;
        }
        if item.color().is_some() {
            found.push((Part::Swatch(index), Rect { width: 40.0 * scale, ..control }));
            control.x += 46.0 * scale;
            control.width -= 46.0 * scale;
        }
        if matches!(item.control, Control::Toggle(_)) {
            control.width = 40.0 * scale;
        }
        found.push((Part::Control(index), control));
        found
    }

    /// The entries of the open list, over everything else.
    pub fn entries(&self, frame: &Frame) -> Vec<Rect> {
        let Some(index) = self.list else { return Vec::new() };
        let Control::Choice { options, .. } = &self.items[index].control else { return Vec::new() };
        let row = self.rows(frame)[index];
        let parts = self.parts(index, row, frame);
        let Some((_, control)) = parts.iter().find(|(part, _)| *part == Part::Control(index)) else {
            return Vec::new();
        };
        let height = 26.0 * frame.scale;
        let total = height * options.len() as f64;
        let bottom = frame.rect.y + frame.rect.height;
        let below = control.y + control.height;
        let top = if below + total <= bottom { below } else { (bottom - total).max(frame.rect.y) };
        (0..options.len()).map(|at| Rect { y: top + at as f64 * height, height, ..*control }).collect()
    }

    pub fn hit(&self, x: f64, y: f64, frame: &Frame) -> Part {
        if let Some(entry) = self.entries(frame).iter().position(|rect| rect.contains(x, y)) {
            return Part::Entry(entry);
        }
        if self.close_button(frame).contains(x, y) {
            return Part::Close;
        }
        if self.file_button(frame).contains(x, y) {
            return Part::OpenFile;
        }
        if let Some(index) = (0..SECTIONS.len()).find(|index| self.section_button(*index, frame).contains(x, y)) {
            return Part::Section(index);
        }
        if !self.content(frame).contains(x, y) {
            return Part::Blank;
        }
        let rows = self.rows(frame);
        let Some(index) = rows.iter().position(|row| row.contains(x, y)) else { return Part::Blank };
        let parts = self.parts(index, rows[index], frame);
        parts.into_iter().find(|(_, rect)| rect.contains(x, y)).map_or(Part::Blank, |(part, _)| part)
    }

    /// Does what a click on the part means here and returns what is left to do.
    pub fn click(&mut self, part: Part) -> Option<Action> {
        let list = self.list.take();
        self.recording = None;
        match part {
            Part::Close => return Some(Action::Close),
            Part::OpenFile => return Some(Action::OpenFile),
            Part::Entry(entry) => {
                let Control::Choice { options, .. } = &self.items.get(list?)?.control else { return None };
                return options.get(entry).map(|(_, action)| action.clone());
            }
            Part::Less(index) => return self.step(index, -1.0),
            Part::More(index) => return self.step(index, 1.0),
            Part::Button(index, at) => return self.items.get(index)?.buttons.get(at).map(|(_, action)| action.clone()),
            Part::Reset(index) => return Some(Action::Set(self.items.get(index)?.path.clone(), None)),
            Part::Swatch(index) => {
                let item = self.items.get(index)?;
                return Some(Action::PickColor(item.path.clone(), item.color()?));
            }
            Part::Control(index) => match &self.items.get(index)?.control {
                Control::Toggle(on) => {
                    return Some(Action::Set(self.items[index].path.clone(), Some(json!(!on))));
                }
                Control::Choice { .. } => self.list = (list != Some(index)).then_some(index),
                Control::Text { .. } => self.edit(index),
                Control::Shortcut(_) => self.recording = Some(index),
                _ => (),
            },
            Part::Section(_) | Part::Blank => (),
        }
        None
    }
}

fn header(frame: &Frame) -> f64 {
    40.0 * frame.scale
}

fn button_width(label: &str, frame: &Frame) -> f64 {
    label.chars().map(cells).sum::<usize>() as f64 * frame.cell + 20.0 * frame.scale
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: Frame =
        Frame { rect: Rect { x: 100.0, y: 32.0, width: 520.0, height: 600.0 }, scale: 1.0, cell: 7.0, line: 16.0 };

    fn panel(source: &str, section: usize) -> (Config, Panel) {
        let config = Config::from_source(source);
        let mut panel = Panel::open(&config, "pwsh");
        panel.show_section(section);
        panel.refresh(&config, "pwsh");
        (config, panel)
    }

    fn index(panel: &Panel, label: &str) -> usize {
        panel.items.iter().position(|item| item.label == label).unwrap()
    }

    fn type_into(panel: &mut Panel, label: &str, text: &str) -> Option<Action> {
        panel.click(Part::Control(index(panel, label)));
        panel.editing.as_mut().unwrap().input.insert(text);
        panel.finish(true)
    }

    fn set(parts: &[&str], value: Value) -> Option<Action> {
        Some(Action::Set(path(parts), Some(value)))
    }

    #[test]
    fn every_setting_of_the_shipped_config_has_a_control() {
        let mut shown: Vec<KeyPath> = Vec::new();
        for section in 0..SECTIONS.len() {
            shown.extend(panel("{}", section).1.items.into_iter().map(|item| item.path));
        }
        let config = Config::from_source("{}");
        for section in ["window", "behavior", "appearance", "keys"] {
            for key in config.default_value(&path(&[section])).unwrap().as_object().unwrap().keys() {
                assert!(shown.contains(&path(&[section, key])), "{section}.{key}");
            }
        }
    }

    #[test]
    fn typed_values_are_checked_before_they_are_saved() {
        let (_, mut panel) = panel("{}", 0);
        assert_eq!(type_into(&mut panel, "Font size", "18"), set(&["appearance", "fontSize"], json!(18)));
        assert_eq!(type_into(&mut panel, "Font size", "500"), None);
        assert!(panel.editing.as_ref().unwrap().invalid);
        assert_eq!(panel.finish(false), None);
        assert!(panel.editing.is_none());
        assert_eq!(type_into(&mut panel, "Rows to hide at the top", "1.5"), None);
    }

    #[test]
    fn numbers_step_within_their_bounds() {
        let (_, mut panel) = panel(r#"{"appearance":{"opacity":0.95}}"#, 0);
        let opacity = index(&panel, "Window opacity");
        assert_eq!(panel.click(Part::More(opacity)), set(&["appearance", "opacity"], json!(1)));
        assert_eq!(panel.click(Part::Less(opacity)), set(&["appearance", "opacity"], json!(0.9)));
        let top = index(&panel, "Rows to hide at the top");
        assert_eq!(panel.click(Part::Less(top)), set(&["appearance", "hideTop"], json!(0)));
    }

    #[test]
    fn a_profile_is_edited_apart_from_the_shared_settings() {
        let (config, mut panel) = panel("{}", 0);
        panel.set_scope(Some("claude".into()));
        panel.refresh(&config, "pwsh");
        let bottom = &panel.items[index(&panel, "Rows to hide at the bottom")];
        assert!(bottom.can_reset);
        assert_eq!(bottom.path, path(&["profiles", "claude", "appearance", "hideBottom"]));
        let (_, shared) = (config, Panel::open(&Config::from_source("{}"), "claude"));
        assert!(!shared.items[index(&shared, "Rows to hide at the bottom")].note.is_empty());
    }

    #[test]
    fn new_names_must_be_free() {
        let (config, mut panel) = panel("{}", 2);
        assert_eq!(type_into(&mut panel, "Name of the new profile", "cmd"), Some(Action::AddProfile));
        assert!(panel.new_name(&config.profiles()).is_err());
        assert_eq!(type_into(&mut panel, "Name of the new profile", " git "), Some(Action::AddProfile));
        assert_eq!(panel.new_name(&config.profiles()), Ok("git".into()));
        assert!(panel.new_name(&config.profiles()).is_err());
    }

    #[test]
    fn colors_are_saved_in_one_form() {
        let (_, mut panel) = panel("{}", 1);
        assert_eq!(
            type_into(&mut panel, "Background", "AABBCC"),
            set(&["colorSchemes", "midnight", "background"], json!("#aabbcc"))
        );
        assert_eq!(type_into(&mut panel, "Background", "#12"), None);
    }

    #[test]
    fn arguments_survive_the_round_trip() {
        for arguments in [vec!["-NoLogo", "-Command", "a \"b\" c"], vec!["", "C:\\x\\", "한글 인수"], vec![]] {
            assert_eq!(split_arguments(&join_arguments(&arguments)).unwrap(), arguments);
        }
        assert_eq!(split_arguments("a \"b"), None);
    }

    #[test]
    fn duplicate_shortcuts_are_pointed_out() {
        let (_, panel) = panel(r#"{"keys":{"copy":"Ctrl+V"}}"#, 4);
        let marked: Vec<_> =
            panel.items[1..].iter().filter(|item| !item.note.is_empty()).map(|item| &item.label).collect();
        assert_eq!(marked, ["Copy", "Paste"]);
    }

    #[test]
    fn every_part_is_found_where_it_is_drawn_and_lists_stay_inside() {
        for section in 0..SECTIONS.len() {
            let (_, mut panel) = panel("{}", section);
            panel.scroll(1e9, &FRAME);
            let content = panel.content(&FRAME);
            for (index, row) in panel.rows(&FRAME).into_iter().enumerate() {
                for (part, rect) in panel.parts(index, row, &FRAME) {
                    assert!(rect.width > 20.0 && rect.x + rect.width <= FRAME.rect.x + FRAME.rect.width);
                    let (x, y) = (rect.x + 2.0, rect.y + 2.0);
                    if content.contains(x, y) {
                        assert_eq!(panel.hit(x, y, &FRAME), part);
                    }
                }
            }
        }
        let (_, mut panel) = panel("{}", 0);
        panel.scroll(200.0, &FRAME);
        panel.click(Part::Control(index(&panel, "Cursor shape")));
        assert!(panel.entries(&FRAME).iter().all(|rect| rect.y + rect.height <= 632.0));
        assert_eq!(panel.click(Part::Entry(1)), set(&["appearance", "cursorStyle"], json!("block")));
    }
}

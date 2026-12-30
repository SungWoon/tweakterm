//! Reads the same config.json as the Electron app. Invalid values are reported and replaced by defaults.
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::{Map, Value};

const DEFAULTS: &str = include_str!("../assets/default-config.json");

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum CursorStyle {
    Bar,
    Block,
    Underline,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Appearance {
    pub hide_top: usize,
    pub hide_bottom: usize,
    pub reveal_cursor: bool,
    pub title_bar: bool,
    pub padding: f64,
    pub opacity: f64,
    pub font_family: String,
    pub font_size: f32,
    pub line_height: f32,
    pub cursor_style: CursorStyle,
    pub cursor_blink: bool,
    pub scrollback: f64,
    pub color_scheme: String,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub struct WindowSize {
    pub cols: usize,
    pub rows: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Launch {
    pub command: String,
    pub args: Vec<String>,
    pub cwd: String,
    pub env: HashMap<String, String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub profile: String,
    pub launch: Launch,
    pub window: WindowSize,
    pub restore_tabs: bool,
    pub notifications: bool,
    pub appearance: Appearance,
    pub colors: HashMap<String, u32>,
    pub keys: Vec<(String, String)>,
    pub errors: Vec<String>,
}

type Object = Map<String, Value>;
/// `None` when the setting is not known, otherwise whether the value is valid.
type Rule = fn(&str, &Value) -> Option<bool>;

fn within(value: &Value, min: f64, max: f64) -> bool {
    value.as_f64().is_some_and(|number| (min..=max).contains(&number))
}

fn whole(value: &Value, min: u64, max: u64) -> bool {
    value.as_u64().is_some_and(|number| (min..=max).contains(&number))
}

fn appearance_rule(key: &str, value: &Value) -> Option<bool> {
    Some(match key {
        "hideTop" | "hideBottom" => whole(value, 0, 50),
        "revealCursor" | "titleBar" | "cursorBlink" => value.is_boolean(),
        "padding" => within(value, 0.0, 200.0),
        "opacity" => within(value, 0.2, 1.0),
        "backgroundImageOpacity" => within(value, 0.0, 1.0),
        "backgroundImage" | "fontFamily" | "colorScheme" => value.is_string(),
        "fontSize" => within(value, 6.0, 72.0),
        "lineHeight" => within(value, 1.0, 3.0),
        "cursorStyle" => matches!(value.as_str(), Some("bar" | "block" | "underline")),
        "scrollback" => within(value, 0.0, 1_000_000.0),
        _ => return None,
    })
}

fn window_rule(key: &str, value: &Value) -> Option<bool> {
    match key {
        "cols" => Some(whole(value, 40, 500)),
        "rows" => Some(whole(value, 5, 200)),
        _ => None,
    }
}

fn behavior_rule(key: &str, value: &Value) -> Option<bool> {
    matches!(key, "restoreTabs" | "notifications").then(|| value.is_boolean())
}

fn launch_rule(key: &str, value: &Value) -> Option<bool> {
    Some(match key {
        "command" => value.as_str().is_some_and(|text| !text.is_empty()),
        "args" => value.as_array().is_some_and(|items| items.iter().all(Value::is_string)),
        "cwd" | "icon" => value.is_string(),
        "env" => value.as_object().is_some_and(|items| items.values().all(Value::is_string)),
        "appearance" => true,
        _ => return None,
    })
}

fn color(value: &Value) -> Option<u32> {
    let digits = value.as_str()?.strip_prefix('#')?;
    (digits.len() == 6 && digits.bytes().all(|byte| byte.is_ascii_hexdigit()))
        .then(|| u32::from_str_radix(digits, 16).ok())?
}

/// Copies the valid values of `source` over those in `target`.
fn merge(target: &mut Object, source: Option<&Value>, path: &str, errors: &mut Vec<String>, rule: Rule) {
    let Some(source) = source else { return };
    let Some(source) = source.as_object() else {
        errors.push(format!("{path} must be an object"));
        return;
    };
    for (key, value) in source {
        match rule(key, value) {
            None => errors.push(format!("{path}.{key} is not a known setting")),
            Some(false) => errors.push(format!("{path}.{key} has an invalid value: {value}")),
            Some(true) => {
                target.insert(key.clone(), value.clone());
            }
        }
    }
}

pub fn expand_env(text: &str, env: &dyn Fn(&str) -> Option<String>) -> String {
    let mut result = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('%') {
        result.push_str(before);
        match after.split_once('%') {
            Some((name, tail)) if !name.is_empty() => {
                match env(name) {
                    Some(value) => result.push_str(&value),
                    None => result.push_str(&format!("%{name}%")),
                }
                rest = tail;
            }
            _ => {
                result.push('%');
                rest = after;
            }
        }
    }
    result + rest
}

pub struct Config {
    pub file: PathBuf,
    defaults: Object,
    user: Object,
    source: String,
    parse_error: Option<String>,
}

fn parse(source: &str) -> Result<Object, String> {
    match serde_json::from_str(source).map_err(|error| error.to_string())? {
        Value::Object(object) => Ok(object),
        _ => Err("the top level must be an object".into()),
    }
}

impl Config {
    /// Creates the file with the default settings when it does not exist.
    pub fn open(file: &Path) -> std::io::Result<Self> {
        if !file.exists() {
            if let Some(folder) = file.parent() {
                std::fs::create_dir_all(folder)?;
            }
            std::fs::write(file, DEFAULTS)?;
        }
        let mut config = Self::from_source("{}");
        config.file = file.into();
        config.reload();
        Ok(config)
    }

    fn from_source(source: &str) -> Self {
        let defaults = parse(DEFAULTS).expect("the shipped config is valid");
        let mut config =
            Self { file: PathBuf::new(), defaults, user: Object::new(), source: String::new(), parse_error: None };
        config.accept(source.into());
        config
    }

    /// Returns whether the file has changed. A broken file keeps the last good settings.
    pub fn reload(&mut self) -> bool {
        match std::fs::read_to_string(&self.file) {
            Ok(source) if source == self.source => false,
            Ok(source) => {
                self.accept(source);
                true
            }
            Err(error) => {
                let message = Some(format!("config.json: {error}"));
                let changed = self.parse_error != message;
                self.parse_error = message;
                changed
            }
        }
    }

    fn accept(&mut self, source: String) {
        match parse(source.trim_start_matches('\u{feff}')) {
            Ok(user) => {
                self.user = user;
                self.parse_error = None;
            }
            Err(error) => self.parse_error = Some(format!("config.json: {error}")),
        }
        self.source = source;
    }

    fn profile_map(&self) -> &Object {
        let user = self.user.get("profiles").and_then(Value::as_object);
        user.unwrap_or_else(|| self.defaults["profiles"].as_object().expect("defaults have profiles"))
    }

    pub fn profiles(&self) -> Vec<String> {
        self.profile_map().keys().cloned().collect()
    }

    pub fn resolve(&self, requested: Option<&str>) -> Settings {
        self.resolve_with(requested, &|name| std::env::var(name).ok())
    }

    fn resolve_with(&self, requested: Option<&str>, env: &dyn Fn(&str) -> Option<String>) -> Settings {
        let mut errors: Vec<String> = self.parse_error.iter().cloned().collect();
        let default_name = self.defaults["defaultProfile"].as_str().expect("defaults name a profile");
        let default_profile = &self.defaults["profiles"][default_name];
        let name = requested
            .or_else(|| self.user.get("defaultProfile").and_then(Value::as_str).filter(|name| !name.is_empty()))
            .unwrap_or(default_name);
        let profile = self.profile_map().get(name).filter(|profile| profile.is_object()).unwrap_or_else(|| {
            errors.push(format!("profile \"{name}\" does not exist"));
            default_profile
        });
        let path = format!("profiles.{name}");

        let mut launch = Object::new();
        merge(&mut launch, Some(profile), &path, &mut errors, launch_rule);
        if !launch.contains_key("command") {
            errors.push(format!("{path}.command is missing"));
            launch.insert("command".into(), default_profile["command"].clone());
        }
        let text = |key: &str| expand_env(launch.get(key).and_then(Value::as_str).unwrap_or_default(), env);
        let strings = |value: &Value| value.as_str().unwrap_or_default().to_owned();
        let launch = Launch {
            command: text("command"),
            cwd: text("cwd"),
            args: launch.get("args").and_then(Value::as_array).into_iter().flatten().map(strings).collect(),
            env: launch
                .get("env")
                .and_then(Value::as_object)
                .into_iter()
                .flatten()
                .map(|(name, value)| (name.clone(), strings(value)))
                .collect(),
        };

        let section = |name: &str| self.defaults[name].as_object().expect("defaults have every section").clone();
        let mut appearance = section("appearance");
        merge(&mut appearance, self.user.get("appearance"), "appearance", &mut errors, appearance_rule);
        let own = profile.get("appearance");
        merge(&mut appearance, own, &format!("{path}.appearance"), &mut errors, appearance_rule);
        let mut window = section("window");
        merge(&mut window, self.user.get("window"), "window", &mut errors, window_rule);
        let mut behavior = section("behavior");
        merge(&mut behavior, self.user.get("behavior"), "behavior", &mut errors, behavior_rule);

        let schemes = &self.defaults["colorSchemes"];
        let mut colors = schemes[self.defaults["appearance"]["colorScheme"].as_str().unwrap_or_default()]
            .as_object()
            .expect("the default color scheme exists")
            .clone();
        let scheme_name = appearance["colorScheme"].as_str().unwrap_or_default().to_owned();
        let scheme =
            self.user.get("colorSchemes").and_then(|own| own.get(&scheme_name)).or_else(|| schemes.get(&scheme_name));
        if scheme.is_none() {
            errors.push(format!("color scheme \"{scheme_name}\" does not exist"));
        }
        let scheme_path = format!("colorSchemes.{scheme_name}");
        merge(&mut colors, scheme, &scheme_path, &mut errors, |_, value| Some(color(value).is_some()));

        let mut keys = section("keys");
        merge(&mut keys, self.user.get("keys"), "keys", &mut errors, |_, value| Some(value.is_string()));
        keys.retain(|key, _| {
            let known = self.defaults["keys"].get(key).is_some();
            if !known {
                errors.push(format!("keys.{key} is not a known setting"));
            }
            known
        });

        Settings {
            profile: name.into(),
            launch,
            window: serde_json::from_value(Value::Object(window)).expect("window settings were checked"),
            restore_tabs: behavior["restoreTabs"].as_bool().unwrap_or(true),
            notifications: behavior["notifications"].as_bool().unwrap_or(false),
            appearance: serde_json::from_value(Value::Object(appearance)).expect("appearance settings were checked"),
            colors: colors.iter().filter_map(|(name, value)| Some((name.clone(), color(value)?))).collect(),
            keys: keys.iter().map(|(name, value)| (name.clone(), strings(value))).collect(),
            errors,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn resolve(user: &str, profile: Option<&str>) -> Settings {
        Config::from_source(user).resolve_with(profile, &|name| (name == "HOME").then(|| "C:\\me".into()))
    }

    #[test]
    fn the_shipped_config_resolves_without_errors_for_every_profile() {
        for name in Config::from_source(DEFAULTS).profiles() {
            assert_eq!(resolve(DEFAULTS, Some(&name)).errors, [""; 0]);
        }
        assert_eq!(resolve("{}", Some("claude")).appearance.hide_bottom, 2);
    }

    #[test]
    fn profile_appearance_overrides_the_shared_appearance() {
        let user = r#"{"appearance":{"hideTop":1,"fontSize":18},
            "profiles":{"a":{"command":"a.exe","appearance":{"hideTop":3}}}}"#;
        let appearance = resolve(user, Some("a")).appearance;
        assert_eq!((appearance.hide_top, appearance.font_size, appearance.padding), (3, 18.0, 8.0));
    }

    #[test]
    fn invalid_values_are_reported_and_replaced_by_defaults() {
        let settings = resolve(r#"{"appearance":{"hideTop":-1,"nope":1},"window":{"cols":100,"rows":1}}"#, None);
        assert_eq!(settings.appearance.hide_top, 0);
        assert_eq!(settings.window, WindowSize { cols: 100, rows: 34 });
        assert_eq!(settings.errors.len(), 3);
    }

    #[test]
    fn a_missing_profile_or_color_scheme_is_reported() {
        let settings = resolve(r#"{"appearance":{"colorScheme":"gone"}}"#, Some("gone"));
        assert_eq!(settings.launch.command, "pwsh.exe");
        assert_eq!(settings.errors.len(), 2);
    }

    #[test]
    fn environment_variables_are_expanded() {
        let user = r#"{"profiles":{"a":{"command":"%HOME%\\a.exe","cwd":"%MISSING% 5%"}}}"#;
        let launch = resolve(user, Some("a")).launch;
        assert_eq!((launch.command.as_str(), launch.cwd.as_str()), ("C:\\me\\a.exe", "%MISSING% 5%"));
    }

    #[test]
    fn a_broken_file_keeps_the_last_good_settings() {
        let mut config = Config::from_source(r#"{"appearance":{"fontSize":20}}"#);
        config.accept("{ bad".into());
        let settings = config.resolve(None);
        assert_eq!(settings.appearance.font_size, 20.0);
        assert_eq!(settings.errors.len(), 1);
    }
}

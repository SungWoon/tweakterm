use std::path::PathBuf;

#[derive(Debug, Default, PartialEq)]
pub struct Options {
    pub profile: Option<String>,
    pub cwd: Option<PathBuf>,
    pub default_cwd: Option<PathBuf>,
    pub config: Option<PathBuf>,
    /// Add (or remove) the start menu entry and the "tw" command, then quit.
    pub register: Option<bool>,
}

impl Options {
    /// Without either option the previous tabs come back and nothing else is opened.
    pub fn asks_for_tab(&self) -> bool {
        self.profile.is_some() || self.cwd.is_some()
    }
}

pub fn parse(mut args: impl Iterator<Item = String>) -> Result<Options, String> {
    let mut options = Options::default();
    while let Some(name) = args.next() {
        let mut value = || args.next().ok_or(format!("{name} needs a value"));
        match name.as_str() {
            "--profile" | "-p" => options.profile = Some(value()?),
            "--cwd" => options.cwd = Some(value()?.into()),
            "--default-cwd" => options.default_cwd = Some(value()?.into()),
            "--register" => options.register = Some(true),
            "--unregister" => options.register = Some(false),
            "--config" => options.config = Some(value()?.into()),
            _ => return Err(format!("unknown option {name}")),
        }
    }
    Ok(options)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(args: &[&str]) -> Result<Options, String> {
        parse(args.iter().map(|arg| arg.to_string()))
    }

    #[test]
    fn only_an_explicit_folder_or_profile_asks_for_a_tab() {
        assert!(!parsed(&[]).unwrap().asks_for_tab());
        assert!(!parsed(&["--default-cwd", "C:\\home"]).unwrap().asks_for_tab());
        assert!(parsed(&["-p", "claude"]).unwrap().asks_for_tab());
        assert!(parsed(&["--cwd"]).is_err());
        assert!(parsed(&["--nope", "1"]).is_err());
    }
}

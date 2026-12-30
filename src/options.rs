use std::path::PathBuf;

#[derive(Debug, PartialEq)]
pub struct Options {
    pub hide_top: usize,
    pub hide_bottom: usize,
    pub font_size: f32,
    pub cwd: Option<PathBuf>,
    pub command: Vec<String>,
}

/// Everything after the options is the command to run.
pub fn parse(args: impl Iterator<Item = String>) -> Result<Options, String> {
    let mut args = args.peekable();
    let mut options = Options {
        hide_top: 0,
        hide_bottom: 0,
        font_size: 14.0,
        cwd: None,
        command: vec!["pwsh.exe".into(), "-NoLogo".into()],
    };
    while let Some(name) = args.next_if(|arg| arg.starts_with("--")) {
        let value = args.next().ok_or(format!("{name} needs a value"))?;
        let invalid = |_| format!("{name}: {value} is not valid");
        match name.as_str() {
            "--hide-top" => options.hide_top = value.parse::<u8>().map_err(invalid)?.into(),
            "--hide-bottom" => options.hide_bottom = value.parse::<u8>().map_err(invalid)?.into(),
            "--font-size" => options.font_size = value.parse::<u8>().map_err(invalid)?.clamp(6, 72).into(),
            "--cwd" => options.cwd = Some(value.into()),
            _ => return Err(format!("unknown option {name}")),
        }
    }
    if args.peek().is_some() {
        options.command = args.collect();
    }
    Ok(options)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_come_before_the_command() {
        let args = ["--hide-bottom", "2", "claude.exe", "--resume"].map(String::from);
        let options = parse(args.into_iter()).unwrap();
        assert_eq!(options.hide_bottom, 2);
        assert_eq!(options.command, ["claude.exe", "--resume"]);
        assert!(parse(["--hide-top", "x"].map(String::from).into_iter()).is_err());
    }
}

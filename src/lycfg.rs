//! ly.cfg parser — configuration for the ly TTY display manager.
//!
//! Format: `key = value` lines, `#` comments, blank lines ignored.
//! Values may be quoted; `;` is not a comment char in ly.cfg.
//!
//! Notable keys: `anim`, `inner_color`, `outer_color`, `target_fps`,
//! `gap`, `margin`, `box_size`, `inner_size`, `outer_size`,
//! `per_monitor_bg`, `user_bg`, `cmd` (session command).

/// Errors parsing ly.cfg.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LyError {
    /// Line is neither `key = value` nor comment/blank
    BadLine(usize, String),
    /// Empty or missing key
    EmptyKey(usize),
    /// Duplicate key (ly uses last-wins; we keep first like .desktop? — ly
    /// actually allows repeats for lists; here we reject true dup keys)
    DuplicateKey(String),
    /// `cmd` missing — no session to launch
    NoSessionCmd,
    /// `anim` value not in the known animation set
    BadAnim(String),
    /// numeric key with non-numeric value
    BadNumber(String, String),
}

impl std::fmt::Display for LyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BadLine(n, l) => write!(f, "line {n}: not 'key = value': {l:?}"),
            Self::EmptyKey(n) => write!(f, "line {n}: empty key"),
            Self::DuplicateKey(k) => write!(f, "duplicate key '{k}'"),
            Self::NoSessionCmd => write!(f, "no 'cmd' key — no session command configured"),
            Self::BadAnim(a) => write!(f, "unknown anim '{a}'"),
            Self::BadNumber(k, v) => write!(f, "'{k}' expects a number, got '{v}'"),
        }
    }
}

impl std::error::Error for LyError {}

/// Known ly animations.
pub const ANIMS: &[&str] = &[
    "true", "shake", "fade", "grow", "center", "zoom", "none", "circle", "slide", "bubbles",
    "scan", "smoke", "rain", "plasma", "snow",
];

/// Numeric keys in ly.cfg.
const NUMERIC_KEYS: &[&str] = &[
    "target_fps",
    "gap",
    "margin",
    "box_size",
    "inner_size",
    "outer_size",
];

/// Parsed ly.cfg — ordered key/value pairs (ly.cfg is order-insensitive
/// but we preserve file order for faithful rendering).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LyConfig {
    pairs: Vec<(String, String)>,
}

fn strip_comment(line: &str) -> &str {
    match line.find('#') {
        Some(i) if i == 0 || line.as_bytes()[i - 1].is_ascii_whitespace() => &line[..i],
        _ => line,
    }
}

fn unquote(v: &str) -> String {
    let v = v.trim();
    if v.len() >= 2 && v.starts_with('"') && v.ends_with('"') {
        v[1..v.len() - 1].to_string()
    } else {
        v.to_string()
    }
}

/// Parse ly.cfg text.
pub fn parse(text: &str) -> Result<LyConfig, LyError> {
    let mut cfg = LyConfig::default();
    for (idx, raw) in text.lines().enumerate() {
        let lineno = idx + 1;
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            return Err(LyError::BadLine(lineno, line.to_string()));
        };
        let key = k.trim().to_string();
        if key.is_empty() {
            return Err(LyError::EmptyKey(lineno));
        }
        if cfg.get(&key).is_some() {
            return Err(LyError::DuplicateKey(key));
        }
        cfg.pairs.push((key, unquote(v)));
    }
    Ok(cfg)
}

/// Semantic validation: known anim, numeric fields numeric, cmd present
/// (unless `validate_cmd` is false for session-fragment files).
pub fn validate(cfg: &LyConfig, require_cmd: bool) -> Result<(), LyError> {
    if require_cmd && cfg.get("cmd").is_none() {
        return Err(LyError::NoSessionCmd);
    }
    if let Some(anim) = cfg.get("anim") {
        if !ANIMS.contains(&anim.as_str()) {
            return Err(LyError::BadAnim(anim.clone()));
        }
    }
    for k in NUMERIC_KEYS {
        if let Some(v) = cfg.get(k) {
            if v.parse::<f64>().is_err() {
                return Err(LyError::BadNumber(k.to_string(), v.clone()));
            }
        }
    }
    Ok(())
}

impl LyConfig {
    /// Get a value by key.
    pub fn get(&self, key: &str) -> Option<String> {
        self.pairs
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.clone())
    }

    /// Iterate (key, value) in file order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.pairs.iter().map(|(k, v)| (k.as_str(), v.as_str()))
    }

    /// Number of keys.
    pub fn len(&self) -> usize {
        self.pairs.len()
    }

    /// Whether the config has no keys.
    pub fn is_empty(&self) -> bool {
        self.pairs.is_empty()
    }

    /// Render back to ly.cfg text.
    pub fn render(&self) -> String {
        let mut out = String::new();
        for (k, v) in &self.pairs {
            out.push_str(&format!("{k} = {v}\n"));
        }
        out
    }

    /// Load + validate a ly.cfg file. `require_cmd=false` for files that
    /// only carry theme/anim settings.
    pub fn load(path: &std::path::Path, require_cmd: bool) -> Result<Self, LyError> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| LyError::BadLine(0, format!("{}: {e}", path.display())))?;
        let cfg = parse(&text)?;
        validate(&cfg, require_cmd)?;
        Ok(cfg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
# ly config
anim = true
inner_color = 7,0,0,0
outer_color = 0,0,0,0
target_fps = 60
gap = 40
margin = 10
cmd = /usr/bin/start-hyprland
"#;

    #[test]
    fn parses_sample() {
        let cfg = parse(SAMPLE).unwrap();
        assert_eq!(cfg.get("anim").unwrap(), "true");
        assert_eq!(cfg.get("cmd").unwrap(), "/usr/bin/start-hyprland");
        assert_eq!(cfg.get("target_fps").unwrap(), "60");
        assert_eq!(cfg.len(), 7);
        validate(&cfg, true).unwrap();
    }

    #[test]
    fn render_roundtrip() {
        let cfg = parse(SAMPLE).unwrap();
        let text = cfg.render();
        let cfg2 = parse(&text).unwrap();
        assert_eq!(cfg, cfg2);
    }

    #[test]
    fn rejects_bad() {
        assert!(parse("not a pair\n").is_err());
        assert!(parse("anim = true\nanim = false\n").is_err()); // dup
        assert!(parse("= value\n").is_err()); // empty key
        let no_cmd = parse("anim = true\n").unwrap();
        assert!(validate(&no_cmd, true).is_err());
        assert!(validate(&no_cmd, false).is_ok());
        let bad_anim = parse("anim = bogus\ncmd = x\n").unwrap();
        assert!(validate(&bad_anim, true).is_err());
        let bad_num = parse("gap = abc\ncmd = x\n").unwrap();
        assert!(validate(&bad_num, true).is_err());
    }

    #[test]
    fn quoted_values() {
        let cfg = parse("cmd = \"/usr/bin/my session\"\n").unwrap();
        assert_eq!(cfg.get("cmd").unwrap(), "/usr/bin/my session");
    }
}

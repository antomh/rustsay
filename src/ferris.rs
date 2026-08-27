use crate::Opts;

const SHELL: &str = "    _~^~^~_";
const BODY: &str = "\\) /  o o  \\ (/";
const MOUTH: &str = "  '_   \u{ac}   _'";
const BOTTOM: &str = "  / '-----' \\";

/// The `$eyes`/`$tongue` values, computed from `-e`/`-T` and the mood flags
/// in the same fixed order the Perl original applies them (`-b -d -g -p
/// -s -t -w -y`, each overriding the previous).
pub fn face(opts: &Opts) -> (String, String) {
    let mut eyes = truncate2(&opts.eyes).to_string();
    let mut tongue = truncate2(&opts.tongue).to_string();

    if opts.borg {
        eyes = "==".into();
    }
    if opts.dead {
        eyes = "xx".into();
        tongue = "U ".into();
    }
    if opts.greedy {
        eyes = "$$".into();
    }
    if opts.paranoid {
        eyes = "@@".into();
    }
    if opts.stoned {
        eyes = "**".into();
        tongue = "U ".into();
    }
    if opts.tired {
        eyes = "--".into();
    }
    if opts.wired {
        eyes = "OO".into();
    }
    if opts.young {
        eyes = "..".into();
    }

    (eyes, tongue)
}

fn truncate2(s: &str) -> String {
    s.chars().take(2).collect()
}

/// Known cowfile names mapped to our single built-in Ferris art.
pub fn has_cow(name: &str) -> bool {
    matches!(name, "default" | "default.cow" | "ferris" | "ferris.cow")
}

/// Names reported by `-l`.
pub fn cowfiles() -> &'static [&'static str] {
    &["default"]
}

/// Render the crab. The leading `\` is cowsay's speech tail (`$thoughts`);
/// the `o o` eyes are replaced by the (2-char) eye string, and a non-blank
/// tongue is shown poking out under the mouth.
pub fn render(eyes: &str, tongue: &str) -> String {
    let mut it = eyes.chars();
    let l = it.next().unwrap_or('o');
    let r = it.next().unwrap_or('o');
    let body = BODY.replacen("o o", &format!("{l} {r}"), 1);

    let mut out = String::from("        \\\n");
    out.push_str(SHELL);
    out.push('\n');
    out.push_str(&body);
    out.push('\n');
    out.push_str(MOUTH);
    out.push('\n');
    out.push_str(BOTTOM);
    out.push('\n');

    if tongue.chars().any(|c| c != ' ') {
        out.push_str(&format!("       {tongue}\n"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts() -> Opts {
        Opts::default()
    }

    #[test]
    fn default_face() {
        assert_eq!(face(&opts()), ("oo".to_string(), "  ".to_string()));
    }

    #[test]
    fn mood_order_last_wins() {
        let mut o = opts();
        o.dead = true;
        o.stoned = true;
        assert_eq!(face(&o), ("**".to_string(), "U ".to_string()));
    }

    #[test]
    fn borg_sets_eyes_only() {
        let mut o = opts();
        o.borg = true;
        assert_eq!(face(&o), ("==".to_string(), "  ".to_string()));
    }

    #[test]
    fn custom_eyes_are_truncated() {
        let mut o = opts();
        o.eyes = "abc".into();
        assert_eq!(face(&o).0, "ab");
    }

    #[test]
    fn moods_override_custom_eyes() {
        let mut o = opts();
        o.eyes = "QQ".into();
        o.young = true;
        assert_eq!(face(&o).0, "..");
    }

    #[test]
    fn eye_substitution() {
        assert_eq!(
            render("xx", "  "),
            "        \\\n    _~^~^~_\n\\) /  x x  \\ (/\n  '_   \u{ac}   _'\n  / '-----' \\\n"
        );
    }

    #[test]
    fn dead_tongue_is_rendered() {
        assert_eq!(
            render("xx", "U "),
            "        \\\n    _~^~^~_\n\\) /  x x  \\ (/\n  '_   \u{ac}   _'\n  / '-----' \\\n       U \n"
        );
    }

    #[test]
    fn cowfile_lookup() {
        assert!(has_cow("default"));
        assert!(has_cow("ferris.cow"));
        assert!(!has_cow("viper"));
    }
}

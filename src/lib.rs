pub mod args;
pub mod balloon;
pub mod ferris;
pub mod text;

#[derive(Debug, Clone)]
pub struct Opts {
    pub width: usize,
    pub wrap: bool,
    pub eyes: String,
    pub tongue: String,
    pub cow: String,
    pub list: bool,
    pub help: bool,
    pub borg: bool,
    pub dead: bool,
    pub greedy: bool,
    pub paranoid: bool,
    pub stoned: bool,
    pub tired: bool,
    pub wired: bool,
    pub young: bool,
}

impl Default for Opts {
    fn default() -> Self {
        Opts {
            width: 40,
            wrap: true,
            eyes: "oo".into(),
            tongue: "  ".into(),
            cow: "default.cow".into(),
            list: false,
            help: false,
            borg: false,
            dead: false,
            greedy: false,
            paranoid: false,
            stoned: false,
            tired: false,
            wired: false,
            young: false,
        }
    }
}

/// Render the whole picture (balloon + crab) from the already-slurped input
/// lines. Pure function, used directly by unit tests and `main`.
pub fn render(lines: &[String], opts: &Opts) -> String {
    let (eyes, tongue) = ferris::face(opts);
    let mut out = balloon::build(&text::prepare(lines, opts));
    out.push_str(&ferris::render(&eyes, &tongue));
    out
}

pub const PROGNAME: &str = "rustsay";
pub const VERSION: &str = "0.1.0";

pub fn usage() -> String {
    format!(
        "{PROGNAME} version {VERSION}\n\
         Usage: {PROGNAME} [-bdgpstwy] [-h] [-e eyes] [-f cowfile]\n\
         \x20          [-l] [-n] [-T tongue] [-W wrapcolumn] [message]\n"
    )
}

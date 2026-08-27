use std::fmt;

use crate::Opts;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    UnknownOption(char),
    MissingArgument(char),
    InvalidWidth(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::UnknownOption(c) => write!(f, "Unknown option: {c}"),
            Error::MissingArgument(c) => write!(f, "No value for option: {c}"),
            Error::InvalidWidth(w) => write!(f, "Argument \"{w}\" isn't numeric"),
        }
    }
}

const NO_ARG: [char; 13] = [
    'b', 'd', 'g', 'h', 'l', 'L', 'n', 'N', 'p', 's', 't', 'w', 'y',
];
const WITH_ARG: [char; 4] = ['e', 'f', 'T', 'W'];

/// Getopt-style parser for the option spec `bde:f:ghlLnNpstT:wW:y`.
///
/// Like Perl's `Getopt::Std`: options may be bundled (`-bd`), interleaved
/// with positional arguments, `--` ends option processing, and unknown or
/// unterminated options produce warnings that do not abort the run.
pub fn parse(args: &[String]) -> (Opts, Vec<String>, Vec<Error>) {
    let mut opts = Opts::default();
    let mut rest: Vec<String> = Vec::new();
    let mut errors: Vec<Error> = Vec::new();

    let mut it = args.iter().peekable();
    let mut only_positional = false;

    while let Some(arg) = it.next() {
        if only_positional || arg == "--" {
            if arg == "--" {
                only_positional = true;
                continue;
            }
            rest.push(arg.clone());
            continue;
        }

        if arg.len() > 1 && arg.starts_with('-') {
            let mut chars = arg[1..].chars();
            while let Some(c) = chars.next() {
                if NO_ARG.contains(&c) {
                    apply_no_arg(&mut opts, c);
                    continue;
                }
                if WITH_ARG.contains(&c) {
                    let rest_of_token: String = chars.as_str().to_string();
                    let value = if rest_of_token.is_empty() {
                        match it.peek() {
                            Some(_) => it.next().unwrap().clone(),
                            None => {
                                errors.push(Error::MissingArgument(c));
                                break;
                            }
                        }
                    } else {
                        rest_of_token
                    };
                    apply_with_arg(&mut opts, c, &value, &mut errors);
                    chars = "".chars();
                } else {
                    errors.push(Error::UnknownOption(c));
                }
            }
        } else {
            rest.push(arg.clone());
        }
    }

    (opts, rest, errors)
}

fn apply_no_arg(opts: &mut Opts, c: char) {
    match c {
        'b' => opts.borg = true,
        'd' => opts.dead = true,
        'g' => opts.greedy = true,
        'h' => opts.help = true,
        'l' => opts.list = true,
        'n' | 'N' => opts.wrap = false,
        'p' => opts.paranoid = true,
        's' => opts.stoned = true,
        't' => opts.tired = true,
        'w' => opts.wired = true,
        'y' => opts.young = true,
        _ => { /* legacy -L */ }
    }
}

fn apply_with_arg(opts: &mut Opts, c: char, value: &str, errors: &mut Vec<Error>) {
    match c {
        'e' => opts.eyes = value.to_string(),
        'T' => opts.tongue = value.to_string(),
        'f' => opts.cow = value.to_string(),
        'W' => match value.parse::<usize>() {
            Ok(w) => opts.width = w,
            Err(_) => {
                // Perl would assign the string to a numeric context and get 0.
                opts.width = 0;
                errors.push(Error::InvalidWidth(value.to_string()));
            }
        },
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(a: &[&str]) -> (Opts, Vec<String>, Vec<Error>) {
        let v: Vec<String> = a.iter().map(|s| s.to_string()).collect();
        parse(&v)
    }

    #[test]
    fn no_args() {
        let (o, m, e) = p(&[]);
        assert_eq!(o.width, 40);
        assert!(o.wrap);
        assert!(m.is_empty());
        assert!(e.is_empty());
    }

    #[test]
    fn positional_message() {
        let (_, m, e) = p(&["hello", "world"]);
        assert_eq!(m, vec!["hello", "world"]);
        assert!(e.is_empty());
    }

    #[test]
    fn bundled_and_attached() {
        let (o, m, _) = p(&["-bd", "-eox", "hi"]);
        assert!(o.borg);
        assert!(o.dead);
        assert_eq!(o.eyes, "ox");
        assert_eq!(m, vec!["hi"]);
    }

    #[test]
    fn separated_argument() {
        let (o, m, _) = p(&["-W", "12", "msg"]);
        assert_eq!(o.width, 12);
        assert_eq!(m, vec!["msg"]);
    }

    #[test]
    fn w_attached_value() {
        let (o, _, _) = p(&["-W12"]);
        assert_eq!(o.width, 12);
    }

    #[test]
    fn interleaved_options_and_args() {
        let (o, m, e) = p(&["one", "-Wy", "two"]);
        assert_eq!(o.width, 0);
        assert_eq!(m, vec!["one", "two"]);
        assert_eq!(e, vec![Error::InvalidWidth("y".into())]);
    }

    #[test]
    fn double_dash_stops_options() {
        let (o, m, e) = p(&["-g", "--", "-b"]);
        assert!(o.greedy);
        assert!(!o.borg);
        assert_eq!(m, vec!["-b"]);
        assert!(e.is_empty());
    }

    #[test]
    fn unknown_option_warns_and_continues() {
        let (o, m, e) = p(&["-x", "msg"]);
        assert_eq!(e, vec![Error::UnknownOption('x')]);
        assert_eq!(m, vec!["msg"]);
        assert!(o.wrap);
    }

    #[test]
    fn missing_argument_at_end() {
        let (o, m, e) = p(&["msg", "-e"]);
        assert_eq!(o.eyes, "oo");
        assert_eq!(m, vec!["msg"]);
        assert_eq!(e, vec![Error::MissingArgument('e')]);
    }

    #[test]
    fn lone_dash_is_positional() {
        let (_, m, _) = p(&["-"]);
        assert_eq!(m, vec!["-"]);
    }

    #[test]
    fn legacy_flags_are_noops() {
        let (o, _, _) = p(&["-N", "-L"]);
        assert!(!o.wrap);
    }
}

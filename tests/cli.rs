use std::process::{Command, Stdio};

fn run(args: &[&str], stdin: Option<&str>) -> (String, String, i32) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_rustsay"));
    cmd.args(args);
    cmd.stdin(Stdio::piped());
    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());
    let mut child = cmd.spawn().unwrap();
    if let Some(input) = stdin {
        use std::io::Write;
        child
            .stdin
            .as_mut()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
    }
    let out = child.wait_with_output().unwrap();
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code().unwrap_or(-1),
    )
}

const HELLO: &str = r#" _______ 
< hello >
 ------- 
        \
    _~^~^~_
\) /  o o  \ (/
  '_   ¬   _'
  / '-----' \
"#;

#[test]
fn message_from_args() {
    let (stdout, stderr, code) = run(&["hello"], None);
    assert_eq!(stdout, HELLO);
    assert!(stderr.is_empty());
    assert_eq!(code, 0);
}

#[test]
fn message_from_stdin_when_no_args() {
    let (stdout, _, code) = run(&[], Some("hello\n"));
    assert_eq!(stdout, HELLO);
    assert_eq!(code, 0);
}

#[test]
fn args_win_over_stdin() {
    let (stdout, _, _) = run(&["hello"], Some("ignored"));
    assert_eq!(stdout, HELLO);
}

#[test]
fn long_message_wraps_to_width() {
    let (stdout, _, _) = run(&["one two three four five six", "-W", "12"], None);
    assert!(stdout.contains("/ one two    \\\n"));
    assert!(stdout.contains("| three four |\n"));
    assert!(stdout.contains("\\ five six   /\n"));
}

#[test]
fn multi_line_stdin_is_wrapped_as_one_paragraph() {
    let (stdout, _, _) = run(&[], Some("first\nsecond word\n"));
    assert!(stdout.contains("< first second word >\n"));
}

#[test]
fn empty_stdin_gives_empty_bubble() {
    let (stdout, _, code) = run(&[], Some(""));
    assert!(stdout.contains("<  >\n"));
    assert_eq!(code, 0);
}

#[test]
fn custom_eyes() {
    let (stdout, _, _) = run(&["-e", "xx", "hi"], None);
    assert!(stdout.contains("\\) /  x x  \\ (/\n"));
}

#[test]
fn dead_mode_changes_eyes_and_tongue() {
    let (stdout, _, _) = run(&["-d", "hi"], None);
    assert!(stdout.contains("\\) /  x x  \\ (/\n"));
    assert!(stdout.contains("       U \n"));
}

#[test]
fn borg_eyes() {
    let (stdout, _, _) = run(&["-b", "hi"], None);
    assert!(stdout.contains("\\) /  = =  \\ (/\n"));
}

#[test]
fn bundled_flags_applied_in_order() {
    let (stdout, _, _) = run(&["-bd", "hi"], None);
    assert!(stdout.contains("\\) /  x x  \\ (/\n"));
    assert!(stdout.contains("       U \n"));
}

#[test]
fn no_wrap_expands_tabs_only() {
    let (stdout, _, code) = run(&["-n"], Some("a\tb\n"));
    assert!(stdout.contains("< a       b >\n"));
    assert_eq!(code, 0);
}

#[test]
fn no_wrap_with_args_prints_usage_and_dies() {
    let (stdout, stderr, code) = run(&["-n", "hi"], None);
    assert!(stdout.is_empty());
    assert!(stderr.contains("Usage:"));
    assert_eq!(code, 255);
}

#[test]
fn double_dash_stops_option_processing() {
    let (stdout, _, _) = run(&["--", "-b"], None);
    assert!(stdout.contains("< -b >\n"));
    assert!(!stdout.contains("= ="));
}

#[test]
fn unknown_option_warns_but_succeeds() {
    let (stdout, stderr, code) = run(&["-x", "hi"], None);
    assert!(stderr.contains("Unknown option: x"));
    assert_eq!(code, 0);
    assert!(stdout.contains("< hi >\n"));
}

#[test]
fn non_numeric_width_warns() {
    let (stdout, stderr, code) = run(&["-W", "abc", "a b c"], None);
    assert!(stderr.contains("isn't numeric"));
    assert_eq!(code, 0);
    assert!(stdout.contains("/ a \\\n"));
    assert!(stdout.contains("\\ c /\n"));
}

#[test]
fn help_prints_usage_to_stderr() {
    let (stdout, stderr, code) = run(&["-h"], None);
    assert!(stdout.is_empty());
    assert!(stderr.contains("Usage:"));
    assert_eq!(code, 255);
}

#[test]
fn list_lists_builtin_cowfile() {
    let (stdout, _, code) = run(&["-l"], None);
    assert!(stdout.contains("default"));
    assert_eq!(code, 0);
}

#[test]
fn missing_cowfile_dies() {
    let (stdout, stderr, code) = run(&["-f", "bogus", "hi"], None);
    assert!(stdout.is_empty());
    assert!(stderr.contains("Could not find bogus cowfile!"));
    assert_eq!(code, 255);
}

#[test]
fn ferris_cowfile_is_accepted() {
    let (stdout, _, code) = run(&["-f", "ferris", "hi"], None);
    assert!(stdout.contains("< hi >\n"));
    assert_eq!(code, 0);
}

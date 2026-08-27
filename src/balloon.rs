/// Build the speech balloon, byte-for-byte matching cowsay's
/// `construct_balloon` (say mode, so the tail is always `\`).
///
/// For an empty message this produces an empty `<  >` bubble, mirroring the
/// degenerate output of the Perl original.
pub fn build(lines: &[String]) -> String {
    let max = lines.iter().map(|l| l.len()).max().unwrap_or(0);
    let max2 = max + 2;
    let row = |b0: char, text: &str, b1: char| format!("{b0} {text:<max$} {b1}\n");

    let mut out = String::new();
    out.push_str(&format!(" {} \n", "_".repeat(max2)));

    if lines.is_empty() {
        out.push_str(&row('<', "", '>'));
    } else if lines.len() == 1 {
        out.push_str(&row('<', &lines[0], '>'));
    } else {
        let last = lines.len() - 1;
        out.push_str(&row('/', &lines[0], '\\'));
        for l in &lines[1..last] {
            out.push_str(&row('|', l, '|'));
        }
        out.push_str(&row('\\', &lines[last], '/'));
    }

    out.push_str(&format!(" {} \n", "-".repeat(max2)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn single_line() {
        let out = build(&s(&["hello"]));
        assert_eq!(out, " _______ \n< hello >\n ------- \n");
    }

    #[test]
    fn two_lines_uses_slash_borders() {
        let out = build(&s(&["hello", "world"]));
        assert_eq!(out, " _______ \n/ hello \\\n\\ world /\n ------- \n");
    }

    #[test]
    fn long_lines_are_padded() {
        let out = build(&s(&["ab", "cdef"]));
        assert_eq!(out, " ______ \n/ ab   \\\n\\ cdef /\n ------ \n");
    }

    #[test]
    fn empty_message() {
        let out = build(&s(&[]));
        assert_eq!(out, " __ \n<  >\n -- \n");
    }

    #[test]
    fn bottom_border_matches_underscores() {
        for l in &[1usize, 7, 40] {
            let text: Vec<String> = vec!["x".repeat(*l)];
            let out = build(&text);
            assert!(out.starts_with(&format!(" {} \n", "_".repeat(l + 2))));
            assert!(out.contains(&format!(" {} \n", "-".repeat(l + 2))));
        }
    }
}

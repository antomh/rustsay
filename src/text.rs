use crate::Opts;

/// Emulate Perl's `Text::Wrap::fill("", "", text)` followed by `split("\n")`,
/// with column width `columns`.
///
/// Behavior (matching cowsay's `$Text::Wrap::columns = -W`):
/// * text is split into paragraphs on runs of two or more newlines;
/// * within a paragraph every whitespace run collapses to a single space;
/// * words are greedily packed into lines of at most `columns` chars;
/// * a word longer than `columns` is placed on its own line, not split.
pub fn fill(text: &str, columns: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for para in text.split("\n\n") {
        let words: Vec<&str> = para.split_whitespace().collect();
        if words.is_empty() {
            out.push(String::new());
            continue;
        }
        let mut line = String::new();
        for word in words {
            if line.is_empty() {
                line.push_str(word);
            } else if line.len() + 1 + word.len() <= columns {
                line.push(' ');
                line.push_str(word);
            } else {
                out.push(std::mem::take(&mut line));
                line.push_str(word);
            }
        }
        out.push(line);
    }
    out
}

/// Expand tab characters to spaces using 8-column tab stops, as Perl's
/// `Text::Tabs::expand` does for the `-n` (no wrap) mode.
pub fn expand_tabs(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut col = 0usize;
    for ch in line.chars() {
        if ch == '\t' {
            let n = 8 - (col % 8);
            for _ in 0..n {
                out.push(' ');
            }
            col += n;
        } else {
            out.push(ch);
            col += 1;
        }
    }
    out
}

/// Turn the slurped input (per-line `Vec<String>`) into the balloon's text
/// lines, honoring `-W`/`-n` exactly like cowsay: normal mode runs the whole
/// input through `fill` (whitespace collapsing + wrapping), `-n` mode only
/// expands tabs on each line.
pub fn prepare(lines: &[String], opts: &Opts) -> Vec<String> {
    if opts.wrap {
        fill(&lines.join("\n"), opts.width)
    } else {
        lines.iter().map(|l| expand_tabs(l)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts(width: usize, wrap: bool) -> Opts {
        Opts {
            width,
            wrap,
            ..Opts::default()
        }
    }

    #[test]
    fn short_line_stays_alone() {
        assert_eq!(fill("hello", 40), vec!["hello".to_string()]);
    }

    #[test]
    fn wraps_to_columns() {
        let lines = fill("one two three four five", 10);
        assert_eq!(lines, vec!["one two", "three four", "five"]);
    }

    #[test]
    fn collapses_whitespace() {
        let lines = fill("a   b\n\tc   d", 40);
        assert_eq!(lines, vec!["a b c d"]);
    }

    #[test]
    fn long_word_gets_own_line() {
        let lines = fill("aa averylongwordbb bb", 5);
        assert_eq!(lines, vec!["aa", "averylongwordbb", "bb"]);
    }

    #[test]
    fn zero_width_splits_every_word() {
        let lines = fill("a bb ccc", 0);
        assert_eq!(lines, vec!["a", "bb", "ccc"]);
    }

    #[test]
    fn paragraphs_collapse_blank_gaps() {
        let lines = fill("aaaa\n\nbbbb", 40);
        assert_eq!(lines, vec!["aaaa", "bbbb"]);
    }

    #[test]
    fn empty_input_gives_empty_lines() {
        let lines = fill("", 40);
        assert_eq!(lines, vec![String::new()]);
    }

    #[test]
    fn tabs_expand_to_next_stop() {
        assert_eq!(expand_tabs("\ta"), "        a");
        assert_eq!(expand_tabs("ab\t"), "ab      ");
    }

    #[test]
    fn prepare_no_wrap_does_not_collapse() {
        let l = vec!["a   b".to_string(), "c".to_string()];
        assert_eq!(prepare(&l, &opts(40, false)), vec!["a   b", "c"]);
    }
}

use std::io::Read;

use rustsay::{Opts, PROGNAME, args, ferris, render, usage};

const EXIT_DIE: i32 = 255;

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(run(&argv));
}

fn run(argv: &[String]) -> i32 {
    let (opts, message, errors) = args::parse(argv);
    for e in &errors {
        eprintln!("{e}");
    }

    if opts.help {
        eprint!("{}", usage());
        return EXIT_DIE;
    }

    if opts.list {
        println!("Cow files in <builtin>:");
        for name in ferris::cowfiles() {
            println!("{name}");
        }
        return 0;
    }

    let lines = slurp(&opts, &message);
    render_all(&lines, &opts)
}

/// Mirror cowsay's `slurp_input`: no message args -> read stdin line by
/// line; message args -> join with spaces (and `-n` with args is an error,
/// exactly like the original).
fn slurp(opts: &Opts, message: &[String]) -> Vec<String> {
    if message.is_empty() {
        slurp_stdin()
    } else {
        if !opts.wrap {
            eprint!("{}", usage());
            std::process::exit(EXIT_DIE);
        }
        vec![message.join(" ")]
    }
}

fn slurp_stdin() -> Vec<String> {
    let mut buf = String::new();
    if std::io::stdin().lock().read_to_string(&mut buf).is_err() {
        return Vec::new();
    }
    if buf.is_empty() {
        return Vec::new();
    }
    if buf.ends_with('\n') {
        buf.pop();
    }
    buf.split('\n').map(|l| l.to_string()).collect()
}

fn render_all(lines: &[String], opts: &Opts) -> i32 {
    if !ferris::has_cow(&opts.cow) {
        eprintln!("{PROGNAME}: Could not find {} cowfile!", opts.cow);
        return EXIT_DIE;
    }

    print!("{}", render(lines, opts));
    0
}

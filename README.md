# rustsay

A clone of the classic `cowsay` written in Rust — with a crab **Ferris**, the
Rust mascot, instead of a cow.

> Educational project: this is a learning exercise, and the code was written
> entirely by a coding agent (opencode) together with the author.

Zero dependencies. The speech balloon is reproduced byte-for-byte from the
original `cowsay` (3.03) Perl script, including its quirks (trailing spaces on
the borders, `-n` rejecting text arguments, `die`-style exit codes).

```
 ______________________________ 
< Hello, I am Ferris the crab! >
 ------------------------------ 
        \
    _~^~^~_
\) /  o o  \ (/
  '_   ¬   _'
  / '-----' \
```

## Build & run

```sh
cargo build --release
./target/release/rustsay "Hello, world!"
```

Or directly:

```sh
cargo run -- "Hello, world!"
```

## Usage

```
Usage: rustsay [-bdgpstwy] [-h] [-e eyes] [-f cowfile]
           [-l] [-n] [-T tongue] [-W wrapcolumn] [message]
```

* If no `[message]` is given, text is read from standard input.
* Arguments (options + message) can be mixed and bundled, e.g. `-bd` or `-eoo`.
  `--` stops option processing.

### Options

| Option | Description |
| ------ | ----------- |
| `-b`   | Borg mode: eyes `==` |
| `-d`   | Dead mode: eyes `xx`, tongue `U` |
| `-g`   | Greedy mode: eyes `$$` |
| `-p`   | Paranoia mode: eyes `@@` |
| `-s`   | Stoned mode: eyes `**`, tongue `U` |
| `-t`   | Tired mode: eyes `--` |
| `-w`   | Wired mode: eyes `OO` |
| `-y`   | Young mode: eyes `..` |
| `-e`   | Custom eyes (2 characters max) |
| `-T`   | Custom tongue (2 characters max) |
| `-W`   | Wrap column width (default 40) |
| `-n`   | No wrapping (only tabs are expanded, like `cowsay -n`) |
| `-f`   | Cowfile name (only the built-in `default`/`ferris` is available) |
| `-l`   | List available cowfiles |
| `-h`   | Show usage (to stderr, exit 255 — matching the original) |

Multiple mood flags are applied in the fixed order `-b -d -g -p -s -t -w -y`,
so the last one wins, exactly like Perl's `cowsay`.

## Examples

```sh
echo "The docs are the law" | rustsay
rustsay -W 20 "Perl is dead, long live Rust"
rustsay -d "segmentation fault (core dumped)"
rustsay -b "resistance is futile"
```

### Dead mode

```
 ____________ 
< debug mood >
 ------------ 
        \
    _~^~^~_
\) /  x x  \ (/
  '_   ¬   _'
  / '-----' \
       U 
```

## Behavior notes

Reproduced from the original `cowsay`:

* Multi-line input and runs of whitespace are collapsed and wrapped into a
  single paragraph (`Text::Wrap::fill` semantics); a word longer than `-W` is
  placed on its own line, never split.
* Border lines end with a trailing space (the balloon is one column wider than
  the visible characters on each frame line).
* `-n` together with a `[message]` argument prints usage and exits 255.
* Unknown options emit a warning to stderr but do not abort.
* Missing cowfiles (`-f bogus`) exit 255 with `Could not find ... cowfile!`.

## Project layout

```
src/args.rs     getopt-style argument parser (wrapper for Getopt::Std semantics)
src/text.rs     Text::Wrap::fill + Text::Tabs::expand emulation
src/balloon.rs  speech balloon rendering
src/ferris.rs   Ferris ASCII art, eyes/tongue substitution, cowfile lookups
src/main.rs     input slurping, run wiring, exit codes
tests/cli.rs    end-to-end CLI tests
```

## License

MIT
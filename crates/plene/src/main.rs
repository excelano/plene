//! Author: David M. Anderson
//! Built with AI assistance (Claude, Anthropic)

#![forbid(unsafe_code)]

#[cfg(test)]
mod manual;
mod render;

use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anstream::{AutoStream, ColorChoice};
use clap::{Parser, ValueEnum};
use plene_core::{Category, Config, Edition, Glossary, transcribe};
use render::{Layout, LineRange, Styling, Theme, View};

/// Shows Rust source alongside an expanded transcription: the same code with
/// abbreviations and symbols written out in words.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// Rust source file, or `-` to read stdin.
    #[arg(required_unless_present = "dump_glossary")]
    file: Option<PathBuf>,
    /// When to color output.
    #[arg(long, value_enum, default_value_t = ColorArg::Auto)]
    color: ColorArg,
    /// Rust edition to parse with.
    #[arg(long, value_enum, default_value_t = EditionArg::E2021)]
    edition: EditionArg,
    /// Terminal background the colors are chosen for.
    #[arg(long, value_enum, default_value_t = Theme::Dark)]
    theme: Theme,
    /// Glossary file whose entries override the built-in glossary and the one in
    /// the config directory.
    #[arg(long, value_name = "PATH")]
    glossary: Option<PathBuf>,
    /// Leave these categories as written instead of expanding them, comma-separated:
    /// keywords, visibility, mutability, references, operators, ranges, patterns,
    /// lifetimes, bounds, flow, ends, macros. Replaces the config file's lists.
    #[arg(long, value_delimiter = ',', value_name = "CATEGORY")]
    keep: Vec<Category>,
    /// Expand the categories that start off, comma-separated: elision. Replaces the
    /// config file's lists, like --keep.
    #[arg(long, value_delimiter = ',', value_name = "CATEGORY", value_parser = Category::from_opt_in_str)]
    expand: Vec<Category>,
    /// Expand every category, those that start off included, ignoring the config file.
    #[arg(long, conflicts_with_all = ["keep", "expand"])]
    expand_all: bool,
    /// Show the source and its expansion in two columns.
    #[arg(long, conflicts_with = "expanded")]
    side_by_side: bool,
    /// Show only the expansion.
    #[arg(long)]
    expanded: bool,
    /// Show only lines the expansion changes, numbered with their source lines.
    #[arg(long)]
    changed_only: bool,
    /// Show only these source lines, as START:END, counted from 1. Either end may be
    /// left out.
    #[arg(long, value_name = "START:END")]
    lines: Option<LineRange>,
    /// Print the glossary in effect, as a glossary file, and exit.
    #[arg(
        long,
        conflicts_with_all = [
            "file", "keep", "expand", "expand_all", "side_by_side", "expanded", "changed_only", "lines"
        ]
    )]
    dump_glossary: bool,
}

#[derive(Clone, Copy, ValueEnum)]
enum ColorArg {
    Auto,
    Always,
    Never,
}

impl From<ColorArg> for ColorChoice {
    fn from(color: ColorArg) -> ColorChoice {
        match color {
            ColorArg::Auto => ColorChoice::Auto,
            ColorArg::Always => ColorChoice::Always,
            ColorArg::Never => ColorChoice::Never,
        }
    }
}

#[derive(Clone, Copy, ValueEnum)]
enum EditionArg {
    #[value(name = "2015")]
    E2015,
    #[value(name = "2018")]
    E2018,
    #[value(name = "2021")]
    E2021,
    #[value(name = "2024")]
    E2024,
}

impl From<EditionArg> for Edition {
    fn from(edition: EditionArg) -> Edition {
        match edition {
            EditionArg::E2015 => Edition::E2015,
            EditionArg::E2018 => Edition::E2018,
            EditionArg::E2021 => Edition::E2021,
            EditionArg::E2024 => Edition::E2024,
        }
    }
}

fn main() -> ExitCode {
    match run(&Args::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("plene: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &Args) -> Result<(), String> {
    let (glossary, warnings) = Glossary::load(args.glossary.as_deref())?;
    for warning in warnings {
        eprintln!("plene: warning: {warning}");
    }
    let mut stdout = AutoStream::new(io::stdout().lock(), args.color.into());
    let output = match &args.file {
        Some(file) => {
            let source = read_source(file)?;
            let keep = categories_kept(args)?;
            let lines = transcribe(&source, args.edition.into(), &glossary.without(&keep));
            if let Some(range) = args.lines.filter(|range| range.start > lines.len()) {
                return Err(format!(
                    "--lines starts at {} but the source has {} lines",
                    range.start,
                    lines.len()
                ));
            }
            let styling = match stdout.current_choice() {
                ColorChoice::Never => Styling::Plain,
                _ => Styling::Colored(args.theme),
            };
            let layout = if args.side_by_side {
                Layout::SideBySide
            } else if args.expanded {
                Layout::Expanded
            } else {
                Layout::Interleaved
            };
            render::draw(
                &lines,
                View {
                    layout,
                    changed_only: args.changed_only,
                    lines: args.lines,
                    styling,
                },
            )
        }
        None => glossary.to_toml(),
    };
    match stdout
        .write_all(output.as_bytes())
        .and_then(|()| stdout.flush())
    {
        // The reader went away, as with `plene file.rs | head`; that isn't an error.
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        result => result.map_err(|error| format!("writing output: {error}")),
    }
}

/// The categories to leave as written: those the command line decides, which is none
/// with `--expand-all`, and otherwise the config file's. The config is not read when the
/// command line decides, so a config that does not parse cannot stop an override.
fn categories_kept(args: &Args) -> Result<Vec<Category>, String> {
    if args.expand_all {
        return Ok(Vec::new());
    }
    if !args.keep.is_empty() || !args.expand.is_empty() {
        return Ok(Category::kept(&args.keep, &args.expand));
    }
    let (config, warnings) = Config::load()?;
    for warning in warnings {
        eprintln!("plene: warning: {warning}");
    }
    Ok(config.kept())
}

fn read_source(path: &Path) -> Result<String, String> {
    if path == Path::new("-") {
        let mut source = String::new();
        io::stdin()
            .read_to_string(&mut source)
            .map_err(|error| format!("stdin: {error}"))?;
        Ok(source)
    } else {
        std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
    }
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::*;

    const SECTIONS: &str = r#".SH FILES
.TP
.I ~/.config/plene/config.toml
The categories to leave as written or to expand, unless the command line names them.
.TP
.I ~/.config/plene/glossary.toml
Entries that override the built\-in glossary. \fBplene \-\-dump\-glossary\fR prints one to start from.
.PP
Both are under \fI$XDG_CONFIG_HOME\fR where that is set.
.SH SEE ALSO
.BR plene\-gui (1)
"#;

    #[test]
    fn the_manual_page_is_current() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("plene.1");
        manual::assert_current(Args::command(), SECTIONS, &path);
    }
}

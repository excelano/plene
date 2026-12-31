//! The manual page, made from a program's options and committed, so that a package can
//! install it. plene-gui's tests use this module too.
//!
//! Author: David M. Anderson
//! Built with AI assistance (Claude, Anthropic)

use std::path::Path;

use clap::Command;
use clap_mangen::Man;

const HEADER: &str = r#".\" Made from the program's options: PLENE_UPDATE_MAN=1 cargo test manual_page
.\" Author: David M. Anderson
.\" Built with AI assistance (Claude, Anthropic)
"#;

/// The page for `command`, ending in `sections`, which is roff. It names no version, so
/// a release leaves it as it is.
fn page(command: Command, sections: &str) -> String {
    let name = command.get_name().to_string();
    let man = Man::new(command).source(name).manual("User Commands");
    let mut page = HEADER.as_bytes().to_vec();
    man.render_title(&mut page).unwrap();
    man.render_name_section(&mut page).unwrap();
    man.render_synopsis_section(&mut page).unwrap();
    man.render_description_section(&mut page).unwrap();
    man.render_options_section(&mut page).unwrap();
    String::from_utf8(page).unwrap() + sections
}

/// Fails when the page at `path` is not the one `command` makes, or writes it when
/// `PLENE_UPDATE_MAN` is set.
pub fn assert_current(command: Command, sections: &str, path: &Path) {
    let page = page(command, sections);
    if std::env::var_os("PLENE_UPDATE_MAN").is_some() {
        std::fs::write(path, &page).unwrap();
    }
    let committed = std::fs::read_to_string(path).unwrap_or_default();
    assert!(
        committed == page,
        "{} is out of date: PLENE_UPDATE_MAN=1 cargo test manual_page",
        path.display()
    );
}

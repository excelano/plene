# Security Policy

## Reporting a vulnerability

Please report suspected vulnerabilities privately, using the **Report a vulnerability** button on the Security tab of this repository. If that button is not there, or you would rather not go through GitHub, email david.anderson@excelano.com instead. I aim to respond within seven days.

Please do not open public issues for security problems.

## Supported versions

The latest release receives security fixes. Older versions are not supported. A fix ships in a new release; update the way you installed.

## What plene can access

plene reads the Rust source it is given, from a file or from standard input; `plene/config.toml` in the config directory (`$XDG_CONFIG_HOME`, or `~/.config`) when it exists and the command line does not say which categories to keep; and up to two glossary files: `plene/glossary.toml` in the same directory when it exists, and the file named with `--glossary`. It parses that source and writes a transcription to standard output. It does not compile, expand or run the code it reads, and it opens no other files. The window, `plene-gui`, looks at the open file's modified time and size once a second and reads it again when they change. On Linux it asks the desktop portal, over the session's D-Bus, whether the desktop is light or dark.

The source is untrusted as far as the terminal is concerned. Control characters other than tab, which could move the cursor or restyle the screen, and the Unicode bidirectional controls, which could show code in a different order from the order it compiles in, are written as Rust escapes such as `\u{1b}` and `\u{202e}` rather than passed to the terminal.

plene makes no network calls of any kind. It has no auth layer, no telemetry, no analytics, and no remote logging.

## What plene stores

The command-line tool writes no files, keeps no cache, and holds no state between runs. The window, `plene-gui`, saves the layout and the categories you choose to keep or expand to the `plene/config.toml` named above, writing a staging file beside it and moving it into place; a config it could not read is reported and not written over, and a session whose categories came from the command line saves nothing.

## Verifying releases

Every GitHub release carries the `.deb` packages, built by `build-release`, the release program in excelano/shipping, from a tagged commit. The Excelano apt repository is signed, so `apt` verifies each package it installs. To check a file downloaded from the release page by hand, compare its `sha256sum` with the digest GitHub lists for that asset.

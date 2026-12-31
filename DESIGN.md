# plene — Design

**plene** shows Rust source alongside an *expanded transcription*: the same code with abbreviations and symbol tokens written out in longhand, color-matched to the original.

The name comes from Hebrew *plene spelling* (ktiv male): the same words in the same language, written with fuller spelling to make them easier to read.

## Goal and non-goals

**Goal:** make Rust easier to read for someone with basic Rust knowledge by expanding the dense parts (abbreviated keywords, operators, punctuation) into words.

**Non-goals:**
- Not a new language, not a translation, not a teaching tool.
- No round-trip. Output is display-only. Rust's own tools do all real work.
- Does not explain semantics. It only spells out what is written.

## Principle: expand, don't translate

- Expand abbreviations that are specific to Rust (`fn`, `pub`, `mut`, `impl`, `mod`, `dyn`, `ref`, `extern`) and operator/punctuation tokens.
- Keep abbreviations that are standard vocabulary across programming languages (`struct`, `enum`, `const`, `async`, `str`, `i32`, `Vec`). Expanding them to `structure` or `enumeration` makes code harder to read, not easier.
- Never expand into another abbreviation.
- Everything else is byte-for-byte unchanged: identifiers, std types, full-word keywords, `::`, generics, macro names, the arguments of macros other than the standard ones listed under Architecture, attributes, comments, strings, braces, indentation.
- Each expansion is consistent: the same token in the same syntactic role always gets the same text.
- Expansions are keyed by **token + syntactic role**, never by token text alone.
- **Every expansion replaces exactly one token.** Multi-token forms compose: `&mut x` is `&` → `borrow` plus `mut` → `mutable`, giving `borrow mutable x`; `*const T` gives `raw pointer const T`.

## Glossary

### Keep as-is

Identifiers; std types (`Vec`, `Box`, `str`, `i32`…); keywords not listed below (`let`, `match`, `move`, `if`, `else`, `for`, `in`, `loop`, `while`, `return`, `where`, `type`, `struct`, `enum`, `trait`, `use`, `as`, `self`, `Self`, `static`, `const`, `unsafe`, `async`, `await`, `crate`, `super`); `Some`/`None`/`Ok`/`Err`; arithmetic and comparison operators; `=` and arithmetic compound assignment; `&&`; `||` (logical); `.`; `::`; `:` in plain type annotations; `;`; `,`; all brackets; `#[…]` and `#![…]` attributes; the `!` in macro names; the never type `!`.

### Abbreviated keywords

| Token | Role | Expansion |
|---|---|---|
| `fn` | `keyword` | `function` |
| `pub` | `keyword` | `public` (so `pub(crate)` → `public(crate)`) |
| `mut` | `keyword` | `mutable` |
| `impl` | `impl_block` | `implement` |
| `impl` | `impl_trait_type` (argument or return position) | `some` |
| `mod` | `keyword` | `module` |
| `dyn` | `keyword` | `dynamic` |
| `ref` | `keyword` | `by reference` (so `ref mut x` → `by reference mutable x`) |
| `extern` | `keyword` | `external` |

### Operators and punctuation, by role

| Token | Role | Context | Expansion |
|---|---|---|---|
| `&` | `ref_expr` | borrow expression | `borrow` |
| `&` | `ref_type` | reference type | `borrowed` |
| `&` | `ref_pattern` | reference pattern | `borrowed` |
| `&` | `self_param` | `&self`, `&mut self` | `borrowed` |
| `&` | `binary` | bitwise and | `bitwise and` |
| `\|` | `binary` | bitwise or | `bitwise or` |
| `^` | `binary` | bitwise xor | `bitwise xor` |
| `<<` / `>>` | `binary` | shifts | `shift left` / `shift right` |
| `&=` `\|=` `^=` `<<=` `>>=` | `compound_assign` | | `bitwise and=`, `bitwise or=`, `bitwise xor=`, `shift left=`, `shift right=` |
| `*` | `deref` | dereference | `dereference` |
| `*` | `ptr_type` | raw pointer type | `raw pointer` |
| `*` | `binary` | multiplication | *(keep)* |
| `?` | `try` | try operator | `or return early` |
| `?` | `try_chained` | try operator whose result is used by a method call, field access or index (`foo()?.bar()`) | *(keep; expanded-span style and hover note)* |
| `?` | `maybe_bound` | `?Sized` | `maybe` |
| `->` | `ret_type` | return type (fn, closure, `Fn` types) | `returns` |
| `\|` | `closure_open` | opening closure pipe | `closure(` |
| `\|` | `closure_close` | closing closure pipe | `)` (so `\|\|` → `closure()`) |
| `'a` | `lifetime` | any named lifetime, including `'static` | `lifetime {name}` |
| `'_` | `lifetime_anonymous` | anonymous lifetime | `lifetime inferred` |
| `'label` | `label` | loop label, definition or use | `label {name}` |
| `!` | `not` | prefix logical not | `not` |
| `!` | `negative_impl` | `impl !Send for T` | `not` |
| `..` | `range` | `a..b`, `..b` | `up to` |
| `..` | `range_from` | `a..` | `onward` |
| `..` | `range_full` | `..` alone, as in `&v[..]` | `all` |
| `..=` | `range_inclusive` | `a..=b`, `..=b` | `through` |
| `..` | `struct_update` | `..base` | `rest from` |
| `..` | `rest_pattern` | `[a, ..]`, `Foo { a, .. }`, and the same in a destructuring assignment | `and the rest` |
| `..` | `rest_binding` | `rest @ ..` | `the rest` |
| `=>` | `match_arm` | | `gives` |
| `\|` | `pattern_or` | pattern alternative | `or` |
| `@` | `pattern_binding` | | `bound as` |
| `_` | `wildcard` | wildcard pattern | `anything` |
| `_` | `discard` | `_` as the whole pattern of a `let`, or the whole left side of an assignment | `discard` |
| `_` | `inferred_type` | `Vec<_>` | `inferred` |
| `:` | `trait_bound` | generics, `where`, supertraits, when the first bound is a trait | `implementing` |
| `:` | `lifetime_bound` | `'a: 'b`, `T: 'a`, when the first bound is a lifetime | `outliving` |
| `+` | `bound_separator` | between bounds | `and` |

### Macro definitions

Inside a `macro_rules!` definition the notation for what a variable matches and how a group repeats is fixed, so it is read from the token tree without parsing it as Rust. Nothing else in the body is expanded, since the rest is the macro's own syntax or the code it produces.

| Token | Role | Context | Expansion |
|---|---|---|---|
| `expr` `ty` `ident` `tt` `stmt` `pat` `pat_param` `vis` | `fragment_specifier` | the specifier in a matcher's `$name:spec` | `expression` `type` `identifier` `token tree` `statement` `pattern` `pattern without or` `visibility` |
| `*` | `zero_or_more` | ends a repetition `$( ... )` | `zero or more` |
| `+` | `one_or_more` | ends a repetition | `one or more` |
| `?` | `zero_or_one` | ends a repetition | `zero or one` |

`block`, `item`, `lifetime`, `literal`, `meta` and `path` are whole words and stay as written. A specifier is read only on the matcher's side of a rule, which inside a macro's token trees is the tree followed by `=` and `>`; on the other side `$x:expr` is a variable followed by two ordinary tokens. A repetition operator is read on both sides: it follows `$( ... )` directly or after one separator token, and a `*`, `+` or `?` that follows another operator is not one, so `(1 + 2) * 3` in a transcriber is arithmetic. The same notation in any other macro's arguments, or in an attribute, is left alone. So `$($k:expr => $v:expr),*` reads `$($k: expression => $v: expression), zero or more`, the colon gaining the space the word needs.

### Elided lifetimes

A function's return type may leave a reference's lifetime out, and the compiler takes it from the parameters. The `&` of such a reference reads as that source when syntax alone can say which it is, since this adds what the source leaves out. It stays off until asked for: see Categories.

| Role | When | Expansion |
|---|---|---|
| `elided_from_self` | the function borrows `self`: `&self`, `&mut self`, `&'_ self` or `self: &Self` | `borrowed (from self) ` |
| `elided_from_param` | no `&self`, and one lifetime among the parameters, left out of the parameter named `x` | `borrowed (from {name}) ` |
| `elided_named` | the one lifetime that is written, on `self` or a parameter, as `'a` or `'static` | `borrowed lifetime {name}` |

The `&` of an elided reference is the token that is expanded, and it keeps its ordinary reading, `ref_type`, as the role to fall back on: with the category off it reads `borrowed`, and with references kept too it stays `&`. The texts of the first two end in a space, since a closing parenthesis would otherwise run into the type after it.

The positions that count in the parameters are each reference, and each lifetime written elsewhere as in `Foo<'a>`, `Foo<'_>` or `dyn Tr + 'a`. A function pointer, an `Fn(..)` bound and the return type of either have a scope of their own and are not counted or labeled. Where the parameters hold none, or several and the function does not borrow `self`, the code would not compile or syntax cannot see which, and the `&` keeps its ordinary reading; so does one whose parameter has no plain name, as in a tuple pattern. A written lifetime in the return type, as `&'a u8`, is not elided. Only `fn` items are read, so closures, function pointer types and trait methods without a signature to read from are left alone. Every elided reference in the return type is labelled, as in `(&u8, Option<&mut u8>)`.

### Closing braces

The closing brace of an item's body is expanded to carry what it closes, once the block runs to 20 lines or more, since its opening is out of sight by then. The expansion replaces the one `}` token, and keeps it.

| Role | Closes | Expansion |
|---|---|---|
| `fn_end` | the body of a function or method | `} end function {name}` |
| `impl_end` | an `impl` block | `} end implement {name}` |
| `mod_end` | an inline module | `} end module {name}` |
| `trait_end` | a trait | `} end trait {name}` |
| `struct_end` | a struct with named fields | `} end struct {name}` |
| `enum_end` | an enum | `} end enum {name}` |

The name is the item's own. An `impl` is named for what it is for, as `Type` or `Trait for Type`, each the last segment of its path with no generic arguments; an `impl` for a reference, slice, tuple or `dyn` type has no name and no label. The braces of an `if`, a loop, a closure, an enum variant, or a block inside a macro are not an item's body and take no label. A shorter block keeps its plain `}`.

Examples and notes:
- `&'a T` → `borrowed lifetime a T`; `&'a mut T` → `borrowed lifetime a mutable T`; `&mut self` → `borrowed mutable self`.
- `move |x| …` → `move closure(x) …`.
- The range roles cover range patterns as well as range expressions: `1..=9 =>` → `1 through 9 gives`.
- `'outer: loop` → `label outer: loop`; `break 'outer` → `break label outer`.
- `T: Clone + 'a` → `T implementing Clone and lifetime a`.
- `write!(f, "x")?;` → `write!(f, "x") or return early;`, but `foo()?.bar()` keeps its `?`, since `foo() or return early.bar()` doesn't read.
- `&&x`, `&&T` and `&&pat` parse as two `&` tokens in nested nodes, so a double borrow needs no special handling. An empty closure's `||` likewise parses as two pipes in the closure's parameter list, while logical `||` is a single token.
- `_x`-style identifiers are identifiers; leave them alone.
- Syntax alone can't see types, so some expansions are approximate. `&`, `|` and `^` on `bool` operands are non-short-circuit logical operators, not bitwise ones, and `!` on an integer is bitwise not. The glossary uses the common reading.

## Categories

A reader who has grown used to some of the notation can leave it as written. The roles are grouped into categories, each switched on or off as a whole, and every role belongs to exactly one: `Category::of` matches on the role, and on the token for the `keyword` role, which covers several words. Adding a role fails to compile until it is placed.

| Category | Id | Covers |
|---|---|---|
| Keywords | `keywords` | `fn`, `mod`, `extern`, `dyn`, `impl` |
| Visibility | `visibility` | `pub` |
| Mutability | `mutability` | `mut` |
| References and pointers | `references` | `&`, `*` as dereference or raw pointer, `ref` |
| Operators | `operators` | bitwise and shift operators and their compound assignments, prefix `!` |
| Ranges | `ranges` | `..` and `..=` as ranges |
| Patterns and wildcards | `patterns` | `\|` between alternatives, `@`, `_`, `..` as a rest or a struct update |
| Lifetimes and labels | `lifetimes` | lifetimes, labels, `'a: 'b` |
| Trait bounds | `bounds` | `:` and `+` in bounds, `?Sized`, `impl !Trait` |
| Match arms, returns, closures and `?` | `flow` | `=>`, `->`, the closure pipes, `?` |
| Labels on the closing braces of long items | `ends` | the closing-brace labels above |
| `macro_rules!` fragments and repetitions | `macros` | the macro definition notation above |
| Elided lifetimes in return types | `elision` | the `&` of an elided reference in a return type; starts off |

A category that starts off adds what the source leaves out, so a reader asks for it: `Category::opt_in` says which, and only `elision` does. It is kept as written until it is expanded, and keeping other categories does not turn it on. `Category::kept(keep, expand)` gives what to leave as written from the two lists, and `Glossary::without` takes the result.

Switching a category off removes its entries from the glossary that transcribes, with `Glossary::without`, so the tokens it covers come out as written and carry no role: no underline and no hover card. The glossary the hover cards read is unchanged. The invariants hold for any set of categories off, and with all of them off the transcription is the source.

## Settings file

`config.toml` sits beside `glossary.toml` in the config directory, found by the same rule, and holds what the reader keeps between runs: the categories to leave as written, by the ids in the table above, and the window's layout.

```toml
keep = ["lifetimes", "visibility"]
expand = ["elision"]
layout = "side-by-side"
```

`keep` names the categories that expand by default and are left as written; `expand` names the ones that start off and are expanded. An unknown category is skipped with a warning, and so is one in `expand` that already expands. `layout` is `side-by-side`, `selected-line` or `source`; it is written only when it is not `selected-line`, the default, an unknown one is skipped with a warning, and the command line has no use for it.

Both programs read it. A missing file is silent, an unknown category is skipped with a warning, and a file that does not parse is an error that names it. On the command line `--keep` and `--expand` replace the lists for that run, a category of either alone leaving the other list empty, and `--expand-all` expands every category and ignores them; none of them reads the file, so a config that does not parse cannot stop an override. The window starts from the file and writes the layout and the Expand menu's choices back after each change, in the usual order of the categories, to a file beside the config that is then moved into place, so a failure cannot leave half a file. It does not save when the command line decided the run's settings, or when the file could not be read, since saving would replace what is there; and it says so when a save fails. The window is handed where to save rather than finding it, so no test touches a real config.

## Glossary file format

The default glossary lives at `crates/plene-core/glossary.toml` and is embedded via `include_str!`. It sits inside the crate so `cargo publish` packages it. Two files may override it, merging by `(token, role)`: the config directory's `plene/glossary.toml`, then the file named with `--glossary`, so the named file wins. The config directory is `$XDG_CONFIG_HOME`, or `~/.config` when that is unset or not an absolute path, on every platform. A missing config file is silent; one that exists and fails to parse is an error, as a bad `--glossary` file is.

```toml
[[expand]]
token = "&"
role = "ref_expr"
text = "borrow"
note = "Takes a shared reference to a value without moving it."
url = "https://doc.rust-lang.org/reference/expressions/operator-expr.html#borrow-operators"

[[expand]]
token = "'a"
role = "lifetime"
text = "lifetime {name}"
note = "A named lifetime: how long a reference is valid."
```

- Role names are the stable string identifiers in the tables above, defined in `plene-core` and mapped from `ra_ap_syntax` node/token kinds.
- `{name}` in `text` is replaced with a name the role supplies: the lifetime or label without its leading `'`, or the item a closing brace closes. These entries are keyed by role alone, and the `token` field is a representative form (`'a`, `'label`, `}`).
- `note` is shown as hover text in the GUI (a built-in dictionary).
- `url` is an optional link to the page of the Rust reference that covers the token, kept to a link since explaining semantics is a non-goal. The built-in glossary gives every entry one. An override without a `url` keeps the one it replaces, as it keeps the note.
- `plene --dump-glossary` prints the effective glossary, all layers merged, as a glossary file that reads back to the same entries; it is the starting point for writing overrides.
- Unknown roles in a user file produce a warning, not an error.

## Architecture

A Cargo workspace:

```
plene/
├── Cargo.toml              # [workspace]
└── crates/
    ├── plene-core/         # library: parse, classify, expand → spans
    │   └── glossary.toml   # default glossary
    ├── plene/              # CLI binary
    └── plene-gui/          # eframe/egui app
```

### plene-core

- Parses with `ra_ap_syntax`, which is lossless and error-tolerant. Pin it to an exact version (`=0.0.x`); it releases weekly and breaks its API between releases.
- Parses with an explicit edition (default 2021), since the edition changes keyword lexing.
- Walks every token and determines its role from the parent node kind.
- `folds(source, edition)` returns the bodies that span lines (a function's, an `impl` or trait's, a module's, a struct's fields, an enum's variants) as the first and last line of each, with whether it is a function's. It finds them by the rule that places the closing-brace labels, so the two agree on what an item's body is, and it is the one place besides `transcribe` that parses.
- Emits, per source line, a list of spans:

```rust
pub struct Span {
    pub original: String,        // exact source text
    pub rendered: String,        // expansion, or same as original
    pub class: HighlightClass,   // keyword, operator, ident, type, lifetime, string, comment, ...
    pub role: Option<Role>,      // set when the token has a glossary role
    pub source_range: Range<usize>, // byte offsets into the input
}
```

- The public API exposes no `ra_ap_syntax` types, so the CLI and GUI don't depend on it.
- **Highlighting is driven by the same token kinds that drive expansion**, not by a separate highlighter. An expanded token keeps its original token's highlight class, so `&mut` and `borrow mutable` share a color by construction.
- **Whitespace:** never alter source whitespace or indentation. Where an expansion's word edge touches a character that is not whitespace, insert a space, unless that character is punctuation that hugs the word from its side: `( [ { <` before it, or `) ] } > , ; : .` after it. After an expanded keyword, `(` and `<` also attach, as they do in the source. So `foo()?;` → `foo() or return early;`, `&mut` → `borrow mutable`, `&[u8]` → `borrowed [u8]`, `()->u8` → `() returns u8` and `!(a > b)` → `not (a > b)`, but `(&x)` → `(borrow x)`, `<'a>` → `<lifetime a>`, `pub(crate)` → `public(crate)` and `impl<T>` → `implement<T>`. An inserted space is its own span with an empty `original`, so each expansion's `rendered` is exactly its glossary text.
- **Line correspondence is 1:1.** Every source line produces exactly one rendered line. Tokens that span lines (block comments, multi-line and raw strings) are split into one span per line. Line endings (LF or CRLF) are preserved.
- **Macros:** the arguments of standard macros that take expressions are parsed as Rust and expanded like any other code: `assert`, `assert_eq`, `assert_ne`, `debug_assert`, `debug_assert_eq`, `debug_assert_ne`, `format`, `format_args`, `print`, `println`, `eprint`, `eprintln`, `write`, `writeln`, `panic`, `todo`, `unimplemented`, `unreachable`, `vec`, `dbg`, `addr_of` and `addr_of_mut`, matched by the last segment of the path, so `std::format!` counts. The arguments are parsed as the elements of an array, which also covers `vec![x; n]`, and an invocation expands only when they parse without error; otherwise it stays untouched. So `assert_eq!(&a, &b)` reads `assert_eq!(borrow a, borrow b)`, while `format!("{}", type = &a)` stays as written. The parsed arguments are the source's own bytes split into tokens again, so the invariants hold as they do elsewhere. Every other macro's token tree is left untouched, since syntax alone can't tell whether its arguments are Rust: `stringify!(&a)`, `quote!` bodies, and patterns in `matches!` would all read wrongly. Format strings are strings and stay unchanged. Attributes are untouched too. A `macro_rules!` definition is the exception to leaving token trees alone, since its notation is fixed: see Macro definitions.
- **Parse errors:** render everything; tokens inside error nodes are not expanded.
- No CLI/GUI dependencies, and no I/O except `Glossary::load`, which reads the glossary files, and `Config`'s load and save, which read and write the settings file, so that the CLI and the GUI find both by the same rules.

### plene (CLI)

```
plene [OPTIONS] <FILE|->

  (default)          interleaved: each source line, then its expansion beneath when it differs
  --side-by-side     two columns: the source, and the whole transcription
  --expanded         the transcription alone
  --changed-only     only lines that differ, numbered with their source lines
  --lines <START:END>  only these source lines, numbered; either end may be left out
  --keep <CATEGORY,...>  leave these categories as written, not expanded
  --expand <CATEGORY,...>  expand the categories that start off
  --expand-all       expand every category, those that start off included
  --color <auto|always|never>
  --theme <dark|light>              (default dark)
  --edition <2015|2018|2021|2024>   (default 2021)
  --glossary <PATH>
  --dump-glossary
```

- Interleaved output marks lines in a two-column gutter: blank for source lines, `» ` for expansion lines, so the two are distinguishable without color and indentation stays aligned. With color, expansion lines also sit on a subtle background band, padded with spaces to the widest expansion line so the bands form an even block. Padding uses spaces rather than an erase-to-end-of-line escape, which `less -R` would print literally. `--theme <dark|light>` (default dark) picks the band for the terminal's background.
- `--keep` takes categories, comma-separated or repeated, and leaves them as written. An unknown name is an argument error that lists the known ones. `--expand` takes the categories that start off, and a name that already expands is an argument error. Either replaces the config file's lists, and `--expand-all` conflicts with both.
- The three layouts are exclusive; `--changed-only` and `--lines` filter any of them, and both number the rows they keep with their source lines. The whole file is parsed whatever the range, so a line's roles do not depend on it. A range's end is clamped to the file; a start past the last line is an error. Side by side, the left column is padded to the widest source line and never truncated, and changed lines carry the band on the right; `less -RS` scrolls a wide result. Blank lines print as empty lines in every layout, leaving no trailing spaces.
- ANSI color via the highlight classes, from the terminal's 16-color palette so it follows the user's theme. Tokens with a glossary role are underlined on both lines, pairing each token with its expansion.
- A closed reader (`plene file.rs | head`) ends output quietly. Errors print `plene: …` and exit 1; argument errors exit 2.
- `-` reads stdin.
- Control characters other than tab, and the Unicode bidirectional controls, are printed as Rust escapes (`\u{1b}`), so source cannot drive the terminal or reorder how a line displays.
- Should work cleanly with `less -R`.

### plene-gui (eframe/egui)

```
plene-gui [OPTIONS] [FILE]

  --edition <2015|2018|2021|2024>   (default 2021)
  --glossary <PATH>
  --keep <CATEGORY,...>
  --expand <CATEGORY,...>
  --expand-all
```

- `--keep`, `--expand` and `--expand-all` work as in the CLI and decide the run's categories; the window's changes, its layout included, are then not saved.
- Opens a `.rs` file named on the command line, dropped on the window, or chosen with the Open button or Ctrl+O. The file dialog is the XDG portal on Linux, so nothing links GTK.
- The glossary is found by the CLI's rules, through `Glossary::load`. A glossary that fails to load, or a file that can't be opened, is reported in the window rather than ending it; a bad glossary falls back to the built-in one.
- A choice of three layouts in the toolbar: Side by side, with two panes, original on the left and expansion on the right, each with its own line numbers; Selected line, where the source has the whole width and only the selected row's transcription shows, on a line of its own beneath the source's, marked `»` in place of a line number, as the CLI's interleaved layout shows every row, and like it showing nothing beneath a line the transcription leaves as written; and Source, the source alone across the whole width. Selected line shows at first, and the choice holds across the files opened and is saved for the next run. In Selected line, moving the selection moves the transcription with it, so the arrow keys read down the file a line at a time, and the rows below the selection shift by the height of its transcription. Hover cards, Ctrl+click and the marks of a click work on that transcription as they do in its pane.
- The open file is read again when it changes on disk. The window looks at its modified time and size once a second, and whenever it draws, and waits until a write is a tenth of a second old so as not to read a save half done. A line diff of the old text and the new says where each line went: the selection, the folds and the first line in view follow their lines, an edited line keeps the selection, and a deleted one clears it. The marks of a click are cleared, and the search runs over the new text. A file that is deleted stays shown as last read; one that can no longer be read is reported, stays shown, and is tried again.
- A Changed only checkbox in the toolbar keeps just the lines that change, as the CLI's `--changed-only` does, in any layout and with their source line numbers. It is off at start, holds across the files opened, and is not saved. Switching a category finds the changed lines again. The opening line of a folded body stays though it is unchanged, so that a fold never hides changed lines without a trace. A selection that is hidden moves up to the nearest line shown, and turning the checkbox on or off scrolls to the selection. The search covers the changed lines alone, so its count is of matches that can be reached. A file with no changed line says so in place of its rows.
- A click selects a row, marked by a band across both panes. The Up and Down arrows move the selection, starting from the first row in view, and scroll to keep it there. Page Up and Page Down move the selection and the view together by the height of the view, stopping at the first and last rows; with nothing selected they only scroll, and from a selection out of view they scroll to where it lands. Opening a file selects the first line its transcription changes and scrolls to it, so that Selected line shows a transcription from the start; a file with no such line has no selection.
- One scroll area holding one row per source line, each row with a cell for each pane. Rows stay aligned and scroll together by construction: long lines wrap, and each row's height is the taller of its cells; in Selected line the selected row is as tall as its source and transcription together. Row heights are measured once per column width and kept with each row's top, so only the rows in view are laid out and painted; a change of width measures them again, and a change of selection in Selected line measures only the rows it leaves and reaches.
- Syntax highlighting on both sides uses matching colors, from a dark and a light palette in the CLI's color families. Tokens with a glossary role are underlined on both sides, as in the CLI.
- Hovering a token with a glossary role, on either side, shows the token and its expansion, its role, the glossary `note`, and the reference page. Ctrl+click on the token opens that page in the browser: a hover card vanishes when the pointer leaves the token, so a link in it could not be clicked. egui merges neighboring text of one format, so the token under the pointer is found from the spans' own lengths, not from the laid-out sections.
- Ctrl+F opens a search bar under the toolbar; Escape closes it. The query is a substring, with ASCII letters matching in either case, searched in the text of each line as a pane shows it, so `borrowed mutable` finds what the source spells `&mut` and a match may run across tokens. The bar chooses the source, the transcription or both, and searches the transcription unless the layout is Source, in which case choosing the transcription changes the layout to Side by side. In Selected line a step to a match in the transcription selects its row, which shows it. Matches are highlighted in the panes, the current one more strongly. Enter and Shift+Enter, or the Next and Previous buttons, step through the matches in row order, source before transcription within a row, wrapping at the ends; a step selects the match's row and scrolls to it. Typing a query goes to the first match from the selected row, or from the first row in view. While the field has the keyboard, the arrow and page keys leave the rows alone.
- A click on a name (an identifier, type, function, macro or lifetime) marks every token with the same text in both panes; a click on a bracket, one of `()[]{}`, marks it and the bracket it matches. Names are matched by their text alone, with no resolution of what they refer to, so a shadowed name marks its namesakes too, and a file-wide match is the point: it finds where a function or type is used. Brackets match by kind and nest; one nothing matches, as in a file that doesn't parse, marks nothing, and brackets inside strings and comments are not brackets. Keywords, operators and other punctuation mark nothing, since every `,` highlighted is noise. A click anywhere else clears the marks. The clicked token is remembered by its place in the source, so switching a category, which makes the transcription again, keeps the marks on the right text; opening a file clears them. A search match is shown over a mark where the two meet.
- An Expand menu in the toolbar holds a checkbox for each category; unchecking one leaves what it covers as written. The transcription is made again, so the selection stays and the search runs over the new text. All are on at start but the one that starts off, and the choice holds across the files opened.
- Bodies fold. The row that holds an item's opening brace, which stays in view when the signature runs over several lines, shows a triangle in the gap before the source text, pointing down while open and right once folded; clicking it folds or unfolds the outermost body that opens there. Left folds the innermost open body around the selected row, its own line included, and Right unfolds a folded one that opens on it. A toolbar button folds every function body, which leaves the `impl`, trait and module around them open so that the file reads as its signatures, and another unfolds everything. A folded body hides the rows after its opening line through its closing brace, and its opening row ends in `… N lines` on both panes. Rows, scrolling, clicks and the arrow keys all work over the rows shown. A selection that is folded away moves to the row holding it, and a search match, or a step to one, unfolds what hides it. Folds hold across a category being switched, since that changes no line, and end with the file.
- One icon everywhere, drawn in `packaging/linux/plene-gui.svg`. The package installs the drawing for the desktop entry, and `packaging/icon.sh` renders it to the PNG built into the program as the window's own icon.
- Light and dark palettes for the highlighting; the window follows the system's theme, through egui on Windows and macOS and through `portal-theme` on Linux, where winit reports none: it reads the XDG desktop portal's setting and follows its changes. Where no portal answers, the window is dark.

## Testing

- **Snapshot tests** (`insta`) over a fixture corpus covering every glossary role. Each role needs at least one fixture. CRLF input and multi-line tokens get fixtures too.
- **Invariant:** concatenating `original` across all spans reproduces the input byte-for-byte. Test this on every fixture and on real crates.
- **Smoke test** (`#[ignore]`; `cargo test --release -- --ignored`): run over every `.rs` file under `PLENE_SMOKE_DIRS` (colon-separated) and assert the invariants, no panics, and 1:1 line counts. The default corpus is `~/clones/plene-corpus` (shallow clones of ripgrep, serde and rust-analyzer, whose `crates/parser/test_data` holds deliberately malformed edge cases) plus the standard library from `rustup component add rust-src`.
- **Role coverage test:** every role in the default glossary is exercised by at least one fixture.
- **GUI tests** run headless with `egui_kittest`, with no display and no GPU: they drive the pointer and input and check the app's state and the labels it shows. Painted text has no accessibility node, so rows are checked through state and hover cards, not by reading the columns. The window asks for a file through a picker it is given, the native dialog in the program and a stand-in in the tests that panics if asked, so a click that reaches the Open button fails the test instead of raising a dialog and waiting on a person.

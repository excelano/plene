//! Author: David M. Anderson
//! Built with AI assistance (Claude, Anthropic)

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use eframe::egui::accesskit::Role as NodeRole;
use eframe::egui::{DroppedFile, Key, Modifiers, Pos2, Vec2, ViewportId};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

use super::*;

/// Writes `contents` to a file of its own under the system's temporary directory.
fn temp_file(name: &str, contents: &str) -> PathBuf {
    let dir = std::env::temp_dir().join("plene-gui-tests");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, contents).unwrap();
    path
}

/// Stands where the native file dialog would, which a test must never raise: it needs a
/// display and waits for a person to close it.
fn refuse_dialog() -> Option<PathBuf> {
    panic!("a test raised the native file dialog");
}

fn app_from(settings: Settings, file: Option<&Path>) -> App {
    let mut app = App::new(
        Edition::default(),
        Ok((Glossary::default(), Vec::new())),
        settings,
        file,
    );
    app.picker = Box::new(refuse_dialog);
    app
}

/// A window with both panes showing and nothing selected yet, which most tests start
/// from.
fn app_with(file: Option<&Path>) -> App {
    let both_panes = Settings {
        layout: WindowLayout::SideBySide,
        ..Settings::default()
    };
    let mut app = app_from(both_panes, file);
    app.view.selected = None;
    app
}

fn window(app: App, size: Vec2) -> Harness<'static, App> {
    let mut harness = Harness::builder()
        .with_size(size)
        .build_ui_state(|ui, app: &mut App| app.show(ui), app);
    harness.run();
    harness
}

fn opened(source: &str, name: &str, size: Vec2) -> Harness<'static, App> {
    window(app_with(Some(&temp_file(name, source))), size)
}

/// Moves the pointer over the columns until a hover card holding `text` shows, and
/// returns where it showed.
fn hover_at_card(
    harness: &mut Harness<'_, App>,
    xs: std::ops::Range<usize>,
    text: &str,
) -> Option<Pos2> {
    for y in (0..160).step_by(4) {
        for x in xs.clone().step_by(3) {
            let pos = Pos2::new(x as f32, y as f32);
            harness.hover_at(pos);
            harness.run();
            if harness.query_by_label_contains(text).is_some() {
                return Some(pos);
            }
        }
    }
    None
}

fn hover_shows(harness: &mut Harness<'_, App>, xs: std::ops::Range<usize>, text: &str) -> bool {
    hover_at_card(harness, xs, text).is_some()
}

fn click(harness: &mut Harness<'_, App>, pos: Pos2) {
    harness.hover_at(pos);
    harness.run();
    harness.drag_at(pos);
    harness.run();
    harness.drop_at(pos);
    harness.run();
}

fn press(harness: &mut Harness<'_, App>, key: Key, times: usize) {
    for _ in 0..times {
        harness.key_press(key);
        harness.run();
    }
}

fn selected(harness: &Harness<'_, App>) -> Option<usize> {
    harness.state().view.selected
}

/// A document of `count` numbered functions, one per line.
fn numbered(count: usize, name: &str, size: Vec2) -> Harness<'static, App> {
    let source: String = (0..count).map(|n| format!("fn f{n}() {{}}\n")).collect();
    opened(&source, name, size)
}

const WIDE: Vec2 = Vec2::new(900.0, 400.0);

#[test]
fn empty_window_says_how_to_open_a_file() {
    let harness = window(app_with(None), WIDE);
    harness.get_by_label_contains("Open a Rust file");
    assert_eq!(harness.state().title, "plene");
}

#[test]
fn file_named_at_start_opens() {
    let harness = opened("fn f() {}\n", "named.rs", WIDE);
    harness.get_by_label("named.rs");
    assert_eq!(harness.state().title, "named.rs - plene");
    let document = harness.state().document.as_ref().unwrap();
    assert_eq!(document.lines[0].spans[0].rendered, "function");
}

#[derive(Debug)]
struct Dropped(PathBuf);

impl DroppedFile for Dropped {
    fn path(&self) -> &Path {
        &self.0
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|error| error.to_string())
    }
}

#[test]
fn unreadable_file_is_reported_until_one_opens() {
    let missing = std::env::temp_dir().join("plene-gui-tests/missing.rs");
    let mut harness = window(app_with(Some(&missing)), WIDE);
    harness.get_by_label_contains("missing.rs: ");
    assert!(harness.state().document.is_none());

    let dropped = temp_file("dropped.rs", "fn f() {}\n");
    harness.input_mut().dropped_files = vec![Arc::new(Dropped(dropped))];
    harness.run();
    harness.get_by_label("dropped.rs");
    assert!(harness.query_by_label_contains("missing.rs: ").is_none());
}

#[test]
fn glossary_problems_are_shown_and_the_built_in_glossary_used() {
    let file = temp_file("glossary.rs", "fn f() {}\n");
    let mut failed = App::new(
        Edition::default(),
        Err("g.toml: bad".to_string()),
        Settings::default(),
        Some(&file),
    );
    failed.picker = Box::new(refuse_dialog);
    let harness = window(failed, WIDE);
    harness.get_by_label("g.toml: bad; using the built-in glossary");
    let document = harness.state().document.as_ref().unwrap();
    assert_eq!(document.lines[0].spans[0].rendered, "function");

    let mut warned = App::new(
        Edition::default(),
        Ok((
            Glossary::default(),
            vec!["g.toml: unknown role".to_string()],
        )),
        Settings::default(),
        None,
    );
    warned.picker = Box::new(refuse_dialog);
    window(warned, WIDE).get_by_label("warning: g.toml: unknown role");
}

#[test]
fn hovering_either_side_shows_the_note() {
    let mut harness = opened("fn f() {}\n", "hover.rs", WIDE);
    assert!(hover_shows(&mut harness, 450..900, "Declares a function."));
    harness.get_by_label("fn  →  function");
    harness.get_by_label("keyword");

    let mut harness = opened("fn f() {}\n", "hover_source.rs", WIDE);
    assert!(hover_shows(&mut harness, 0..450, "Declares a function."));
}

#[test]
fn a_lifetime_finds_its_note_by_role() {
    let mut harness = opened("fn f<'a>() {}\n", "lifetime.rs", WIDE);
    assert!(hover_shows(&mut harness, 450..900, "'a  →  lifetime a"));
    let note = Glossary::default()
        .entry("'a", Role::Lifetime)
        .and_then(|entry| entry.note.clone())
        .unwrap();
    harness.get_by_label(&note);
}

#[test]
fn tokens_without_a_role_show_no_card() {
    let mut harness = opened("const N: u8 = 1;\n", "plain.rs", WIDE);
    let document = harness.state().document.as_ref().unwrap();
    assert!(
        document.lines[0]
            .spans
            .iter()
            .all(|span| span.role.is_none())
    );
    assert!(!hover_shows(&mut harness, 0..900, "→"));
}

#[test]
fn spans_past_a_wrap_are_hovered() {
    let source = "fn f() -> u8 { first_long_name + second_long_name + third_long_name(&value) }\n";
    let mut harness = opened(source, "wrapped.rs", Vec2::new(420.0, 300.0));
    assert!(hover_shows(&mut harness, 210..420, "&  →  borrow"));
}

#[test]
fn each_pane_has_its_numbers_and_the_panes_fill_the_width() {
    let columns = Columns::new(1000.0, 8.0, 250, 2);
    assert_eq!(columns.number_width, 24.0);
    assert_eq!(columns.number_end(Side::Source), 24.0);
    assert_eq!(columns.text_start(Side::Source), 24.0 + GAP);
    let source_end = columns.text_start(Side::Source) + columns.text_width;
    assert_eq!(columns.pane_start(Side::Transcription), source_end + GAP);
    assert_eq!(
        columns.text_start(Side::Transcription),
        columns.number_end(Side::Transcription) + GAP
    );
    assert_eq!(columns.width(), 1000.0);
}

#[test]
fn a_narrow_window_keeps_each_text_readable() {
    let columns = Columns::new(100.0, 8.0, 9, 2);
    assert_eq!(columns.text_width, 8.0 * MIN_COLUMN_CHARS);
    assert!(columns.width() > 100.0);
}

#[test]
fn a_click_selects_the_row_under_it() {
    let mut harness = numbered(30, "click.rs", WIDE);
    click(&mut harness, Pos2::new(300.0, 100.0));
    let upper = selected(&harness).unwrap();
    click(&mut harness, Pos2::new(700.0, 200.0));
    let lower = selected(&harness).unwrap();
    assert!(lower > upper, "{upper} then {lower}");
}

#[test]
fn a_click_on_a_token_with_a_card_still_selects() {
    let mut harness = numbered(3, "click_token.rs", WIDE);
    let pos = hover_at_card(&mut harness, 450..900, "fn  →  function").unwrap();
    click(&mut harness, pos);
    assert!(selected(&harness).is_some());
}

#[test]
fn arrows_move_the_selection_within_the_document() {
    let mut harness = numbered(5, "arrows.rs", WIDE);
    press(&mut harness, Key::ArrowDown, 1);
    assert_eq!(
        selected(&harness),
        Some(0),
        "nothing selected: the first row in view"
    );
    press(&mut harness, Key::ArrowDown, 2);
    assert_eq!(selected(&harness), Some(2));
    press(&mut harness, Key::ArrowUp, 1);
    assert_eq!(selected(&harness), Some(1));
    press(&mut harness, Key::ArrowUp, 3);
    assert_eq!(selected(&harness), Some(0));
    press(&mut harness, Key::ArrowDown, 9);
    assert_eq!(selected(&harness), Some(4));
}

#[test]
fn the_selection_scrolls_into_view() {
    let mut harness = numbered(200, "follow.rs", WIDE);
    press(&mut harness, Key::ArrowDown, 60);
    assert_eq!(selected(&harness), Some(59));
    assert!(harness.state().view.in_view.contains(&59));
    assert!(!harness.state().view.in_view.contains(&0));
}

#[test]
fn page_keys_scroll_by_the_view_and_leave_nothing_selected() {
    let mut harness = numbered(200, "pages.rs", WIDE);
    let first = harness.state().view.in_view.clone();
    press(&mut harness, Key::PageDown, 1);
    let next = harness.state().view.in_view.clone();
    assert!(next.start >= first.end - 2, "{first:?} then {next:?}");
    press(&mut harness, Key::PageUp, 1);
    assert_eq!(harness.state().view.in_view, first);
    assert_eq!(selected(&harness), None);
}

#[test]
fn page_keys_take_the_selection_with_the_view() {
    let mut harness = numbered(200, "page_selection.rs", WIDE);
    press(&mut harness, Key::ArrowDown, 4);
    let first = harness.state().view.in_view.clone();
    press(&mut harness, Key::PageDown, 1);
    let paged = selected(&harness).unwrap();
    assert!(paged >= 3 + first.len() - 2, "{first:?} then {paged}");
    assert!(harness.state().view.in_view.contains(&paged));
    assert!(harness.state().view.in_view.start > 0);
    press(&mut harness, Key::PageUp, 1);
    assert_eq!(selected(&harness), Some(3));
    assert_eq!(harness.state().view.in_view, first);
}

#[test]
fn page_keys_stop_at_the_first_and_last_rows() {
    let mut harness = numbered(200, "page_ends.rs", WIDE);
    press(&mut harness, Key::ArrowDown, 4);
    press(&mut harness, Key::PageDown, 30);
    assert_eq!(selected(&harness), Some(199));
    assert!(harness.state().view.in_view.contains(&199));
    press(&mut harness, Key::PageUp, 30);
    assert_eq!(selected(&harness), Some(0));
    assert_eq!(harness.state().view.in_view.start, 0);
}

#[test]
fn a_page_key_returns_to_a_selection_out_of_view() {
    let mut harness = numbered(200, "page_return.rs", WIDE);
    harness.state_mut().view.selected = Some(150);
    harness.run();
    assert!(!harness.state().view.in_view.contains(&150));
    press(&mut harness, Key::PageUp, 1);
    let paged = selected(&harness).unwrap();
    assert!((100..150).contains(&paged), "{paged}");
    assert!(harness.state().view.in_view.contains(&paged));
}

#[test]
fn an_empty_file_has_nothing_to_select() {
    let mut harness = opened("", "empty.rs", WIDE);
    press(&mut harness, Key::ArrowDown, 1);
    assert_eq!(selected(&harness), None);
}

/// The first line a transcription changes is far enough down to be out of view.
fn changed_far_down() -> String {
    format!(
        "{}fn f(x: &mut u8) {{}}\nfn g() {{}}\n",
        "// x\n".repeat(60)
    )
}

#[test]
fn the_window_starts_on_the_first_changed_line_with_its_transcription() {
    let file = temp_file("starts.rs", &changed_far_down());
    let harness = window(app_from(Settings::default(), Some(&file)), WIDE);
    assert_eq!(harness.state().layout, WindowLayout::SelectedLine);
    assert_eq!(selected(&harness), Some(60));
    assert!(harness.state().view.in_view.contains(&60));
    let texts = painted_texts(&harness);
    assert!(
        texts
            .iter()
            .any(|text| text == "function f(x: borrowed mutable u8) {}"),
        "{texts:?}"
    );
}

#[test]
fn opening_a_file_selects_its_first_changed_line_or_none() {
    let mut harness = numbered(5, "before.rs", WIDE);
    press(&mut harness, Key::ArrowDown, 3);
    for (contents, expected) in [("use a;\nfn f() {}\n", Some(1)), ("use a;\n", None)] {
        let dropped = temp_file("after.rs", contents);
        harness.input_mut().dropped_files = vec![Arc::new(Dropped(dropped))];
        harness.run();
        assert_eq!(selected(&harness), expected, "{contents}");
    }
}

#[test]
fn the_layout_chosen_is_saved_with_the_expand_menus_choices() {
    let config = config_path("layout");
    let settings = Settings {
        save_to: Some(config.clone()),
        ..Settings::default()
    };
    let mut harness = with_settings(settings, "layout_saved.rs");
    choose_layout(&mut harness, "Side by side");
    let saved = Config::load_from(&config).unwrap().0;
    assert_eq!(saved.layout, WindowLayout::SideBySide);
    toggle_expansion(&mut harness, "Lifetimes and labels");
    let saved = Config::load_from(&config).unwrap().0;
    assert_eq!(saved.layout, WindowLayout::SideBySide);
    assert_eq!(saved.keep, [Category::Lifetimes]);
}

#[test]
fn one_pane_takes_the_whole_width() {
    let columns = Columns::new(1000.0, 8.0, 250, 1);
    assert_eq!(columns.text_start(Side::Source), 24.0 + GAP);
    assert_eq!(columns.width(), 1000.0);
    assert_eq!(
        columns.text_start(Side::Source) + columns.text_width,
        1000.0
    );
}

fn choose_layout(harness: &mut Harness<'_, App>, label: &str) {
    harness.get_by_label(label).click();
    harness.run();
}

#[test]
fn the_transcription_hides_and_shows_again() {
    let mut harness = numbered(3, "toggle.rs", WIDE);
    assert_eq!(harness.state().layout, WindowLayout::SideBySide);
    choose_layout(&mut harness, "Source");
    assert_eq!(harness.state().layout, WindowLayout::SourceOnly);
    // The source's tokens still show their cards.
    assert!(hover_shows(&mut harness, 0..450, "fn  →  function"));

    choose_layout(&mut harness, "Side by side");
    assert_eq!(harness.state().layout, WindowLayout::SideBySide);
}

#[test]
fn hiding_the_transcription_measures_rows_by_the_source_alone() {
    // A window so narrow that one pane or two, each text is its narrowest, so the
    // width alone does not say the rows need measuring again. The source fits that
    // width and its transcription wraps, so the rows of both sides are taller.
    let source = "fn f(a: &mut u8) {}\n";
    let mut harness = opened(source, "heights.rs", Vec2::new(150.0, 300.0));
    let both = harness.state().view.rows.total();
    // The toolbar runs past so narrow a window, and a button out of sight takes no
    // click.
    harness.state_mut().set_layout(WindowLayout::SourceOnly);
    harness.run();
    let source_only = harness.state().view.rows.total();
    assert!(source_only < both, "{source_only} is not below {both}");
}

/// The texts painted in the window, as their galleys spell them.
fn painted_texts(harness: &Harness<'_, App>) -> Vec<String> {
    use eframe::egui::Shape;
    harness
        .output()
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            Shape::Text(text) => Some(text.galley.text().to_string()),
            _ => None,
        })
        .collect()
}

#[test]
fn the_selected_line_shows_its_transcription_beneath_it() {
    let mut harness = numbered(5, "selected_line.rs", WIDE);
    choose_layout(&mut harness, "Source");
    let source_only = harness.state().view.rows.total();
    choose_layout(&mut harness, "Selected line");
    assert_eq!(harness.state().view.rows.total(), source_only);
    assert!(!painted_texts(&harness).contains(&"»".to_string()));

    press(&mut harness, Key::ArrowDown, 2);
    let rows = &harness.state().view.rows;
    let row = rows.bottom(0) - rows.top(0);
    let grown = rows.bottom(1) - rows.top(1);
    assert!(grown > 1.5 * row, "{grown} is not two lines of {row}");
    assert_eq!(rows.total(), source_only + grown - row);
    assert_eq!(harness.state().view.grown, Some(1));
    let texts = painted_texts(&harness);
    assert!(texts.contains(&"»".to_string()));
    assert!(texts.contains(&"function f1() {}".to_string()), "{texts:?}");
    assert!(!texts.contains(&"function f0() {}".to_string()));

    press(&mut harness, Key::ArrowUp, 1);
    let rows = &harness.state().view.rows;
    assert_eq!(rows.bottom(0) - rows.top(0), grown);
    assert_eq!(rows.bottom(1) - rows.top(1), row);
    assert_eq!(rows.total(), source_only + grown - row);
}

#[test]
fn a_line_the_transcription_leaves_as_written_shows_nothing_beneath_it() {
    let mut harness = opened("fn f() {\n    g(x);\n}\n", "unchanged_line.rs", WIDE);
    choose_layout(&mut harness, "Selected line");
    let total = harness.state().view.rows.total();
    press(&mut harness, Key::ArrowDown, 2);
    assert_eq!(selected(&harness), Some(1));
    assert_eq!(harness.state().view.grown, None);
    assert_eq!(harness.state().view.rows.total(), total);
    assert!(!painted_texts(&harness).contains(&"»".to_string()));
}

#[test]
fn a_click_grows_the_row_it_selects() {
    let mut harness = numbered(30, "selected_click.rs", WIDE);
    choose_layout(&mut harness, "Selected line");
    let y = top_of_row(&mut harness, 3);
    assert_eq!(harness.state().view.grown, Some(3));
    click(&mut harness, Pos2::new(300.0, y));
    assert_eq!(
        selected(&harness),
        Some(3),
        "the row stays under the pointer"
    );
}

/// Where the transcription beneath the selected `row` starts, in the Selected line
/// layout: just below the top of its second line.
fn transcription_top(harness: &mut Harness<'_, App>, row: usize) -> f32 {
    let top = top_of_row(harness, row);
    let rows = &harness.state().view.rows;
    top + (rows.bottom(row) - rows.top(row)) / 2.0
}

#[test]
fn the_transcription_beneath_a_line_shows_its_cards() {
    let mut harness = opened("fn f() {}\nfn g() {}\n", "selected_card.rs", WIDE);
    choose_layout(&mut harness, "Selected line");
    let y = transcription_top(&mut harness, 0);
    let card = (24..120).step_by(3).any(|x| {
        harness.hover_at(Pos2::new(x as f32, y + 2.0));
        harness.run();
        harness.query_by_label_contains("fn  →  function").is_some()
    });
    assert!(card);
}

#[test]
fn a_click_on_the_transcription_beneath_a_line_marks_namesakes() {
    let mut harness = opened(NAMES, "selected_related.rs", WIDE);
    choose_layout(&mut harness, "Selected line");
    let y = transcription_top(&mut harness, 0) + 2.0;
    let marked = (24..300).step_by(4).any(|x| {
        let pos = Pos2::new(x as f32, y);
        harness.hover_at(pos);
        harness.drag_at(pos);
        harness.drop_at(pos);
        harness.run();
        harness.state().related.count() == 3
    });
    assert!(marked);
    assert_eq!(selected(&harness), Some(0));
}

#[test]
fn choosing_the_layout_already_shown_leaves_the_search_where_it_is() {
    let mut harness = searching(
        "fn a(x: &mut u8, y: &mut u8) {}\n",
        "same_layout.rs",
        "&mut",
    );
    harness.get_by_label("Next").click();
    harness.run();
    harness.get_by_label("2 of 2");
    choose_layout(&mut harness, "Side by side");
    harness.get_by_label("2 of 2");
}

#[test]
fn folding_away_the_grown_row_grows_the_row_that_holds_it() {
    let mut harness = opened(
        "fn f() {\n    g(&x);\n}\nfn h() {}\n",
        "selected_fold.rs",
        WIDE,
    );
    choose_layout(&mut harness, "Selected line");
    press(&mut harness, Key::ArrowDown, 2);
    assert_eq!(harness.state().view.grown, Some(1));
    press(&mut harness, Key::ArrowLeft, 1);
    assert_eq!(selected(&harness), Some(0));
    assert_eq!(harness.state().view.grown, Some(0));
    let rows = &harness.state().view.rows;
    let (first, second) = (rows.bottom(0) - rows.top(0), rows.bottom(1) - rows.top(1));
    assert!(first > 1.5 * second, "{first} is not two lines of {second}");
    assert_eq!(rows.total(), first + second);
}

#[test]
fn the_selected_line_layout_searches_the_transcription() {
    let mut harness = searching(MUTS, "selected_search.rs", "borrowed");
    choose_layout(&mut harness, "Selected line");
    harness.get_by_label("Transcription only").click();
    harness.run();
    assert_eq!(harness.state().layout, WindowLayout::SelectedLine);
    harness.get_by_label("Next").click();
    harness.run();
    harness.get_by_label("2 of 2");
    assert_eq!(selected(&harness), Some(2));
    assert_eq!(harness.state().view.grown, Some(2));
}

#[test]
fn the_selected_row_is_painted_with_a_band() {
    use eframe::egui::Shape;
    let mut harness = numbered(3, "band.rs", WIDE);
    let bands = |harness: &Harness<'_, App>| {
        let band = harness
            .ctx
            .global_style()
            .visuals
            .selection
            .bg_fill
            .gamma_multiply(SELECTION_ALPHA);
        harness
            .output()
            .shapes
            .iter()
            .filter(|clipped| matches!(&clipped.shape, Shape::Rect(rect) if rect.fill == band))
            .count()
    };
    assert_eq!(bands(&harness), 0);
    press(&mut harness, Key::ArrowDown, 1);
    assert_eq!(bands(&harness), 1);
}

/// Opens the search bar with Ctrl+F and types `query` into its field.
fn searching(source: &str, name: &str, query: &str) -> Harness<'static, App> {
    let mut harness = opened(source, name, WIDE);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::F);
    harness.run();
    harness.get_by_role(NodeRole::TextInput).type_text(query);
    harness.run();
    harness
}

fn search_position(harness: &Harness<'_, App>) -> Option<usize> {
    harness.state().search.position()
}

/// Two `&mut` rows and two plain ones.
const MUTS: &str = "fn a(x: &mut u8) {}\nfn b() {}\nfn c(y: &mut u8) {}\nfn d() {}\n";

#[test]
fn ctrl_f_opens_the_search_and_escape_closes_it() {
    let mut harness = opened(MUTS, "find.rs", WIDE);
    assert!(harness.query_by_role(NodeRole::TextInput).is_none());
    harness.key_press_modifiers(Modifiers::COMMAND, Key::F);
    harness.run();
    assert!(harness.state().search.open);
    harness.get_by_role(NodeRole::TextInput);
    harness.key_press(Key::Escape);
    harness.run();
    assert!(!harness.state().search.open);
    assert!(harness.query_by_role(NodeRole::TextInput).is_none());
}

#[test]
fn typing_goes_to_the_first_match_and_enter_steps_round() {
    let mut harness = searching(MUTS, "steps.rs", "borrowed mutable");
    harness.get_by_label("1 of 2");
    assert_eq!(selected(&harness), Some(0));
    press(&mut harness, Key::Enter, 1);
    harness.get_by_label("2 of 2");
    assert_eq!(selected(&harness), Some(2));
    press(&mut harness, Key::Enter, 1);
    harness.get_by_label("1 of 2");
    harness.key_press_modifiers(Modifiers::SHIFT, Key::Enter);
    harness.run();
    harness.get_by_label("2 of 2");
    assert_eq!(selected(&harness), Some(2));
}

#[test]
fn the_buttons_step_too() {
    let mut harness = searching(MUTS, "buttons.rs", "&mut");
    harness.get_by_label("Next").click();
    harness.run();
    assert_eq!(selected(&harness), Some(2));
    harness.get_by_label("Previous").click();
    harness.run();
    assert_eq!(selected(&harness), Some(0));
}

#[test]
fn a_query_without_matches_says_so_and_selects_nothing() {
    let harness = searching(MUTS, "none.rs", "no such text");
    harness.get_by_label("No matches");
    assert_eq!(selected(&harness), None);
    assert_eq!(search_position(&harness), None);
}

#[test]
fn the_scope_picks_the_pane_searched() {
    let mut harness = searching(MUTS, "scope.rs", "&mut");
    harness.get_by_label("1 of 2");
    harness.get_by_label("Transcription only").click();
    harness.run();
    harness.get_by_label("No matches");
    harness.get_by_label("Source only").click();
    harness.run();
    harness.get_by_label("1 of 2");
    harness.get_by_label("Both").click();
    harness.run();
    harness.get_by_label("1 of 2");
}

#[test]
fn searching_the_transcription_shows_a_hidden_pane() {
    let mut harness = searching(MUTS, "hidden.rs", "borrowed");
    choose_layout(&mut harness, "Source");
    harness.get_by_label("No matches");
    harness.get_by_label("Transcription only").click();
    harness.run();
    assert_eq!(harness.state().layout, WindowLayout::SideBySide);
    harness.get_by_label("1 of 2");
}

#[test]
fn a_match_far_down_is_scrolled_to() {
    let mut source: String = (0..200).map(|n| format!("fn f{n}() {{}}\n")).collect();
    source.push_str("fn last(x: &mut u8) {}\n");
    let harness = searching(&source, "far.rs", "borrowed mutable");
    assert_eq!(selected(&harness), Some(200));
    assert!(harness.state().view.in_view.contains(&200));
}

#[test]
fn arrow_keys_edit_the_field_and_leave_the_selection_alone() {
    let mut harness = searching(MUTS, "typing.rs", "&mut");
    assert_eq!(selected(&harness), Some(0));
    press(&mut harness, Key::ArrowDown, 2);
    assert_eq!(selected(&harness), Some(0));
}

#[test]
fn a_new_file_is_searched_for_the_same_query() {
    let mut harness = searching(MUTS, "before_find.rs", "&mut");
    harness.get_by_label("1 of 2");
    let dropped = temp_file(
        "after_find.rs",
        "fn a(x: &mut u8, y: &mut u8, z: &mut u8) {}\n",
    );
    harness.input_mut().dropped_files = vec![Arc::new(Dropped(dropped))];
    harness.run();
    harness.get_by_label("1 of 3");
}

#[test]
fn closing_the_search_ends_the_marks() {
    let mut harness = searching(MUTS, "closed.rs", "&mut");
    assert!(!harness.state().search.marks(0, Side::Source).is_empty());
    harness.key_press(Key::Escape);
    harness.run();
    assert!(harness.state().search.marks(0, Side::Source).is_empty());
}

/// The transcription of the first span of the first line whose source is `original`.
fn rendered(harness: &Harness<'_, App>, original: &str) -> String {
    harness.state().document.as_ref().unwrap().lines[0]
        .spans
        .iter()
        .find(|span| span.original == original)
        .unwrap()
        .rendered
        .clone()
}

/// Opens the Expand menu and clicks the checkbox for `label`.
fn toggle_expansion(harness: &mut Harness<'_, App>, label: &str) {
    harness.get_by_label("Expand").click();
    harness.run();
    harness.get_by_label(label).click();
    harness.run();
}

const LIFETIME: &str = "fn f<'a>(x: &'a u8) {}\n";

#[test]
fn the_expand_menu_switches_a_category_off_and_on() {
    let mut harness = opened(LIFETIME, "expand.rs", WIDE);
    assert_eq!(rendered(&harness, "'a"), "lifetime a");
    toggle_expansion(&mut harness, "Lifetimes and labels");
    assert_eq!(
        harness.state().kept,
        [Category::Elision, Category::Lifetimes]
    );
    assert_eq!(rendered(&harness, "'a"), "'a");
    assert_eq!(
        rendered(&harness, "fn"),
        "function",
        "other categories stay on"
    );
    assert_eq!(rendered(&harness, "&"), "borrowed");
    toggle_expansion(&mut harness, "Lifetimes and labels");
    assert_eq!(harness.state().kept, [Category::Elision]);
    assert_eq!(rendered(&harness, "'a"), "lifetime a");
}

#[test]
fn a_category_left_as_written_shows_no_card() {
    let mut harness = opened("fn f() {}\n", "no_card.rs", WIDE);
    assert!(hover_shows(&mut harness, 450..900, "Declares a function."));
    toggle_expansion(&mut harness, "Keywords");
    assert!(!hover_shows(&mut harness, 0..900, "Declares a function."));
}

#[test]
fn switching_a_category_keeps_the_selection_and_searches_the_new_text() {
    let mut harness = opened(LIFETIME, "keeps.rs", WIDE);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::F);
    harness.run();
    harness
        .get_by_role(NodeRole::TextInput)
        .type_text("lifetime a");
    harness.run();
    harness.get_by_label("1 of 2");
    assert_eq!(selected(&harness), Some(0));
    toggle_expansion(&mut harness, "Lifetimes and labels");
    assert_eq!(selected(&harness), Some(0));
    harness.get_by_label("No matches");
}

#[test]
fn the_choice_holds_across_the_files_opened() {
    let mut harness = opened(LIFETIME, "first_choice.rs", WIDE);
    toggle_expansion(&mut harness, "Lifetimes and labels");
    let dropped = temp_file("second_choice.rs", LIFETIME);
    harness.input_mut().dropped_files = vec![Arc::new(Dropped(dropped))];
    harness.run();
    harness.get_by_label("second_choice.rs");
    assert_eq!(rendered(&harness, "'a"), "'a");
    assert_eq!(rendered(&harness, "fn"), "function");
}

#[test]
fn every_category_has_a_checkbox() {
    let mut harness = opened(LIFETIME, "menu.rs", WIDE);
    harness.get_by_label("Expand").click();
    harness.run();
    for category in Category::ALL {
        harness.get_by_label(category.label());
    }
}

/// Where, just inside the top of `row`, a click falls: found by clicking down the
/// line numbers until that row is selected. The search starts well clear of the
/// toolbar, whose Open button would raise the native file dialog.
fn top_of_row(harness: &mut Harness<'_, App>, row: usize) -> f32 {
    let clear_of_toolbar = harness.get_by_label("Open…").rect().max.y.ceil() as usize + 16;
    for y in (clear_of_toolbar..300).step_by(3) {
        click(harness, Pos2::new(14.0, y as f32));
        if selected(harness) == Some(row) {
            return y as f32 + 1.0;
        }
    }
    panic!("row {row} is not in view");
}

/// Clicks along `row` over `xs`, a character cell wide at a time or so, until `count`
/// tokens are related to the one clicked. A click is the pointer's press and release
/// in one frame, which keeps the search quick.
fn click_until_related(
    harness: &mut Harness<'_, App>,
    row: usize,
    xs: std::ops::Range<usize>,
    count: usize,
) -> bool {
    let y = top_of_row(harness, row);
    xs.step_by(4).any(|x| {
        let pos = Pos2::new(x as f32, y);
        harness.hover_at(pos);
        harness.drag_at(pos);
        harness.drop_at(pos);
        harness.run();
        harness.state().related.count() == count
    })
}

const NAMES: &str = "fn f(alpha: u8) -> u8 {\n    alpha + alpha\n}\n";

#[test]
fn clicking_a_name_marks_its_namesakes_on_either_pane() {
    for xs in [24..200, 450..700] {
        let mut harness = opened(NAMES, "namesakes.rs", WIDE);
        assert!(
            click_until_related(&mut harness, 0, xs.clone(), 3),
            "{xs:?}"
        );
        assert!(selected(&harness).is_some(), "the row is selected too");
    }
}

#[test]
fn clicking_a_bracket_marks_its_partner() {
    let mut harness = opened("fn f() {\n    g(1);\n}\n", "bracket.rs", WIDE);
    assert!(click_until_related(&mut harness, 1, 24..200, 2));
}

#[test]
fn clicking_away_clears_what_was_marked() {
    let mut harness = opened(NAMES, "away.rs", WIDE);
    assert!(click_until_related(&mut harness, 0, 24..200, 3));
    let y = top_of_row(&mut harness, 0);
    click(&mut harness, Pos2::new(380.0, y));
    assert_eq!(harness.state().related.count(), 0);
}

/// The text of row 0 on `side` that is marked as related to the token clicked.
fn marked_text(harness: &Harness<'_, App>, side: Side) -> Vec<String> {
    let app = harness.state();
    let lines = &app.document.as_ref().unwrap().lines;
    let text: String = lines[0].spans.iter().map(|span| side.text(span)).collect();
    app.related
        .marks(lines, 0, side)
        .into_iter()
        .map(|mark| text[mark.range].to_string())
        .collect()
}

#[test]
fn what_was_marked_survives_a_category_being_switched() {
    let mut harness = opened(LIFETIME, "survives.rs", WIDE);
    assert!(click_until_related(&mut harness, 0, 24..200, 2));
    assert_eq!(marked_text(&harness, Side::Source), ["'a", "'a"]);
    assert_eq!(
        marked_text(&harness, Side::Transcription),
        ["lifetime a", "lifetime a"]
    );
    toggle_expansion(&mut harness, "Lifetimes and labels");
    assert_eq!(rendered(&harness, "'a"), "'a");
    assert_eq!(marked_text(&harness, Side::Source), ["'a", "'a"]);
    assert_eq!(marked_text(&harness, Side::Transcription), ["'a", "'a"]);
    toggle_expansion(&mut harness, "Lifetimes and labels");
    assert_eq!(
        marked_text(&harness, Side::Transcription),
        ["lifetime a", "lifetime a"]
    );
}

#[test]
fn opening_a_file_clears_what_was_marked() {
    let mut harness = opened(NAMES, "before_related.rs", WIDE);
    assert!(click_until_related(&mut harness, 0, 24..200, 3));
    let dropped = temp_file("after_related.rs", NAMES);
    harness.input_mut().dropped_files = vec![Arc::new(Dropped(dropped))];
    harness.run();
    assert_eq!(harness.state().related.count(), 0);
}

/// A window whose file dialog answers with `answer`, and a count of how often it was asked.
fn picking(
    answer: Option<PathBuf>,
) -> (Harness<'static, App>, Arc<std::sync::atomic::AtomicUsize>) {
    let asked = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let mut app = app_with(None);
    let counter = Arc::clone(&asked);
    app.picker = Box::new(move || {
        counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        answer.clone()
    });
    (window(app, WIDE), asked)
}

fn times_asked(asked: &Arc<std::sync::atomic::AtomicUsize>) -> usize {
    asked.load(std::sync::atomic::Ordering::SeqCst)
}

#[test]
fn the_open_button_asks_for_a_file_and_opens_the_answer() {
    let (mut harness, asked) = picking(Some(temp_file("picked.rs", "fn f() {}\n")));
    harness.get_by_label("Open…").click();
    harness.run();
    assert_eq!(times_asked(&asked), 1);
    harness.get_by_label("picked.rs");
    assert!(harness.state().document.is_some());
}

#[test]
fn ctrl_o_asks_for_a_file_too() {
    let (mut harness, asked) = picking(Some(temp_file("picked_keys.rs", "fn f() {}\n")));
    harness.key_press_modifiers(Modifiers::COMMAND, Key::O);
    harness.run();
    assert_eq!(times_asked(&asked), 1);
    assert_eq!(harness.state().title, "picked_keys.rs - plene");
}

#[test]
fn a_cancelled_dialog_changes_nothing() {
    let (mut harness, asked) = picking(None);
    harness.get_by_label("Open…").click();
    harness.run();
    assert_eq!(times_asked(&asked), 1);
    assert!(harness.state().document.is_none());
    harness.get_by_label_contains("Open a Rust file");
}

#[test]
fn marks_stay_on_their_tokens_when_a_switch_removes_a_space_before_them() {
    // `&x` is `borrow x` with a space inserted between; with references left as written
    // there is no space, so the marked `x`s sit one span earlier.
    let mut harness = opened("fn f() { g(&x, x, x); }\n", "spaces.rs", WIDE);
    assert!(click_until_related(&mut harness, 0, 24..260, 3));
    assert_eq!(marked_text(&harness, Side::Transcription), ["x", "x", "x"]);
    toggle_expansion(&mut harness, "References and pointers");
    assert_eq!(marked_text(&harness, Side::Source), ["x", "x", "x"]);
    assert_eq!(marked_text(&harness, Side::Transcription), ["x", "x", "x"]);
}

/// The URLs the window asked to open over the frames that follow a click at `pos`, made
/// with the command key down when `command` is set. The key stays down through the
/// click, as it does under a real hand, and the pointer events carry it too, since
/// egui takes the modifiers from the latest event.
fn click_and_collect_urls(harness: &mut Harness<'_, App>, pos: Pos2, command: bool) -> Vec<String> {
    let held = if command {
        Modifiers::COMMAND
    } else {
        Modifiers::NONE
    };
    let button = |pressed| eframe::egui::Event::PointerButton {
        pos,
        button: eframe::egui::PointerButton::Primary,
        pressed,
        modifiers: held,
    };
    let key = |held| eframe::egui::Event::ModifiersChanged(held);
    harness.hover_at(pos);
    harness.run();
    harness.input_mut().events.extend([key(held), button(true)]);
    harness.run();
    harness.input_mut().events.push(button(false));
    let mut urls = Vec::new();
    for _ in 0..3 {
        harness.step();
        urls.extend(
            harness
                .output()
                .platform_output
                .commands
                .iter()
                .filter_map(|command| match command {
                    eframe::egui::OutputCommand::OpenUrl(open) => Some(open.url.clone()),
                    _ => None,
                }),
        );
    }
    harness.input_mut().events.push(key(Modifiers::NONE));
    harness.run();
    urls
}

#[test]
fn the_hover_card_names_the_reference_page() {
    let mut harness = opened("fn f(x: &u8) {}\n", "reference_card.rs", WIDE);
    let key = harness.ctx.format_modifiers(Modifiers::COMMAND);
    assert!(hover_shows(
        &mut harness,
        450..900,
        &format!("{key}+click: Rust reference, items/functions")
    ));
    let mut harness = opened("fn f(x: &u8) {}\n", "reference_card_anchor.rs", WIDE);
    assert!(hover_shows(
        &mut harness,
        450..900,
        "Rust reference, types/pointer#shared-references-"
    ));
}

#[test]
fn command_click_opens_the_reference_page_of_a_token() {
    let mut harness = opened("fn f() {}\n", "reference_click.rs", WIDE);
    let pos = hover_at_card(&mut harness, 450..900, "fn  →  function").unwrap();
    let urls = click_and_collect_urls(&mut harness, pos, true);
    assert_eq!(
        urls,
        ["https://doc.rust-lang.org/reference/items/functions.html"]
    );
    assert!(selected(&harness).is_some(), "it still selects the row");
}

#[test]
fn a_plain_click_and_a_token_without_a_role_open_nothing() {
    let mut harness = opened("fn f() {}\n", "reference_plain.rs", WIDE);
    let pos = hover_at_card(&mut harness, 450..900, "fn  →  function").unwrap();
    assert!(click_and_collect_urls(&mut harness, pos, false).is_empty());

    let y = top_of_row(&mut harness, 0);
    let on_name = (24..200)
        .step_by(4)
        .map(|x| Pos2::new(x as f32, y))
        .find(|pos| {
            click(&mut harness, *pos);
            harness.state().related.count() == 1
        })
        .expect("a click lands on the name f");
    assert!(click_and_collect_urls(&mut harness, on_name, true).is_empty());
}

/// An `impl` with two functions, and a short function after it.
const FOLDABLE: &str =
    "impl S {\n    fn a() {\n        x;\n    }\n    fn b() {\n        y;\n    }\n}\nfn c() {}\n";

fn shown(harness: &Harness<'_, App>) -> Vec<usize> {
    harness.state().view.shown.as_ref().unwrap().to_vec()
}

fn fold_functions(harness: &mut Harness<'_, App>) {
    harness.get_by_label("Fold functions").click();
    harness.run();
}

#[test]
fn folding_functions_hides_their_bodies_and_unfolding_shows_them_again() {
    let mut harness = opened(FOLDABLE, "fold_buttons.rs", WIDE);
    assert_eq!(shown(&harness), (0..9).collect::<Vec<_>>());
    let full = harness.state().view.rows.total();
    fold_functions(&mut harness);
    assert_eq!(shown(&harness), [0, 1, 4, 7, 8]);
    assert!(harness.state().view.rows.total() < full);
    harness.get_by_label("Unfold all").click();
    harness.run();
    assert_eq!(shown(&harness), (0..9).collect::<Vec<_>>());
    assert_eq!(harness.state().view.rows.total(), full);
}

#[test]
fn the_arrows_move_over_the_rows_that_are_shown() {
    let mut harness = opened(FOLDABLE, "fold_arrows.rs", WIDE);
    fold_functions(&mut harness);
    press(&mut harness, Key::ArrowDown, 1);
    assert_eq!(selected(&harness), Some(0));
    for expected in [1, 4, 7, 8, 8] {
        press(&mut harness, Key::ArrowDown, 1);
        assert_eq!(selected(&harness), Some(expected));
    }
    for expected in [7, 4, 1, 0, 0] {
        press(&mut harness, Key::ArrowUp, 1);
        assert_eq!(selected(&harness), Some(expected));
    }
}

#[test]
fn left_folds_the_body_around_the_selected_row_and_right_unfolds_it() {
    let mut harness = opened(FOLDABLE, "fold_keys.rs", WIDE);
    press(&mut harness, Key::ArrowDown, 3);
    assert_eq!(selected(&harness), Some(2), "inside the first function");
    press(&mut harness, Key::ArrowLeft, 1);
    assert_eq!(shown(&harness), [0, 1, 4, 5, 6, 7, 8]);
    assert_eq!(selected(&harness), Some(1), "the row that holds it now");
    press(&mut harness, Key::ArrowLeft, 1);
    assert_eq!(shown(&harness), [0, 8], "then the impl around it");
    assert_eq!(selected(&harness), Some(0));
    press(&mut harness, Key::ArrowRight, 1);
    assert_eq!(
        shown(&harness),
        [0, 1, 4, 5, 6, 7, 8],
        "the impl opens again"
    );
    press(&mut harness, Key::ArrowDown, 1);
    press(&mut harness, Key::ArrowRight, 1);
    assert_eq!(shown(&harness), (0..9).collect::<Vec<_>>());
    press(&mut harness, Key::ArrowRight, 1);
    assert_eq!(shown(&harness).len(), 9, "nothing folded at this row");
}

#[test]
fn the_arrows_leave_a_row_outside_every_body_alone() {
    let mut harness = opened(FOLDABLE, "fold_outside.rs", WIDE);
    press(&mut harness, Key::ArrowDown, 9);
    assert_eq!(selected(&harness), Some(8));
    press(&mut harness, Key::ArrowLeft, 1);
    assert_eq!(
        shown(&harness).len(),
        9,
        "`fn c() {{}}` has nothing to hide"
    );
}

#[test]
fn clicking_the_marker_beside_an_opening_line_folds_and_unfolds() {
    let mut harness = opened(FOLDABLE, "fold_marker.rs", WIDE);
    let y = top_of_row(&mut harness, 1);
    let marker = (14..40).step_by(2).find(|x| {
        click(&mut harness, Pos2::new(*x as f32, y));
        shown(&harness).len() < 9
    });
    let x = marker.expect("a click in the marker folds the body") as f32;
    assert_eq!(shown(&harness), [0, 1, 4, 5, 6, 7, 8]);
    click(&mut harness, Pos2::new(x, y));
    assert_eq!(shown(&harness).len(), 9, "and a second click opens it");
}

#[test]
fn the_marker_of_a_row_with_no_body_does_nothing() {
    let mut harness = opened(FOLDABLE, "fold_no_marker.rs", WIDE);
    let y = top_of_row(&mut harness, 2);
    for x in (14..40).step_by(2) {
        click(&mut harness, Pos2::new(x as f32, y));
    }
    assert_eq!(shown(&harness).len(), 9);
}

#[test]
fn folding_away_the_selected_row_selects_the_row_that_holds_it() {
    let mut harness = opened(FOLDABLE, "fold_selection.rs", WIDE);
    press(&mut harness, Key::ArrowDown, 6);
    assert_eq!(selected(&harness), Some(5));
    fold_functions(&mut harness);
    assert_eq!(selected(&harness), Some(4));
}

#[test]
fn a_search_match_inside_a_fold_unfolds_it() {
    let mut harness = opened(FOLDABLE, "fold_search.rs", WIDE);
    fold_functions(&mut harness);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::F);
    harness.run();
    harness.get_by_role(NodeRole::TextInput).type_text("y;");
    harness.run();
    assert_eq!(selected(&harness), Some(5));
    assert_eq!(shown(&harness), [0, 1, 4, 5, 6, 7, 8], "only b was opened");
}

#[test]
fn folds_survive_a_category_being_switched_and_end_with_the_file() {
    let mut harness = opened(FOLDABLE, "fold_survives.rs", WIDE);
    fold_functions(&mut harness);
    toggle_expansion(&mut harness, "Keywords");
    assert_eq!(shown(&harness), [0, 1, 4, 7, 8]);
    let dropped = temp_file("fold_next.rs", FOLDABLE);
    harness.input_mut().dropped_files = vec![Arc::new(Dropped(dropped))];
    harness.run();
    assert_eq!(shown(&harness).len(), 9);
}

#[test]
fn a_file_without_bodies_has_nothing_to_fold() {
    let mut harness = opened("use a;\nfn f() {}\n", "fold_none.rs", WIDE);
    fold_functions(&mut harness);
    assert_eq!(shown(&harness), [0, 1]);
    assert!(harness.state().view.folding.is_empty());
}

/// A window opened on `LIFETIME` with `settings`, whose file dialog refuses.
fn with_settings(settings: Settings, name: &str) -> Harness<'static, App> {
    let file = temp_file(name, LIFETIME);
    window(app_from(settings, Some(&file)), WIDE)
}

/// A path for a config file of its own that does not exist yet.
fn config_path(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join("plene-gui-tests").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    dir.join("plene").join("config.toml")
}

#[test]
fn the_settings_say_what_is_left_as_written_from_the_start() {
    let harness = with_settings(
        Settings {
            kept: vec![Category::Lifetimes],
            ..Settings::default()
        },
        "settings_start.rs",
    );
    assert_eq!(rendered(&harness, "'a"), "'a");
    assert_eq!(rendered(&harness, "fn"), "function");
    assert_eq!(harness.state().kept, [Category::Lifetimes]);
}

#[test]
fn a_change_to_the_expand_menu_is_saved_where_the_settings_say() {
    let path = config_path("saves");
    let mut harness = with_settings(
        Settings {
            save_to: Some(path.clone()),
            ..Settings::default()
        },
        "settings_save.rs",
    );
    assert!(!path.exists(), "nothing is written until something changes");
    toggle_expansion(&mut harness, "Lifetimes and labels");
    toggle_expansion(&mut harness, "Visibility");
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "keep = [\"visibility\", \"lifetimes\"]\n"
    );
    toggle_expansion(&mut harness, "Visibility");
    toggle_expansion(&mut harness, "Lifetimes and labels");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "keep = []\n");
    assert!(
        harness
            .query_by_label_contains("settings not saved")
            .is_none()
    );
}

#[test]
fn nothing_is_saved_when_the_settings_name_no_file() {
    let mut harness = with_settings(Settings::default(), "settings_unsaved.rs");
    toggle_expansion(&mut harness, "Lifetimes and labels");
    assert_eq!(
        harness.state().kept,
        [Category::Elision, Category::Lifetimes]
    );
    assert!(
        harness
            .query_by_label_contains("settings not saved")
            .is_none()
    );
}

#[test]
fn a_save_that_fails_is_shown_until_one_works() {
    let dir = std::env::temp_dir().join("plene-gui-tests").join("blocked");
    std::fs::create_dir_all(&dir).unwrap();
    let blocker = dir.join("blocker");
    std::fs::write(&blocker, "").unwrap();
    let mut harness = with_settings(
        Settings {
            save_to: Some(blocker.join("config.toml")),
            ..Settings::default()
        },
        "settings_blocked.rs",
    );
    toggle_expansion(&mut harness, "Lifetimes and labels");
    harness.get_by_label_contains("settings not saved: ");
    assert_eq!(rendered(&harness, "'a"), "'a", "the change still applies");

    harness.state_mut().save_to = Some(config_path("unblocked"));
    toggle_expansion(&mut harness, "Lifetimes and labels");
    assert!(
        harness
            .query_by_label_contains("settings not saved")
            .is_none()
    );
}

#[test]
fn problems_reading_the_settings_are_shown_for_the_session() {
    let harness = with_settings(
        Settings {
            problems: vec!["warning: c.toml: skipping unknown category `x`".to_string()],
            ..Settings::default()
        },
        "settings_problems.rs",
    );
    harness.get_by_label("warning: c.toml: skipping unknown category `x`");
}

const ELIDED: &str = "fn f(x: &u8) -> &u8 {}\n";

/// What the last `&` of the first line reads as, which is the one in the return type.
fn return_reference(harness: &Harness<'_, App>) -> String {
    harness.state().document.as_ref().unwrap().lines[0]
        .spans
        .iter()
        .rfind(|span| span.original == "&")
        .unwrap()
        .rendered
        .clone()
}

#[test]
fn elided_lifetimes_start_off_and_the_menu_turns_them_on_and_off() {
    let mut harness = opened(ELIDED, "elided.rs", WIDE);
    assert_eq!(return_reference(&harness), "borrowed");
    assert_eq!(harness.state().kept, [Category::Elision]);
    toggle_expansion(&mut harness, "Elided lifetimes in return types");
    assert_eq!(return_reference(&harness), "borrowed (from x) ");
    assert!(harness.state().kept.is_empty());
    toggle_expansion(&mut harness, "Elided lifetimes in return types");
    assert_eq!(return_reference(&harness), "borrowed");
}

#[test]
fn turning_elision_on_is_saved_as_expand_and_off_again_as_nothing() {
    let path = config_path("saves_expand");
    let mut harness = with_settings(
        Settings {
            save_to: Some(path.clone()),
            ..Settings::default()
        },
        "settings_expand.rs",
    );
    toggle_expansion(&mut harness, "Elided lifetimes in return types");
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "keep = []\nexpand = [\"elision\"]\n"
    );
    toggle_expansion(&mut harness, "Lifetimes and labels");
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "keep = [\"lifetimes\"]\nexpand = [\"elision\"]\n"
    );
    toggle_expansion(&mut harness, "Elided lifetimes in return types");
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "keep = [\"lifetimes\"]\n"
    );
}

#[test]
fn a_window_started_with_elision_expanded_shows_it_from_the_start() {
    let mut app = App::new(
        Edition::default(),
        Ok((Glossary::default(), Vec::new())),
        Settings {
            kept: Vec::new(),
            ..Settings::default()
        },
        Some(&temp_file("settings_elided.rs", ELIDED)),
    );
    app.picker = Box::new(refuse_dialog);
    let harness = window(app, WIDE);
    assert_eq!(return_reference(&harness), "borrowed (from x) ");
}

/// A struct whose only changed line is a field, then a function whose body is plain.
const PARTLY_CHANGED: &str =
    "struct S {\n    a: &'static u8,\n    b: u8,\n}\nfn f() {\n    x;\n}\nfn g() {}\n";

fn toggle_changed_only(harness: &mut Harness<'_, App>) {
    harness.get_by_label("Changed only").click();
    harness.run();
}

#[test]
fn changed_only_shows_the_changed_lines_in_every_layout_and_all_of_them_again() {
    let mut harness = opened(PARTLY_CHANGED, "changed.rs", WIDE);
    assert_eq!(shown(&harness).len(), 8, "off at start");
    toggle_changed_only(&mut harness);
    for layout in WindowLayout::ALL {
        choose_layout(&mut harness, layout.label());
        assert_eq!(shown(&harness), [1, 4, 7], "{layout:?}");
    }
    let texts = painted_texts(&harness);
    for number in ["2", "5", "8"] {
        assert!(texts.iter().any(|text| text == number), "{number}");
    }
    assert!(!texts.iter().any(|text| text == "1"), "{texts:?}");
    toggle_changed_only(&mut harness);
    assert_eq!(shown(&harness).len(), 8);
}

#[test]
fn the_arrows_move_over_the_changed_lines() {
    let mut harness = opened(PARTLY_CHANGED, "changed_arrows.rs", WIDE);
    toggle_changed_only(&mut harness);
    for expected in [1, 4, 7, 7] {
        press(&mut harness, Key::ArrowDown, 1);
        assert_eq!(selected(&harness), Some(expected));
    }
}

#[test]
fn a_selection_that_changed_only_hides_moves_up_to_a_line_it_keeps() {
    let mut harness = opened(PARTLY_CHANGED, "changed_selection.rs", WIDE);
    press(&mut harness, Key::ArrowDown, 6);
    assert_eq!(selected(&harness), Some(5));
    toggle_changed_only(&mut harness);
    assert_eq!(selected(&harness), Some(4));
}

#[test]
fn changed_only_keeps_the_selection_in_view() {
    let source = format!("{}fn last() {{}}\n", "x;\nfn f() {}\n".repeat(200));
    let mut harness = opened(&source, "changed_in_view.rs", WIDE);
    toggle_changed_only(&mut harness);
    press(&mut harness, Key::ArrowDown, 101);
    assert_eq!(selected(&harness), Some(201));
    toggle_changed_only(&mut harness);
    assert!(harness.state().view.in_view.contains(&201));
}

#[test]
fn switching_a_category_finds_the_changed_lines_again() {
    let mut harness = opened(PARTLY_CHANGED, "changed_expand.rs", WIDE);
    toggle_changed_only(&mut harness);
    toggle_expansion(&mut harness, "Keywords");
    assert_eq!(shown(&harness), [1]);
    toggle_expansion(&mut harness, "Keywords");
    assert_eq!(shown(&harness), [1, 4, 7]);
}

#[test]
fn a_folded_body_keeps_its_opening_line_though_it_is_unchanged() {
    let mut harness = opened(PARTLY_CHANGED, "changed_fold.rs", WIDE);
    toggle_changed_only(&mut harness);
    press(&mut harness, Key::ArrowDown, 1);
    press(&mut harness, Key::ArrowLeft, 1);
    assert_eq!(shown(&harness), [0, 4, 7]);
    assert_eq!(selected(&harness), Some(0));
    harness.get_by_label("Unfold all").click();
    harness.run();
    assert_eq!(shown(&harness), [1, 4, 7]);
}

#[test]
fn changed_only_searches_the_changed_lines() {
    let mut harness = searching(PARTLY_CHANGED, "changed_search.rs", "u8");
    harness.get_by_label("1 of 4");
    toggle_changed_only(&mut harness);
    harness.get_by_label("1 of 2");
    assert_eq!(shown(&harness), [1, 4, 7]);
    toggle_changed_only(&mut harness);
    harness.get_by_label("1 of 4");
}

#[test]
fn a_file_with_no_changed_line_says_so() {
    let mut harness = opened("x!();\n", "changed_none.rs", WIDE);
    let message = "No line of this file changes in the transcription.";
    assert!(harness.query_by_label(message).is_none());
    toggle_changed_only(&mut harness);
    harness.get_by_label(message);

    let mut empty = opened("", "changed_empty.rs", WIDE);
    toggle_changed_only(&mut empty);
    assert!(empty.query_by_label(message).is_none());
}

#[test]
fn changed_only_holds_across_the_files_opened() {
    let mut harness = window(app_with(None), WIDE);
    toggle_changed_only(&mut harness);
    let dropped = temp_file("changed_next.rs", PARTLY_CHANGED);
    harness.input_mut().dropped_files = vec![Arc::new(Dropped(dropped))];
    harness.run();
    assert_eq!(shown(&harness), [1, 4, 7]);
}

/// Replaces an open file's contents as an editor's save would, a while ago, so that it
/// has settled.
fn save_over(harness: &mut Harness<'_, App>, name: &str, contents: impl AsRef<[u8]>) {
    let path = std::env::temp_dir().join("plene-gui-tests").join(name);
    std::fs::write(&path, contents).unwrap();
    std::fs::File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(SystemTime::now() - Duration::from_secs(10))
        .unwrap();
    harness.run();
}

#[test]
fn a_file_saved_over_is_read_again_and_the_selection_follows_its_line() {
    let mut harness = numbered(5, "reload.rs", WIDE);
    press(&mut harness, Key::ArrowDown, 3);
    assert_eq!(selected(&harness), Some(2));
    save_over(
        &mut harness,
        "reload.rs",
        "use a;\nuse b;\nfn f0() {}\nfn f1() {}\nfn f2() {}\n",
    );
    assert_eq!(shown(&harness).len(), 5);
    assert_eq!(rendered(&harness, "use"), "use");
    assert_eq!(selected(&harness), Some(4));
}

#[test]
fn an_edited_line_stays_selected_and_a_deleted_one_does_not() {
    let mut harness = numbered(3, "reload_edit.rs", WIDE);
    press(&mut harness, Key::ArrowDown, 2);
    save_over(
        &mut harness,
        "reload_edit.rs",
        "fn f0() {}\nfn renamed() {}\nfn f2() {}\n",
    );
    assert_eq!(selected(&harness), Some(1));
    save_over(&mut harness, "reload_edit.rs", "fn f0() {}\nfn f2() {}\n");
    assert_eq!(selected(&harness), None);
}

#[test]
fn a_reload_keeps_the_lines_in_view_where_they_were() {
    let mut harness = numbered(200, "reload_scroll.rs", WIDE);
    press(&mut harness, Key::PageDown, 3);
    let top = harness.state().view.top_row();
    let cut = harness.state().view.top_cut;
    assert!(top > 0);
    let source: String = (0..200).map(|n| format!("fn f{n}() {{}}\n")).collect();
    save_over(
        &mut harness,
        "reload_scroll.rs",
        format!("{}{source}", "use a;\n".repeat(10)),
    );
    assert_eq!(harness.state().view.top_row(), top + 10);
    let after = harness.state().view.top_cut;
    assert!((after - cut).abs() < 0.5, "{cut} then {after}");
}

#[test]
fn folds_follow_their_bodies_through_a_reload() {
    let mut harness = opened(FOLDABLE, "reload_folds.rs", WIDE);
    fold_functions(&mut harness);
    let edited = format!("use a;\n{}", FOLDABLE.replace("x;", "x;\n        z;"));
    save_over(&mut harness, "reload_folds.rs", edited);
    assert_eq!(shown(&harness), [0, 1, 2, 6, 9, 10]);
}

#[test]
fn a_reload_searches_the_new_text_and_clears_the_marks() {
    let mut harness = searching(MUTS, "reload_search.rs", "&mut");
    harness.get_by_label("1 of 2");
    let document = harness.state_mut().document.take().unwrap();
    harness.state_mut().related.select(&document.lines, 0, 0);
    harness.state_mut().related.select(&document.lines, 0, 2);
    harness.state_mut().document = Some(document);
    assert!(harness.state().related.count() > 0);
    save_over(&mut harness, "reload_search.rs", "fn a(x: &mut u8) {}\n");
    harness.get_by_label("1 of 1");
    assert_eq!(harness.state().related.count(), 0);
}

#[test]
fn a_reload_that_fails_is_reported_and_keeps_the_text_until_one_works() {
    let source = "fn f0() {}\nfn f1() {}\n";
    let mut harness = numbered(2, "reload_fails.rs", WIDE);
    save_over(&mut harness, "reload_fails.rs", b"\xff\xfe");
    harness.get_by_label_contains("reload_fails.rs: ");
    assert_eq!(shown(&harness).len(), 2);
    save_over(&mut harness, "reload_fails.rs", source);
    assert!(
        harness
            .query_by_label_contains("reload_fails.rs: ")
            .is_none()
    );
    assert_eq!(shown(&harness).len(), 2);
}

#[test]
fn a_file_that_is_deleted_stays_shown() {
    let mut harness = numbered(2, "reload_deleted.rs", WIDE);
    std::fs::remove_file(std::env::temp_dir().join("plene-gui-tests/reload_deleted.rs")).unwrap();
    harness.run();
    assert_eq!(shown(&harness).len(), 2);
    assert!(harness.state().open_error.is_none());
}

#[test]
fn an_open_file_is_looked_at_again_without_input() {
    let harness = numbered(2, "reload_poll.rs", WIDE);
    let window = &harness.output().viewport_output[&ViewportId::ROOT];
    assert!(window.repaint_delay <= FILE_CHECK_INTERVAL);
}

#![cfg(feature = "terminal")]
//! Exercise output without initializing a terminal backend.
use bd_ui::{List, ListItem, ListOptions, Theme};
fn list() -> List<u8> {
    List::new(
        "Config",
        vec![
            ListItem::new("Models", "local", "Pick a model", 1),
            ListItem::new("Editor", "Emacs", "Edit bindings", 2),
            ListItem::new("Bluetooth", "界", "Device", 3),
        ],
    )
}

#[test]
fn arrows_filter_and_percentages() {
    let mut state = list();
    state.move_by(1);
    assert_eq!(state.selected(), Some(&2));
    state.insert("~80 bluetoth");
    assert_eq!(state.selected(), Some(&3));
    let panel = state.render((80, 20), Theme::Vesper, ListOptions::default());
    let text = panel
        .buffer
        .content()
        .iter()
        .map(|c| c.symbol())
        .collect::<String>();
    assert!(text.contains("88%"));
    state.insert(" |");
    assert_eq!(state.selected(), None);
    assert!(state.clear());
    state.move_by(-1);
    assert_eq!(state.selected(), Some(&1));
}

#[test]
fn narrow_frames_and_hostile_labels() {
    let mut state = List::new(
        "Config",
        vec![ListItem::new(
            "界🦀\x1b]52;abc",
            "\u{202e}key",
            "test\nsecond",
            (),
        )],
    );
    state.insert("界");
    for size in [
        (0, 0),
        (1, 1),
        (20, 6),
        (33, 10),
        (60, 22),
        (90, 23),
        (320, 100),
    ] {
        for theme in Theme::ALL {
            let panel = state.render(size, theme, ListOptions::default());
            assert!(panel.buffer.area.width + panel.left <= size.0);
            assert!(panel.buffer.area.height + panel.top <= size.1);
            let rows = panel.styled_rows().unwrap().join("");
            assert!(!rows.contains(['\n', '\u{202e}']) && !rows.contains("\x1b]"));
        }
    }
}

#[test]
fn exact_line_anchors_and_focus_survive_resize() {
    let mut state = List::new(
        "Preview",
        vec![
            ListItem::new("draft", "", "", 1),
            ListItem::new("drafts", "", "", 2),
        ],
    );
    state.focus(|n| *n == 2);
    assert_eq!(state.selected(), Some(&2));
    state.insert("^draft$");
    assert_eq!(state.selected(), Some(&1));
    state.focus(|n| *n == 2);
    for size in [(80, 24), (33, 10), (180, 40)] {
        let panel = state.render(size, Theme::Mono, ListOptions::default());
        assert!(!panel.styled_rows().unwrap().join("").contains("38;5"));
        assert_eq!(state.selected(), Some(&1));
    }
}

#[test]
fn rejected_paste_cannot_activate_a_stale_selection() {
    let mut state = list();
    state.insert("bltth");
    assert_eq!(state.selected(), Some(&3));
    state.insert("line\n");
    assert_eq!(state.selected(), None);
    state.replace(vec![ListItem::new("Bluetooth", "", "", 3)]);
    assert_eq!(state.selected(), None);
    state.backspace();
    assert_eq!(state.selected(), Some(&3));
    state.insert(&"x".repeat(257));
    assert_eq!(state.selected(), None);
    assert!(state.clear());
    assert_eq!(state.selected(), Some(&3));
}

#[test]
fn reordered_rows_keep_their_typed_action() {
    let mut state = list();
    state.move_by(1);
    state.replace_by_key(
        vec![
            ListItem::new("Editor", "Vi", "", 2),
            ListItem::new("Models", "local", "", 1),
        ],
        |id| *id,
    );
    assert_eq!(state.selected(), Some(&2));
    state.reject_filter();
    state.replace_by_key(vec![ListItem::new("Editor", "Vi", "", 2)], |id| *id);
    assert!(state.selected().is_none());
}

#[test]
fn activity_frames_fit_one_cell_and_respect_motion_and_ascii() {
    use bd_ui::Spinner;
    use unicode_width::UnicodeWidthChar;
    for tick in 0..20 {
        assert_eq!(Spinner::Dots.frame(tick).width(), Some(1));
        assert_ne!(Spinner::Dots.frame(tick), Spinner::Dots.frame(tick + 1));
        assert!(Spinner::Ascii.frame(tick).is_ascii());
        assert_eq!(Spinner::Still.frame(tick), '*');
    }
    for (ascii, reduced_motion, expected) in
        [(true, false, "/"), (false, true, "*"), (false, false, "⠙")]
    {
        let mut design: bd_ui::Design = Theme::Vesper.into();
        design.ascii = ascii;
        design.reduced_motion = reduced_motion;
        let mut canvas = bd_ui::Canvas::new(8, 1, design);
        canvas.spinner(canvas.area(), Spinner::default(), 1, "Work");
        assert_eq!(canvas.finish().buffer[(0, 0)].symbol(), expected);
    }
}

#[test]
fn selected_spinners_hold_the_label_column_and_honor_the_design() {
    use bd_ui::Spinner::*;
    use unicode_width::UnicodeWidthChar;
    for style in [
        Dots,
        Dots9,
        Dots10,
        Arc,
        CircleQuarters,
        GrowVertical,
        GrowHorizontal,
    ] {
        for tick in 0..24 {
            assert_eq!(style.frame(tick).width(), Some(1));
            assert_ne!(style.frame(tick), style.frame(tick + 1));
        }
        let draw = |ascii, reduced_motion, tick| {
            let mut design: bd_ui::Design = Theme::Mono.into();
            design.ascii = ascii;
            design.reduced_motion = reduced_motion;
            let mut c = bd_ui::Canvas::new(6, 1, design);
            c.spinner(c.area(), style, tick, "Wait");
            c.finish().plain_rows().remove(0)
        };
        assert_eq!(draw(false, false, 2), format!("{} Wait", style.frame(2)));
        assert!(draw(true, false, 3).is_ascii());
        assert_eq!(draw(false, true, 1), draw(false, true, 4));
    }
}

#[test]
fn scanner_reflects_clips_and_stops_without_losing_its_track() {
    use bd_ui::{Canvas, Design, Rect, Role};
    let draw = |width, tick, ascii, reduced_motion| {
        let mut design: Design = Theme::Mono.into();
        design.ascii = ascii;
        design.reduced_motion = reduced_motion;
        let mut c = Canvas::new(11, 2, design);
        c.text(0, 0, 11, "L         R", Role::Body);
        c.scanner(Rect::new(1, 0, width, 1), tick, Role::Error);
        c.finish().plain_rows().remove(0)
    };
    for (tick, expected) in (0..9).chain((1..8).rev()).enumerate() {
        let line = draw(9, tick, false, false);
        assert!(line.starts_with('L') && line.ends_with('R'));
        assert_eq!(line.chars().position(|c| c == '█'), Some(expected + 1));
        assert_eq!(line, draw(9, tick + 16, false, false));
    }
    assert_eq!(draw(0, 0, false, false), "L         R");
    assert_eq!(draw(1, usize::MAX, false, false), "L█        R");
    assert!(draw(15, usize::MAX, true, false).is_ascii());
    assert_eq!(draw(9, 2, false, true), draw(9, 7, false, true));
}

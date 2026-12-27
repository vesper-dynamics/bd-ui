#![cfg(feature = "terminal")]
//! Validate the painted history surface independently of a terminal backend.
use bd_ui::{
    Theme,
    history::{Row, capacity, render},
};

fn result(command: &str, selected: bool) -> Row<'_> {
    Row {
        command,
        selected,
        directory: "/work",
        elapsed_ms: 3,
        status: 0,
        similarity: None,
        highlights: &[],
    }
}

#[test]
fn best_hit_touches_the_filter_and_filter_stays_put() {
    let size = (100, 30);
    let slots = capacity(size, 42);
    let entries = [result("echo other", false), result("echo best", true)];
    let draw = |query, rows: &[Row<'_>]| {
        render(size, Theme::Matrix, query, None, rows.len(), slots, rows)
            .styled_rows()
            .unwrap()
    };
    let initial = draw("", &entries);
    let filtered = draw("best", &entries[1..]);
    let empty = draw("none", &[]);
    let input = initial.len() - 2;
    assert!(initial[input - 2].contains("echo other"));
    assert!(initial[input - 1].contains("echo best"));
    assert!(initial[input - 1].contains("48;5;22"));
    assert!(initial[input].contains("2 results"));
    assert!(filtered[input].contains("Search  best▏"));
    assert!(filtered[input].contains("38;5;46"));
    assert!(filtered[input].contains("1 result"));
    assert!(!filtered.join("").contains("echo other"));
    assert!(empty[input - 1].contains("No matches"));
    assert!(empty[input].contains("Search  none▏"));
}

#[test]
fn narrow_unicode_late_match_and_untrusted_text() {
    let command = format!("{}café\n\x1b]52;", "界".repeat(80));
    let start = command.find("café").unwrap();
    let mut row = result(&command, true);
    let span = start..start + 5;
    row.highlights = std::slice::from_ref(&span);
    let query = format!("{}\u{202e}café", "é".repeat(90));
    for size in [(0, 0), (1, 1), (4, 3), (5, 7), (27, 10), (150, 40)] {
        let slots = capacity(size, 1);
        let panel = render(
            size,
            Theme::Matrix,
            &query,
            None,
            1,
            slots,
            std::slice::from_ref(&row),
        );
        assert!(panel.buffer.area.width <= size.0 && panel.buffer.area.height <= size.1);
        let rows = panel.styled_rows().unwrap();
        let text = rows.join("");
        assert!(!text.contains(['\n', '\u{202e}']) && !text.contains("\x1b]"));
        if size.0 >= 27 {
            assert!(rows[rows.len() - 2].contains("café▏"));
            assert!(rows[rows.len() - 3].contains("4mcafé"));
            assert!(text.contains('↵'));
        }
    }
}

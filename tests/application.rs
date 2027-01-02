#![cfg(feature = "terminal")]
//! Host-independent behavior and rendering invariants.
use bd_ui::*;

#[test]
fn no_modal_or_password_leaks() {
    let mut f = Focus::new(vec![1, 2]);
    f.cycle(true);
    f.push(vec![3]);
    assert!(!f.select(&1));
    assert!(f.pop());
    assert_eq!(f.current(), Some(&2));
    let mut input = Field::new(FieldKind::Password, 64);
    assert!(input.insert("猫👩‍💻"));
    input.delete(true);
    assert_eq!(input.display(false), "•");
    input.select_all();
    assert!(input.copy().is_none());
    assert!(!input.insert("oops\n"));
    assert_eq!(input.value(), "猫");
    let mut n = Field::new(FieldKind::Number, 2);
    assert!(!n.insert("1a"));
    assert!(n.insert("23"));
    assert!(!n.insert("4"));
    let mut menu = Choice::new(vec![(1, true), (2, false), (3, true)]);
    menu.cycle(false);
    assert_eq!(menu.selected(), Some(&3));
}

#[test]
fn lazy_view_and_borders() {
    let mut c = Canvas::new(80, 22, Theme::Vesper);
    let inner = c.frame(c.area(), Frame::new("Test"));
    let mut rendered = 0;
    c.rows(inner, Viewport { offset: 999_999 }, 1_000_000, |c, i, a| {
        rendered += 1;
        c.label(a, &i.to_string(), Role::Body);
    });
    assert_eq!(rendered, 20);
    let rows = c.finish().styled_rows().unwrap();
    assert!(rows[0].contains('╭') && rows[20].contains("999999"));
    for w in 0..40 {
        let mut c = Canvas::new(w, 3, Theme::Mono);
        let mut split = Split {
            direction: Direction::Horizontal,
            percent: 80,
            minimum: 4,
        };
        split.drag(100, w as u16);
        let [a, b, d] = split.areas(c.area());
        assert_eq!(a.width + b.width + d.width, c.area().width);
        c.frame(a, Frame::new("hi\x1b"));
        c.dialog("safe", "### heading\ntext\x07", "Esc");
        assert!(!c.finish().styled_rows().unwrap().join("").contains('\x07'));
    }
}

#[test]
fn truecolor_ascii_and_host_branding() {
    let mut design = Design::paper();
    design.style_mut(Role::Accent).fg = Ink::Rgb(1, 2, 3);
    design.border = Border::Ascii;
    let mut c = Canvas::new(40, 5, design);
    let a = c.frame(c.area(), Frame::new("Sample"));
    c.label(a, "hi", Role::Accent);
    let rows = c.finish().styled_rows().unwrap();
    assert!(rows[0].contains('+') && rows[1].contains("38;2;1;2;3"));
    let list = List::<()>::new("Choices", vec![]);
    let rows = list
        .render((60, 15), Theme::Vesper, ListOptions::default())
        .styled_rows()
        .unwrap();
    assert!(!rows.join("").contains("Weft"));
}

#[test]
fn chart_uses_its_whole_height_and_scales_only_visible_points() {
    let mut canvas = Canvas::new(3, 2, Theme::default());
    canvas.sparkline(canvas.area(), &[u64::MAX, 0, 1, 2], Role::Series1);
    let panel = canvas.finish();
    assert_eq!(panel.buffer[(1, 0)].symbol(), " ");
    assert_eq!(panel.buffer[(1, 1)].symbol(), "█");
    assert_eq!(panel.buffer[(2, 0)].symbol(), "█");
}

#[test]
fn caret_survives_narrow_views_and_snapshots_keep_wide_graphemes() {
    let mut field = Field::new(FieldKind::Text, 128);
    assert!(field.insert("猫abcdefg"));
    field.move_by(-7, false);
    let mut canvas = Canvas::new(8, 3, Theme::default());
    canvas.field(Rect::new(0, 0, 5, 1), &field, true, "");
    canvas.field(Rect::new(0, 1, 1, 1), &field, true, "");
    let mut secret = Field::new(FieldKind::Password, 16);
    assert!(secret.insert("secret"));
    canvas.field(Rect::new(0, 2, 8, 1), &secret, true, "");
    assert_eq!(canvas.finish().plain_rows(), ["猫▏a…", "▏", "••••••▏"]);
}

#[test]
fn nested_tree_updates_and_clipped_widgets_stay_local() {
    let nodes = [(0, 1), (1, 2), (2, 3), (1, 4), (0, 5)];
    let mut tree = Tree::<usize>::default();
    let visible = |tree: &Tree<usize>| {
        tree.visible(nodes.iter().map(|(depth, key)| (*depth, key, *key)))
            .map(|(_, _, key)| key)
            .collect::<Vec<_>>()
    };
    tree.toggle(2);
    assert_eq!(visible(&tree), [1, 2, 4, 5]);
    tree.toggle(1);
    assert_eq!(visible(&tree), [1, 5]);
    tree.toggle(1);
    assert_eq!(visible(&tree), [1, 2, 4, 5]);

    let mut canvas = Canvas::new(18, 6, Theme::Mono);
    let inner = canvas.frame(
        canvas.area(),
        Frame {
            glyphs: Some(symbols::border::DOUBLE),
            ..Frame::new("Parent")
        },
    );
    canvas.region(inner, |child| {
        child.widget(child.area(), widgets::paragraph::Paragraph::new("child"));
    });
    let lines = canvas.finish().plain_rows();
    assert!(lines[0].starts_with('╔'));
    assert!(lines[1].starts_with("║ child") && lines[1].ends_with('║'));
}

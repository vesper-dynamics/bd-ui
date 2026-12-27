#![cfg(feature = "terminal")]
//! Exercise the application contracts without a device or clock.
use bd_ui::{interaction::*, schedule::*, surface::*, *};

#[test]
fn layout_focus_and_capture_share_bounds() {
    let mut router = Router::default();
    let cells = grid(Rect::new(2, 4, 21, 5), 2, 2, 1);
    assert_eq!(cells[3], Rect::new(13, 7, 10, 2));
    router.layout(cells.iter().enumerate().map(|(id, r)| Target::new(id, *r)));
    router.navigate(Arrow::Right);
    assert_eq!(router.focus(), Some(1));
    router.navigate(Arrow::Down);
    assert_eq!(router.focus(), Some(3));
    assert_eq!(
        router.pointer(PointEvent::Down, Position::new(3, 5)),
        Some(0)
    );
    assert_eq!(
        router.pointer(PointEvent::Drag, Position::new(17, 8)),
        Some(0)
    );
    router.open([Target::new(5, cells[1])]);
    assert_eq!(router.pointer(PointEvent::Down, Position::new(3, 5)), None);
    assert_eq!(router.focus(), Some(5));
    router.close();
    assert_eq!(router.focus(), Some(0));
    assert_eq!(router.pointer(PointEvent::Drag, Position::new(17, 8)), None);
    router.layout([Target::new(1, cells[1])]);
    assert_eq!(router.focus(), Some(1));
}
#[test]
fn budget_and_incremental_output() {
    let design = Theme::Vesper.into();
    assert!(Canvas::try_sized(usize::MAX, 2, design, 100).is_err());
    let mut surface = Surface::default();
    let mut draw = |n| {
        surface
            .draw((520, 160), Theme::Vesper.into(), |c| {
                c.text(0, 4, 10, &format!("猫{n}"), Role::Active);
            })
            .unwrap()
            .stats
    };
    assert_eq!(draw(1).encoded, 160);
    assert_eq!(draw(1).encoded, 0);
    assert_eq!(draw(2).encoded, 1);
}
#[test]
fn independent_deadlines_coalesce_and_never_drift() {
    let mut clock = Schedule::default();
    clock.every("cpu", 0, 250);
    clock.every("disk", 0, 2000);
    assert_eq!(clock.due(851), vec!["cpu"]);
    assert_eq!(clock.wait(851), Some(149));
    assert_eq!(clock.due(2000), vec!["cpu", "disk"]);
    assert!(clock.due(2000).is_empty());
}

#[test]
fn grapheme_hit_testing_is_lazy_and_wraps_tabs() {
    use bd_ui::document::*;
    struct Million;
    impl Lines for Million {
        fn lines(&self) -> usize {
            1_000_000
        }
        fn line(&self, i: usize) -> Option<(usize, &str)> {
            assert!(i >= 999_990);
            Some((i * 20, "a猫\te\u{301}x"))
        }
    }
    let mut v = TextView::default();
    v.numbers = false;
    let mut c = Canvas::new(4, 3, Theme::Vesper);
    let area = c.area();
    v.reveal(area, &Million, 999_999, 8);
    v.paint(&mut c, area, &Million, Marks::default());
    let n = 999_999 * 20;
    assert_eq!(v.hit(Position::new(2, 1)), Some(n + 1));
    assert_eq!(v.hit(Position::new(3, 1)), Some(n + 4));
    assert_eq!(v.hit(Position::new(1, 2)), Some(n + 8));
}

#[test]
fn scheduler_composes_with_application_and_damage() {
    use bd_ui::application::*;
    struct Counter(usize);
    impl Application for Counter {
        type Message = usize;
        type Effect = ();
        fn design(&self) -> Design {
            Theme::Vesper.into()
        }
        fn update(&mut self, n: usize) -> (bool, Option<()>) {
            self.0 += n;
            (n > 0, None)
        }
        fn paint(&mut self, c: &mut Canvas) {
            c.label(c.area(), &self.0.to_string(), Role::Body)
        }
    }
    let mut s = Session::new(Counter(0), Surface::default());
    assert!(s.frame((20, 4)).unwrap().is_some());
    s.send(0);
    assert!(s.frame((20, 4)).unwrap().is_none());
    s.send(2);
    s.send(1);
    assert_eq!(s.frame((20, 4)).unwrap().unwrap().stats.encoded, 1);
    let mut surface = Surface::default();
    let initial = surface
        .draw((20, 4), Theme::Vesper.into(), |c| {
            c.label(c.area(), "top", Role::Body)
        })
        .unwrap()
        .rows
        .to_vec();
    let out = surface
        .repaint(2..3, |c| c.label(c.area(), "late", Role::Body))
        .unwrap();
    assert_eq!(out.rows[0], initial[0]);
    assert_eq!(out.stats.compared, 1);
    assert_eq!(out.stats.encoded, 1);
}

#[test]
fn peaks_gaps_column_geometry_and_disabled_commands() {
    use bd_ui::{chart::*, data::*, toolkit::*};
    let mut history = History::new(4);
    for value in [Some(2), Some(u64::MAX), Some(0), None, Some(1)] {
        history.push(value)
    }
    assert_eq!(history.envelope(2), vec![Some((0, u64::MAX)), None]);
    let mut c = Canvas::new(32, 8, Theme::Vesper);
    let mut g = Grid::<usize>::default();
    g.order(1, false);
    g.order(0, true);
    let mut visits = 0;
    g.paint(
        &mut c,
        Rect::new(1, 2, 28, 4),
        &[Column::text("Title", 0), Column::number("Size", 6)],
        1_000_000,
        |_, _| {
            visits += 1;
            ("hi".into(), Role::Body)
        },
    );
    assert_eq!(visits, 6);
    assert_eq!(g.headers()[1].1.right(), 29);
    let actions = [Command {
        action: 42,
        name: "No",
        shortcut: "x",
        enabled: false,
    }];
    assert!(Palette::new(&actions, "").unwrap().selected().is_none());
    assert!(Palette::new(&actions, "re:[").is_err());
}
#[test]
fn bubble_stops_at_modal() {
    let mut r = Router::default();
    let a = Rect::new(0, 0, 20, 2);
    let targets = [Target::new(1, a), Target::new(2, a).inside(1)];
    r.layout(targets);
    r.select(2);
    let mut visited = vec![];
    assert!(!r.dispatch(|n| {
        visited.push(n);
        false
    }));
    assert_eq!(visited, [2, 1]);
    r.open(targets);
    assert!(r.dispatch(|_| false));
}

#[test]
fn nested_panes_restore_ratios_and_use_local_drag_coordinates() {
    use bd_ui::panes::Panes::Leaf;
    let horizontal = Split {
        direction: Direction::Horizontal,
        minimum: 2,
        percent: 50,
    };
    let vertical = Split {
        direction: Direction::Vertical,
        ..horizontal
    };
    let mut tree = Leaf(1).split(4, horizontal, Leaf(2).split(5, vertical, Leaf(3)));
    let a = Rect::new(10, 10, 81, 31);
    let plan = tree.resolve(a, &[], None);
    assert_eq!(plan.panes[2].bounds, Rect::new(51, 26, 40, 15));
    assert!(tree.drag(5, &plan, Position::new(60, 16)));
    assert_eq!(tree.resolve(a, &[], Some(3)).panes[0].bounds, a);
    assert_eq!(tree.resolve(a, &[2], None).panes[1].bounds.height, 31);
    assert_eq!(tree.resolve(a, &[], None).panes[1].bounds.height, 6);
}

#[test]
fn bounded_log_and_virtual_diff_share_a_surface() {
    use bd_ui::views::*;
    let mut log = Log::new(4, 10);
    for s in ["a", "b", "c", "d"] {
        assert!(log.push(s, Role::Info))
    }
    log.scroll(-1, 2);
    log.push("e", Role::Info);
    assert!(!log.push("too much text", Role::Body));
    let mut c = Canvas::new(15, 4, Theme::Mono);
    log.paint(&mut c, Rect::new(0, 0, 15, 2));
    c.diff(
        Rect::new(0, 2, 15, 2),
        Viewport { offset: 999_998 },
        1_000_000,
        |i| match i {
            999_998 => Diff::Removed("old"),
            999_999 => Diff::Added("new"),
            _ => panic!("invisible row requested"),
        },
    );
    assert_eq!(c.finish().plain_rows(), ["b", "c", "- old", "+ new"]);
}

#[test]
fn late_results_and_ambiguous_chords_are_rejected() {
    let mut slot = bd_ui::application::Latest::default();
    let old = slot.begin();
    let new = slot.begin();
    assert!(old.cancelled());
    assert!(!slot.deliver(&old, "old"));
    assert!(slot.deliver(&new, "fresh"));
    assert!(!slot.deliver(&new, "duplicate"));
    assert_eq!(slot.take(), Some("fresh"));
    let mut keys = Chords::default();
    keys.bind(vec!['g', 'g'], 42).unwrap();
    assert!(keys.bind(vec!['g'], 1).is_err());
    assert_eq!(keys.press('g'), Stroke::Prefix);
    keys.cancel();
    assert_eq!(keys.press('g'), Stroke::Prefix);
    assert_eq!(keys.press('g'), Stroke::Command(&42));
}

#[test]
fn damage_matches_full_render_with_wide_text_and_resizing() {
    let mut s = Surface::default();
    for i in 0..48 {
        let (w, h) = if i % 9 < 4 { (80, 24) } else { (501, 140) };
        let theme = if i % 7 < 3 {
            Theme::Mono
        } else {
            Theme::Vesper
        };
        let draw = |c: &mut Canvas| {
            c.region(Rect::new(0, 1, w as u16, 2), |sub| {
                sub.label(
                    sub.area(),
                    if i % 2 == 0 { "猫👩‍💻" } else { "x" },
                    Role::Active,
                )
            });
            c.text(w - 2, h - 1, 2, "猫", Role::Caret);
        };
        let mut expected = Canvas::new(w, h, theme);
        assert_eq!(expected.size(), (w, h));
        draw(&mut expected);
        assert_eq!(
            s.draw((w, h), theme.into(), draw).unwrap().rows,
            expected.finish().styled_rows().unwrap()
        );
    }
}

#[test]
fn folded_rows_keep_source_positions_and_transparent_layers_clip_wide_text() {
    use bd_ui::document::{Folded, Lines};
    struct Source;
    impl Lines for Source {
        fn lines(&self) -> usize {
            100
        }
        fn line(&self, i: usize) -> Option<(usize, &str)> {
            Some((i * 2, "a"))
        }
    }
    let f = Folded::new(&Source, [1..5, 5..7, 15..31]).unwrap();
    assert_eq!(f.lines(), 78);
    assert_eq!(f.number(1), 8);
    assert_eq!(f.line(9), Some((62, "a")));
    assert!(Folded::new(&Source, [1..8, 7..9]).is_err());
    let mut base = Canvas::new(6, 1, Theme::Vesper);
    base.label(base.area(), "猫abcd", Role::Body);
    let mut top = Canvas::new(4, 1, Theme::Vesper);
    top.label(top.area(), "x 猫", Role::Active);
    base.overlay(Rect::new(1, 0, 3, 1), &top.finish());
    assert_eq!(base.finish().plain_rows(), [" xabcd"]);
}

#[test]
fn nested_retained_focus_and_damage() {
    use bd_ui::scene::*;
    let layer = |id, x, s: &str| {
        let mut c = Canvas::new(2, 1, Theme::Mono);
        c.text(0, 0, 2, s, Role::Active);
        Layer::new(id, c.finish(), Position::new(x, 0)).caret(Position::new(0, 0))
    };
    let mut scene = Scene::new(layer(0, 0, "猫")).unwrap();
    let mut surface = Surface::default();
    let mut paint = |scene: &Scene<i32>| {
        surface
            .draw((4, 1), Theme::Mono.into(), |c| scene.paint(c))
            .unwrap()
            .rows
            .to_vec()
    };
    let base = paint(&scene);
    scene.push(layer(1, 1, "e\u{301}")).unwrap();
    let dialog = paint(&scene);
    assert!(!dialog[0].contains("猫"));
    scene.push(layer(2, 0, "xx")).unwrap();
    assert_ne!(paint(&scene), dialog);
    assert_eq!(scene.pop(), Some(2));
    assert_eq!(*scene.active(), 1);
    assert_eq!(
        scene.cursor(Rect::new(0, 0, 4, 1)),
        Some(Position::new(1, 0))
    );
    assert_eq!(paint(&scene), dialog);
    assert_eq!(scene.pop(), Some(1));
    assert_eq!(paint(&scene), base);
    assert_eq!(scene.pop(), None);
    assert_eq!(
        surface
            .draw((4, 1), Theme::Mono.into(), |c| scene.paint(c))
            .unwrap()
            .stats
            .encoded,
        0
    );
}

#[test]
fn only_top_receives_input_and_latest_base_survives_resize() {
    use bd_ui::scene::*;
    let layer = |s: &str, x| {
        let mut c = Canvas::new(4, 1, Theme::Mono);
        c.text(0, 0, 4, s, Role::Active);
        Layer::new(String::new(), c.finish(), Position::new(x, 0))
    };
    let mut scene = Scene::new(layer("old", 0)).unwrap();
    let mut surface = Surface::default();
    for _ in 0..40 {
        let mut panel = layer(" 界", 1);
        panel.transparent = true;
        scene.push(panel).unwrap();
        assert!(scene.hit(Position::new(0, 0)).is_none());
        assert_eq!(scene.hit(Position::new(2, 0)), Some(Position::new(1, 0)));
        scene.active().push_str("paste");
        scene.replace(0, layer("news", 0)).unwrap();
        for width in [1, 3, 4] {
            let image = surface
                .draw((width, 1), Theme::Mono.into(), |c| scene.paint(c))
                .unwrap();
            assert_eq!(image.rows[0].contains('界'), width == 4);
        }
        assert_eq!(scene.pop().as_deref(), Some("paste"));
        assert!(scene.active().is_empty());
        let image = surface
            .draw((4, 1), Theme::Mono.into(), |c| scene.paint(c))
            .unwrap();
        assert!(image.rows[0].contains("news"));
    }
}

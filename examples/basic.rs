//! Minimal standalone use of bd-ui.
use bd_ui::{Item, List};

fn main() {
    let mut choices = List::new(
        "Views",
        vec![
            Item::new("Processes", "", "Inspect memory", 1),
            Item::new("Packages", "", "Inspect versions", 2),
        ],
    );
    choices.type_text("pkg");
    assert_eq!(choices.selected(), Some(&2));
}

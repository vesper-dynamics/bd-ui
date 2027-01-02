//! Minimal standalone use of bd-ui.
use bd_ui::{List, ListItem};

fn main() {
    let mut choices = List::new(
        "Views",
        vec![
            ListItem::new("Processes", "", "Inspect memory", 1),
            ListItem::new("Packages", "", "Inspect versions", 2),
        ],
    );
    choices.insert("pkg");
    assert_eq!(choices.selected(), Some(&2));
}

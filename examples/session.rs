//! Coalesce two updates into one frame. The app uses no OS or runtime facilities.
use bd_ui::{
    application::{Application, Session},
    prelude::*,
};

struct Meter(u64);
impl Application for Meter {
    type Message = u64;
    type Effect = ();
    fn design(&self) -> Design {
        Theme::Vesper.into()
    }
    fn update(&mut self, next: u64) -> (bool, Option<()>) {
        let changed = self.0 != next;
        self.0 = next;
        (changed, None)
    }
    fn paint(&mut self, c: &mut Canvas) {
        let body = c.frame(c.area(), Frame::new("Capacity"));
        c.gauge(body, &[(self.0, Role::Series2)], 100);
    }
}
fn main() -> Result<(), &'static str> {
    let mut session = Session::new(Meter(0), Surface::default());
    session.send(25);
    session.send(60);
    let first = session.frame((32, 3))?.ok_or("missing initial image")?;
    assert_eq!(first.stats.encoded, 3);
    assert!(session.frame((32, 3))?.is_none());
    session.send(75);
    let update = session.frame((32, 3))?.ok_or("missing update")?;
    assert_eq!(update.stats.encoded, 1);
    println!("{} row changed", update.stats.encoded);
    Ok(())
}

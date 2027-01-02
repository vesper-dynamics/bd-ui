//! Draw a changing value and encode only the affected rows. No terminal needed.
use bd_ui::{prelude::*, surface::SurfaceError};

fn main() -> Result<(), SurfaceError> {
    let mut surface = Surface::default();
    let mut draw = |value| {
        let frame = surface.draw((32, 3), Theme::Vesper.into(), |c| {
            let body = c.frame(c.area(), Frame::new("Capacity"));
            c.gauge(body, &[(value, Role::Series2)], 100);
        })?;
        Ok::<_, SurfaceError>(frame.stats.encoded)
    };
    assert_eq!(draw(60)?, 3);
    assert_eq!(draw(60)?, 0);
    let changed = draw(75)?;
    assert_eq!(changed, 1);
    println!("{changed} row changed");
    Ok(())
}

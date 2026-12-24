//! Render one standalone bordered region into memory.
use bd_ui::{Canvas, Design, Frame, Role};

fn main() -> Result<(), std::fmt::Error> {
    let mut c = Canvas::styled(48, 8, Design::paper());
    let body = c.frame(c.area(), Frame::new("Throughput"));
    c.sparkline(
        body,
        &[1, 2, 4, 8, 14, 13, 10, 9, 6, 5, 7, 5, 6],
        Role::Series1,
    );
    let output = c.finish().styled_rows()?;
    assert_eq!(output.len(), 8);
    Ok(())
}

//! Cell canvases, finished panels, incremental surfaces and modal scenes.
//!
//! Everything here draws into memory. `bd-terminal` presents the rows.
//! [`snapshot`] and `raster` keep their module names because their functions need the context.

mod canvas;
pub(crate) mod encode;
pub(crate) mod panel;
#[cfg(feature = "raster")]
pub mod raster;
mod scene;
pub mod snapshot;
mod surface;

pub use canvas::Canvas;
pub use panel::Panel;
pub use scene::{Layer, Scene, SceneError};
pub use surface::{MAX_SURFACE_CELLS, Surface, SurfaceError, SurfaceOutput, SurfaceStats};

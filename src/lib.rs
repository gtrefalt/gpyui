mod bridge;
mod commands;
mod diff;
mod direction;
mod grid_layout;
mod images;
mod kit;
mod protocol;
mod theme;
mod view;
mod windows;

use pyo3::prelude::*;

#[pymodule]
fn _core(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<bridge::Bridge>()?;
    module.add(
        "GPUI_KIT_REVISION",
        "24bbe05a8345e463355792e6d070f2269aec2e7a",
    )?;
    module.add("GPUI_VERSION", "0.3.16")?;
    Ok(())
}

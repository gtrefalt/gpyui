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
        "9c586e3a6ee147841a75aed97a33dcc8f47a870f",
    )?;
    module.add("GPUI_VERSION", "0.3.0")?;
    Ok(())
}

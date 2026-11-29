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
        "e97fe438129c5e4ccab504f2e6fafd9a4e396bba",
    )?;
    module.add("GPUI_VERSION", "0.3.14")?;
    Ok(())
}

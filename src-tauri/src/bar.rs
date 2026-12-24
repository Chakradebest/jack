//! The bar opens just above the taskbar, on the right, near Jack's icon by the clock.
//! When Jack is idle it isn't there at all.

use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize};

/// Shows the bar at this size. If the person moved it, it grows from where it is.
pub fn open(app: &AppHandle, width: f64, height: f64) -> tauri::Result<()> {
    let Some(bar) = app.get_webview_window("bar") else {
        return Ok(());
    };
    let Some(screen) = bar.primary_monitor()? else {
        return Ok(());
    };
    let scale = screen.scale_factor();
    let new = PhysicalSize::new((width * scale) as i32, (height * scale) as i32);
    let (right, bottom) = if bar.is_visible()? {
        let (at, old) = (bar.inner_position()?, bar.inner_size()?);
        (at.x + old.width as i32, at.y + old.height as i32)
    } else {
        let (area, gap) = (screen.work_area(), (12.0 * scale) as i32);
        (
            area.position.x + area.size.width as i32 - gap,
            area.position.y + area.size.height as i32 - gap,
        )
    };
    bar.set_size(new)?;
    // Windows adds an invisible edge on both sides, which mustn't count.
    let edge = (bar.outer_size()?.width as i32 - bar.inner_size()?.width as i32) / 2;
    bar.set_position(PhysicalPosition::new(
        right - new.width - edge,
        bottom - new.height,
    ))?;
    bar.show()
}

pub fn close(app: &AppHandle) -> tauri::Result<()> {
    app.get_webview_window("bar")
        .map_or(Ok(()), |bar| bar.hide())
}

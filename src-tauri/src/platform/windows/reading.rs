//! What Windows can say about a window: its controls, and the text in its picture.

use uiautomation::types::{Handle, TreeScope, UIProperty};
use uiautomation::UIAutomation;
use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::DataWriter;

use crate::grounding::is_address_bar;
use crate::grounding::{Candidate, Rect};
use crate::screen::Shot;

/// Asks Windows for the window's controls, including any menu it has open.
/// Many creative apps report few or none; that is normal.
pub fn controls(window: isize) -> Vec<Candidate> {
    super::windows_of_app(window)
        .into_iter()
        .flat_map(|w| controls_in(w).unwrap_or_default())
        .collect()
}

fn controls_in(window: isize) -> uiautomation::Result<Vec<Candidate>> {
    use uiautomation::controls::ControlType as T;
    let ui = UIAutomation::new()?;
    let ask = ui.create_cache_request()?;
    for property in [
        UIProperty::Name,
        UIProperty::BoundingRectangle,
        UIProperty::ControlType,
    ] {
        ask.add_property(property)?;
    }
    let frame = super::frame_of(window);
    let root = ui.element_from_handle(Handle::from(window))?;
    let all =
        root.find_all_build_cache(TreeScope::Subtree, &ui.get_control_view_condition()?, &ask)?;
    Ok(all
        .iter()
        .filter_map(|e| {
            let kind = match e.get_cached_control_type().ok()? {
                T::Button | T::SplitButton => "button",
                T::CheckBox => "checkbox",
                T::ComboBox => "dropdown",
                T::Edit => "text box",
                T::Hyperlink => "link",
                T::ListItem | T::DataItem | T::TreeItem => "item",
                T::MenuItem => "menu item",
                T::RadioButton => "option",
                T::Slider | T::Spinner => "slider",
                T::TabItem => "tab",
                _ => return None,
            };
            let name = e.get_cached_name().ok()?.trim().to_string();
            // The window's own buttons are never the answer, and "Close" is a dangerous one.
            const WINDOW_BUTTONS: [&str; 5] =
                ["System", "Minimize", "Maximize", "Restore", "Close"];
            let r = e.get_cached_bounding_rectangle().ok()?;
            let rect = Rect {
                x: r.get_left(),
                y: r.get_top(),
                w: r.get_width(),
                h: r.get_height(),
            }
            .clipped(frame);
            (!name.is_empty()
                && rect.w > 3
                && rect.h > 3
                && !(rect.y < frame.y + 60 && WINDOW_BUTTONS.contains(&name.as_str())))
            .then_some(Candidate {
                name,
                kind,
                rect,
                reported: true,
            })
        })
        .collect())
}

/// Reads text in a picture with Windows' own offline reader.
/// Positions are inside the picture.
pub fn read_text(shot: &Shot) -> Result<Vec<(String, Rect)>, String> {
    read(shot).map_err(|e| e.to_string())
}

fn read(shot: &Shot) -> windows::core::Result<Vec<(String, Rect)>> {
    let writer = DataWriter::new()?;
    writer.WriteBytes(&shot.pixels)?;
    let bitmap = SoftwareBitmap::CreateCopyFromBuffer(
        &writer.DetachBuffer()?,
        BitmapPixelFormat::Bgra8,
        shot.w as i32,
        shot.h as i32,
    )?;
    let result = OcrEngine::TryCreateFromUserProfileLanguages()?
        .RecognizeAsync(&bitmap)?
        .join()?;
    let mut found = Vec::new();
    for line in result.Lines()? {
        for word in line.Words()? {
            let r = word.BoundingRect()?;
            let rect = Rect {
                x: r.X as i32,
                y: r.Y as i32,
                w: r.Width as i32,
                h: r.Height as i32,
            };
            found.push((word.Text()?.to_string_lossy(), rect));
        }
    }
    Ok(found)
}

/// The site that is open in a browser, such as "cad.onshape.com". Only its name, never the page.
pub fn website(window: isize) -> Option<String> {
    use uiautomation::controls::ControlType as T;
    let ui = UIAutomation::new().ok()?;
    let ask = ui.create_cache_request().ok()?;
    for property in [
        UIProperty::Name,
        UIProperty::ControlType,
        UIProperty::ValueValue,
    ] {
        ask.add_property(property).ok()?;
    }
    let root = ui.element_from_handle(Handle::from(window)).ok()?;
    let all = root
        .find_all_build_cache(
            TreeScope::Subtree,
            &ui.get_control_view_condition().ok()?,
            &ask,
        )
        .ok()?;
    all.iter()
        .filter(|e| {
            let kind = e.get_cached_control_type();
            let name = e.get_cached_name().unwrap_or_default();
            kind.is_ok_and(|k| matches!(k, T::Edit | T::ComboBox)) && is_address_bar(&name)
        })
        .find_map(|e| {
            let address = e.get_cached_property_value(UIProperty::ValueValue).ok()?;
            crate::grounding::site_in(&address.get_string().ok()?)
        })
}

//! The parts of looking native that iced does not reach: the window's own
//! chrome, the material behind its content and the Dock icon. Behind the
//! `native` feature. macOS only; everywhere else these do nothing and the
//! window is an ordinary opaque one.
//!
//! On macOS, [`window_settings`] makes the window transparent with a
//! full-size content view and an invisible title bar, so the app draws right
//! up to the top edge with the traffic lights floating over it, as SwiftUI
//! windows do. The host's header then leaves [`TRAFFIC_LIGHTS`] clear at its
//! left and acts as the drag area. [`apply_material`] puts the system's
//! window-background material behind the content once the window exists;
//! while it is in place the host paints no window background of its own.
//!
//! None of this shows in a headless render or a golden image: the material
//! and the title bar are composited by the OS, outside anything the app can
//! capture. After changing how a host uses this module, run the app and look
//! at the real window (`screencapture -x` sees it).
//!
//! A host that draws its own title bar ([`title_bar`](crate::widgets::title_bar))
//! keeps the system's buttons with `.system_buttons(true)`, or hides them with
//! [`hide_window_buttons`] and lets the bar draw its own. Over the material
//! it paints [`Palette::window_tint`](crate::theme::Palette::window_tint),
//! not nothing, so the window keeps the palette's tone, as see-through as
//! the user chose ([`Palette::translucency`](crate::theme::Palette::translucency)).
//!
//! The module holds rime's only `unsafe` code, five blocks, each with its
//! reason.

use iced::window;

/// Whether this platform gets the unified title bar, which makes the
/// header responsible for leaving room for the traffic lights and for
/// dragging the window.
pub const UNIFIED_TITLE_BAR: bool = cfg!(target_os = "macos");

/// Width to keep clear at the header's left for the traffic lights.
pub const TRAFFIC_LIGHTS: f32 = 70.0;

/// The window settings: `size` and `icon` everywhere, plus the transparent,
/// full-size content window on macOS. `plain` asks for an ordinary opaque
/// window even there (a capture of the framebuffer sees a transparent
/// background as missing pixels).
pub fn window_settings(
    size: iced::Size,
    icon: Option<window::Icon>,
    plain: bool,
) -> window::Settings {
    #[allow(unused_mut)]
    let mut settings = window::Settings {
        size,
        icon,
        ..window::Settings::default()
    };
    #[cfg(target_os = "macos")]
    {
        settings.transparent = !plain;
        settings.platform_specific = window::settings::PlatformSpecific {
            title_hidden: true,
            titlebar_transparent: true,
            fullsize_content_view: true,
        };
    }
    let _ = plain;
    settings
}

/// Put the system's window-background material behind the window's content.
/// `Ok` means it is in place; an error says why not, and means "paint an
/// opaque background". Call it from `iced::window::run` once the window
/// exists.
#[cfg(target_os = "macos")]
pub fn apply_material(window: &dyn window::Window) -> Result<(), String> {
    use window_vibrancy::{apply_vibrancy, NSVisualEffectMaterial, NSVisualEffectState};
    apply_vibrancy(
        window,
        // The material AppKit itself uses for a window's background: it takes
        // the light or dark appearance and a tint of what lies behind.
        NSVisualEffectMaterial::UnderWindowBackground,
        Some(NSVisualEffectState::FollowsWindowActiveState),
        None,
    )
    .map_err(|e| e.to_string())?;
    // The material view is added as a subview, which AppKit draws over its
    // parent's own layers, and the app's content is one of those layers. So
    // as it comes, the material covers the whole window.
    send_material_behind(window);
    Ok(())
}

/// No material off macOS.
#[cfg(not(target_os = "macos"))]
pub fn apply_material(_window: &dyn window::Window) -> Result<(), String> {
    Err("the window material is macOS only".to_string())
}

/// Make the window's material light (`Some(false)`), dark (`Some(true)`),
/// or as the system is (`None`), so it matches an app whose appearance is
/// chosen rather than followed. Only the material is told: the window
/// itself keeps the system's appearance, so what the system says it is
/// (`iced::system::theme`) stays true. Call it from `iced::window::run`
/// after [`apply_material`], and again whenever the appearance changes.
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
pub fn set_material_appearance(window: &dyn window::Window, dark: Option<bool>) {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    use objc2_app_kit::{NSAppearance, NSAppearanceNameAqua, NSAppearanceNameDarkAqua};
    use raw_window_handle::RawWindowHandle;

    let Ok(handle) = window.window_handle() else {
        return;
    };
    let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
        return;
    };
    let view: *mut AnyObject = handle.ns_view.as_ptr().cast();
    // SAFETY: the appearance names are AppKit's own constants, read on the
    // main thread where AppKit runs.
    let appearance = dark.and_then(|dark| unsafe {
        NSAppearance::appearanceNamed(if dark {
            NSAppearanceNameDarkAqua
        } else {
            NSAppearanceNameAqua
        })
    });
    let appearance: *const NSAppearance = appearance
        .as_ref()
        .map_or(std::ptr::null(), objc2::rc::Retained::as_ptr);
    // SAFETY: `ns_view` is the live NSView of a window borrowed for this
    // call, on the main thread (iced runs window callbacks there). The
    // messages are NSView's `subviews`, NSArray's `count` and
    // `objectAtIndex:`, NSObject's `isKindOfClass:` and NSView's
    // `setAppearance:` (which takes nil, meaning "as the window is"), each
    // with the types AppKit declares. `appearance` lives until the end of
    // this function, past the last message that uses it.
    unsafe {
        let subviews: *mut AnyObject = msg_send![view, subviews];
        let count: usize = msg_send![subviews, count];
        for index in 0..count {
            let subview: *mut AnyObject = msg_send![subviews, objectAtIndex: index];
            let is_material: bool = msg_send![subview, isKindOfClass: class!(NSVisualEffectView)];
            if is_material {
                let _: () = msg_send![subview, setAppearance: appearance];
            }
        }
    }
}

/// No material off macOS, so nothing to tell.
#[cfg(not(target_os = "macos"))]
pub fn set_material_appearance(_window: &dyn window::Window, _dark: Option<bool>) {}

/// Hide the window's own close, minimize and zoom buttons (the traffic
/// lights), for a host that draws its own in
/// [`title_bar`](crate::widgets::title_bar). Only the buttons go: the
/// window keeps its frame, so its rounded corners, shadow, edge resizing,
/// full screen and tiling are still the system's. Call it from
/// `iced::window::run` once the window exists, with [`window_settings`]'
/// hidden title bar.
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
pub fn hide_window_buttons(window: &dyn window::Window) {
    use objc2::msg_send;
    use objc2::runtime::AnyObject;
    use raw_window_handle::RawWindowHandle;

    let Ok(handle) = window.window_handle() else {
        return;
    };
    let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
        return;
    };
    let view: *mut AnyObject = handle.ns_view.as_ptr().cast();
    // SAFETY: `ns_view` is the live NSView of a window borrowed for this
    // call, on the main thread (iced runs window callbacks there). The
    // messages are NSView's `window` and NSWindow's
    // `standardWindowButton:` (NSWindowButton is an NSUInteger: 0 close,
    // 1 miniaturize, 2 zoom) and NSView's `setHidden:`, each with the
    // types AppKit declares; every returned object is checked for null
    // before it is sent anything.
    unsafe {
        let ns_window: *mut AnyObject = msg_send![view, window];
        if ns_window.is_null() {
            return;
        }
        for kind in [0usize, 1, 2] {
            let button: *mut AnyObject = msg_send![ns_window, standardWindowButton: kind];
            if !button.is_null() {
                let _: () = msg_send![button, setHidden: true];
            }
        }
    }
}

/// No traffic lights off macOS: the system's decorations stay.
#[cfg(not(target_os = "macos"))]
pub fn hide_window_buttons(_window: &dyn window::Window) {}

/// Order the material view's layer beneath the layer the app draws into.
///
/// The window's view holds two things side by side: the Metal layer wgpu
/// renders the interface into, and the layer of the visual-effect view just
/// added. Sibling layers are drawn in order of their `zPosition`, so giving
/// the material a negative one puts it behind the interface, where a
/// background belongs.
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
fn send_material_behind(window: &dyn window::Window) {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    use raw_window_handle::RawWindowHandle;

    let Ok(handle) = window.window_handle() else {
        return;
    };
    let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
        return;
    };
    let view: *mut AnyObject = handle.ns_view.as_ptr().cast();
    // SAFETY: `ns_view` is the live NSView of a window that is borrowed for
    // this call, and this runs on the main thread (iced runs window
    // callbacks there, and `apply_vibrancy` has just checked it). Every
    // message is a standard AppKit or Core Animation one sent to the class
    // that defines it, with the argument and return types it declares; null
    // is checked before a layer is used.
    unsafe {
        let subviews: *mut AnyObject = msg_send![view, subviews];
        let count: usize = msg_send![subviews, count];
        for index in 0..count {
            let subview: *mut AnyObject = msg_send![subviews, objectAtIndex: index];
            let is_material: bool = msg_send![subview, isKindOfClass: class!(NSVisualEffectView)];
            if !is_material {
                continue;
            }
            let _: () = msg_send![subview, setWantsLayer: true];
            let layer: *mut AnyObject = msg_send![subview, layer];
            if !layer.is_null() {
                let _: () = msg_send![layer, setZPosition: -1.0f64];
            }
        }
    }
}

/// Show `png` (a PNG file's bytes) as the app's Dock icon. A bare executable
/// has no bundle for the Dock to take an icon from, so it shows a generic
/// one until told otherwise. Call it on the main thread once the app is
/// running (from `iced::window::run`, say); anywhere else, or with bytes
/// AppKit cannot read, it does nothing. [`app_icon::png`] makes the bytes
/// from an SVG.
///
/// [`app_icon::png`]: crate::app_icon::png
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
pub fn set_dock_icon(png: &[u8]) {
    use objc2::{AnyThread, MainThreadMarker};
    use objc2_app_kit::{NSApplication, NSImage};
    use objc2_foundation::NSData;

    let Some(main_thread) = MainThreadMarker::new() else {
        return;
    };
    let Some(image) = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(png)) else {
        return;
    };
    let app = NSApplication::sharedApplication(main_thread);
    // SAFETY: the binding is unsafe only because AppKit may not accept nil
    // for the icon, and this passes an image that was just created.
    unsafe { app.setApplicationIconImage(Some(&image)) };
}

/// No Dock off macOS.
#[cfg(not(target_os = "macos"))]
pub fn set_dock_icon(_png: &[u8]) {}

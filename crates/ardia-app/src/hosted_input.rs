use std::ffi::c_void;
use std::ptr::NonNull;

use ardia_engine::macos::{HostedWindowRoutes, SuperCall};
use gpui_platform::macos_hosted_window;

const WINDOW_CYCLE_KEY_CODE: u16 = 50;
const SHIFT_MODIFIER: u64 = 1 << 17;
const COMMAND_MODIFIER: u64 = 1 << 20;
const CONTROL_MODIFIER: u64 = 1 << 18;
const OPTION_MODIFIER: u64 = 1 << 19;
const FUNCTION_MODIFIER: u64 = 1 << 23;

fn is_window_cycle_shortcut(key_code: u16, modifiers: u64) -> bool {
    let disallowed = CONTROL_MODIFIER | OPTION_MODIFIER | FUNCTION_MODIFIER;
    key_code == WINDOW_CYCLE_KEY_CODE
        && modifiers & COMMAND_MODIFIER != 0
        && modifiers & disallowed == 0
}

#[derive(Clone, Copy, Debug, Default)]
pub struct GpuiInputRoutes;

impl HostedWindowRoutes for GpuiInputRoutes {
    fn send_event(
        &self,
        window: NonNull<c_void>,
        event: NonNull<c_void>,
        call_super: SuperCall<'_, ()>,
    ) {
        unsafe { macos_hosted_window::send_event(window, event, || call_super.call()) }
    }

    fn key_down(
        &self,
        window: NonNull<c_void>,
        event: NonNull<c_void>,
        call_super: SuperCall<'_, ()>,
    ) {
        unsafe { macos_hosted_window::key_down(window, event, || call_super.call()) }
    }

    fn make_first_responder(
        &self,
        window: NonNull<c_void>,
        responder: Option<NonNull<c_void>>,
        call_super: SuperCall<'_, bool>,
    ) -> bool {
        unsafe {
            macos_hosted_window::make_first_responder(window, responder, || call_super.call())
        }
    }

    fn perform_key_equivalent(
        &self,
        window: NonNull<c_void>,
        event: NonNull<c_void>,
        call_super: SuperCall<'_, bool>,
    ) -> bool {
        let native_event = event.cast::<objc2::runtime::AnyObject>();
        let key_code: u16 = unsafe { objc2::msg_send![native_event.as_ptr(), keyCode] };
        let modifiers: u64 = unsafe { objc2::msg_send![native_event.as_ptr(), modifierFlags] };
        if is_window_cycle_shortcut(key_code, modifiers) {
            if call_super.call() {
                return true;
            }
            return unsafe { macos_hosted_window::perform_key_equivalent(window, event, || false) };
        }
        unsafe { macos_hosted_window::perform_key_equivalent(window, event, || call_super.call()) }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        COMMAND_MODIFIER, CONTROL_MODIFIER, FUNCTION_MODIFIER, OPTION_MODIFIER, SHIFT_MODIFIER,
        is_window_cycle_shortcut,
    };

    #[test]
    fn window_cycle_uses_the_physical_key_across_keyboard_layouts() {
        assert!(is_window_cycle_shortcut(50, COMMAND_MODIFIER));
        assert!(is_window_cycle_shortcut(
            50,
            COMMAND_MODIFIER | SHIFT_MODIFIER
        ));
        assert!(!is_window_cycle_shortcut(50, 0));
        assert!(!is_window_cycle_shortcut(
            50,
            COMMAND_MODIFIER | OPTION_MODIFIER
        ));
        assert!(!is_window_cycle_shortcut(
            50,
            COMMAND_MODIFIER | CONTROL_MODIFIER
        ));
        assert!(!is_window_cycle_shortcut(
            50,
            COMMAND_MODIFIER | FUNCTION_MODIFIER
        ));
        assert!(!is_window_cycle_shortcut(49, COMMAND_MODIFIER));
    }
}

pub fn main_window() -> Option<usize> {
    use objc2::runtime::AnyObject;

    #[link(name = "AppKit", kind = "framework")]
    unsafe extern "C" {
        static NSApp: *mut AnyObject;
    }

    if unsafe { libc::pthread_main_np() } == 0 {
        return None;
    }
    let app = unsafe { NSApp };
    if app.is_null() {
        return None;
    }
    let window: *mut AnyObject = unsafe { objc2::msg_send![app, mainWindow] };
    (!window.is_null()).then_some(window as usize)
}

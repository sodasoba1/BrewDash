//! Reads SDL events through the raw API so webOS extension keys survive. rust-sdl2's closed
//! Scancode enum can abort on TV-only scancodes, so those are rewritten first.
//! Approach adapted from Luma (https://github.com/ecklf/lg-luma, MIT).
use sdl2::{event::Event, keyboard::Keycode, sys};
use std::mem::MaybeUninit;

/// The colour keys (red, green, yellow, blue) on LG remotes.
pub const WEBOS_COLOR_KEYCODE: i32 = (1 << 30) | 403;

fn decode(mut raw: sys::SDL_Event, webos: bool) -> Event {
    // SAFETY: SDL always initialises the type tag; only keyboard variants have a keysym. The
    // scancode is read as its ABI integer because webOS values are not valid discriminants of
    // the host-generated enum.
    unsafe {
        if raw.type_ == sys::SDL_EventType::SDL_KEYDOWN as u32
            || raw.type_ == sys::SDL_EventType::SDL_KEYUP as u32
        {
            let scancode = std::ptr::addr_of!(raw.key.keysym.scancode)
                .cast::<u32>()
                .read();
            if webos && scancode == 482 {
                raw.key.keysym.scancode = sys::SDL_Scancode::SDL_SCANCODE_AC_BACK;
                raw.key.keysym.sym = i32::from(Keycode::AcBack);
            } else if webos && (403..=406).contains(&scancode) {
                raw.key.keysym.scancode = sys::SDL_Scancode::SDL_SCANCODE_UNKNOWN;
                raw.key.keysym.sym = WEBOS_COLOR_KEYCODE;
            } else if !matches!(scancode, 0 | 4..=129 | 133..=164 | 176..=221 | 224..=231 | 257..=290 | 512)
            {
                raw.key.keysym.scancode = sys::SDL_Scancode::SDL_SCANCODE_UNKNOWN;
            }
        }
    }
    Event::from_ll(raw)
}

pub fn poll(webos: bool) -> Option<Event> {
    let mut raw = MaybeUninit::uninit();
    // SAFETY: called on the SDL thread after init; SDL writes a full event on success.
    unsafe { (sys::SDL_PollEvent(raw.as_mut_ptr()) == 1).then(|| decode(raw.assume_init(), webos)) }
}

pub fn wait(timeout_ms: i32, webos: bool) -> Option<Event> {
    let mut raw = MaybeUninit::uninit();
    // SAFETY: as in `poll`.
    unsafe {
        (sys::SDL_WaitEventTimeout(raw.as_mut_ptr(), timeout_ms) == 1)
            .then(|| decode(raw.assume_init(), webos))
    }
}

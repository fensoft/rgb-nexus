use super::{display_id, Capture, Update, DENIED, FAILED, HEIGHT, MISSING, WIDTH};
use std::{
    ffi::c_void,
    ptr,
    time::{Duration, Instant},
};

extern "C" {
    fn studio_screen_cancelled() -> bool;
    fn studio_screen_permission(allowed: bool);
    fn CGPreflightScreenCaptureAccess() -> bool;
    fn CGRequestScreenCaptureAccess() -> bool;
    fn CGMainDisplayID() -> u32;
    fn CGGetActiveDisplayList(max: u32, ids: *mut u32, count: *mut u32) -> i32;
    fn CGDisplayPixelsWide(id: u32) -> usize;
    fn CGDisplayPixelsHigh(id: u32) -> usize;
    fn studio_screen_uuid(id: u32, uuid: *mut u8) -> bool;
    fn studio_screen_next(
        state: *mut *mut c_void,
        id: u32,
        fps: u8,
        width: usize,
        height: usize,
        pixels: *mut u8,
    ) -> i32;
    fn studio_screen_stop(state: *mut c_void);
}

pub fn request_access() -> bool {
    unsafe {
        let granted = CGPreflightScreenCaptureAccess() || CGRequestScreenCaptureAccess();
        studio_screen_permission(granted);
        granted
    }
}
pub fn cancelled() -> bool {
    unsafe { studio_screen_cancelled() }
}

fn monitors() -> impl Iterator<Item = (u32, String)> {
    let mut ids = [0; 32];
    let mut count = 0;
    if unsafe { CGGetActiveDisplayList(ids.len() as u32, ids.as_mut_ptr(), &mut count) } != 0 {
        count = 0;
    }
    ids.into_iter().take(count as usize).filter_map(|id| {
        let mut uuid = [0; 16];
        unsafe { studio_screen_uuid(id, uuid.as_mut_ptr()) }.then(|| (id, display_id(&uuid)))
    })
}

pub fn displays() -> Vec<(String, String)> {
    monitors()
        .enumerate()
        .map(|(i, (id, key))| unsafe {
            (
                key,
                format!(
                    "{} · {}×{}",
                    i + 1,
                    CGDisplayPixelsWide(id),
                    CGDisplayPixelsHigh(id)
                ),
            )
        })
        .collect()
}

#[derive(Default)]
pub(super) struct Stream(Option<Handle>);

struct Handle {
    display: u32,
    state: *mut c_void,
    waiting: Option<Instant>,
}

impl Drop for Handle {
    fn drop(&mut self) {
        if !self.state.is_null() {
            unsafe { studio_screen_stop(self.state) };
        }
    }
}

impl Stream {
    pub fn read(&mut self, display: &str, fps: u8) -> Capture {
        if cancelled() || !unsafe { CGPreflightScreenCaptureAccess() } {
            unsafe { studio_screen_permission(false) };
            self.0 = None;
            return Err(DENIED);
        }
        let main = unsafe { CGMainDisplayID() };
        let Some((id, _)) = monitors().find(|(id, key)| {
            if display.is_empty() {
                *id == main
            } else {
                key == display
            }
        }) else {
            self.0 = None;
            return Err(MISSING);
        };
        if self.0.as_ref().map(|h| h.display) != Some(id) {
            let switching = self.0.is_some();
            self.0 = Some(Handle {
                display: id,
                state: ptr::null_mut(),
                waiting: Some(Instant::now()),
            });
            if switching {
                return Ok(Update::Waiting);
            }
        }
        let handle = self.0.as_mut().unwrap();
        let mut pixels = vec![[0u8; 4]; WIDTH * HEIGHT];
        // The native side never retains the output buffer. Only the opaque
        // state survives until Drop, including while SCStream starts.
        match unsafe {
            studio_screen_next(
                &mut handle.state,
                id,
                fps,
                WIDTH,
                HEIGHT,
                pixels.as_mut_ptr().cast(),
            )
        } {
            1 => {
                handle.waiting = None;
                Ok(Update::Pixels(pixels))
            }
            0 if handle.waiting.is_none() => Ok(Update::Idle),
            0 if handle
                .waiting
                .is_some_and(|t| t.elapsed() < Duration::from_secs(5)) =>
            {
                Ok(Update::Waiting)
            }
            _ => {
                self.0 = None;
                Err(FAILED)
            }
        }
    }
}

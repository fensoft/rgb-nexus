use super::{display_id, Capture, Update, FAILED, HEIGHT, MISSING, WIDTH};
use std::{mem, ptr};
use windows_sys::Win32::{
    Graphics::Gdi::*, UI::WindowsAndMessaging::EDD_GET_DEVICE_INTERFACE_NAME,
};

pub fn request_access() -> bool {
    true
}

fn text(wide: &[u16]) -> String {
    let end = wide.iter().position(|&c| c == 0).unwrap_or(wide.len());
    String::from_utf16_lossy(&wide[..end])
}

fn devices(adapter: Option<&[u16; 32]>) -> impl Iterator<Item = DISPLAY_DEVICEW> + '_ {
    (0..).map_while(move |index| unsafe {
        let mut device: DISPLAY_DEVICEW = mem::zeroed();
        device.cb = mem::size_of::<DISPLAY_DEVICEW>() as u32;
        let name = adapter.map_or(ptr::null(), |name| name.as_ptr());
        let flags = if adapter.is_some() {
            EDD_GET_DEVICE_INTERFACE_NAME
        } else {
            0
        };
        (EnumDisplayDevicesW(name, index, &mut device, flags) != 0).then_some(device)
    })
}

fn adapters() -> impl Iterator<Item = DISPLAY_DEVICEW> {
    devices(None).filter(|a| a.StateFlags & DISPLAY_DEVICE_ATTACHED_TO_DESKTOP != 0)
}

// DISPLAYn is a routing name, not a physical identity. A pinned monitor
// must not silently follow a different panel assigned the same number.
fn monitors(adapter: &[u16; 32]) -> impl Iterator<Item = String> + '_ {
    devices(Some(adapter))
        .filter(|m| m.StateFlags & DISPLAY_DEVICE_ACTIVE != 0 && m.DeviceID[0] != 0)
        .map(|m| display_id(text(&m.DeviceID).to_ascii_lowercase().as_bytes()))
}

pub fn displays() -> Vec<(String, String)> {
    let mut list = Vec::new();
    for adapter in adapters() {
        let name = adapter.DeviceName;
        let mut label = text(&name).trim_start_matches(r"\\.\").to_string();
        unsafe {
            let mut mode: DEVMODEW = mem::zeroed();
            mode.dmSize = mem::size_of::<DEVMODEW>() as u16;
            if EnumDisplaySettingsW(name.as_ptr(), ENUM_CURRENT_SETTINGS, &mut mode) != 0 {
                label.push_str(&format!(" · {}×{}", mode.dmPelsWidth, mode.dmPelsHeight));
            }
        }
        list.extend(monitors(&name).map(|id| (id, label.clone())));
    }
    list
}

#[derive(Default)]
pub(super) struct Stream(Option<Surface>);

impl Stream {
    pub fn read(&mut self, display: &str, _: u8) -> Capture {
        let adapter = adapters().find(|a| {
            if display.is_empty() {
                a.StateFlags & DISPLAY_DEVICE_PRIMARY_DEVICE != 0
            } else {
                monitors(&a.DeviceName).any(|id| id == display)
            }
        });
        let Some(adapter) = adapter else {
            self.0 = None;
            return Err(MISSING);
        };
        if self.0.as_ref().map(|s| s.name) != Some(adapter.DeviceName) {
            let switching = self.0.is_some();
            self.0 = Surface::open(adapter.DeviceName);
            if switching {
                return Ok(Update::Waiting);
            }
        }
        let image = self.0.as_ref().ok_or(FAILED)?.read();
        if image.is_err() {
            self.0 = None;
        }
        image
    }
}

// All GDI resources are owned, used and destroyed on the capture thread.
struct Surface {
    name: [u16; 32],
    display: HDC,
    buffer: HDC,
    bitmap: HBITMAP,
    bits: *mut std::ffi::c_void,
}

impl Surface {
    fn open(name: [u16; 32]) -> Option<Self> {
        unsafe {
            let mut s = Self {
                name,
                display: CreateDCW(name.as_ptr(), name.as_ptr(), ptr::null(), ptr::null()),
                buffer: ptr::null_mut(),
                bitmap: ptr::null_mut(),
                bits: ptr::null_mut(),
            };
            if s.display.is_null() {
                return None;
            }
            s.buffer = CreateCompatibleDC(s.display);
            if s.buffer.is_null() {
                return None;
            }
            let mut info: BITMAPINFO = mem::zeroed();
            info.bmiHeader.biSize = mem::size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = WIDTH as i32;
            info.bmiHeader.biHeight = -(HEIGHT as i32); // Top-down, 4 bytes per pixel.
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            s.bitmap = CreateDIBSection(
                s.display,
                &info,
                DIB_RGB_COLORS,
                &mut s.bits,
                ptr::null_mut(),
                0,
            );
            if s.bitmap.is_null()
                || s.bits.is_null()
                || SelectObject(s.buffer, s.bitmap).is_null()
                || SetStretchBltMode(s.buffer, HALFTONE) == 0
                || SetBrushOrgEx(s.buffer, 0, 0, ptr::null_mut()) == 0
            {
                return None;
            }
            Some(s)
        }
    }

    fn read(&self) -> Capture {
        unsafe {
            let w = GetDeviceCaps(self.display, HORZRES as i32);
            let h = GetDeviceCaps(self.display, VERTRES as i32);
            if w <= 0
                || h <= 0
                || StretchBlt(
                    self.buffer,
                    0,
                    0,
                    WIDTH as i32,
                    HEIGHT as i32,
                    self.display,
                    0,
                    0,
                    w,
                    h,
                    SRCCOPY | CAPTUREBLT,
                ) == 0
                || GdiFlush() == 0
            {
                return Err(FAILED);
            }
            // GdiFlush completed the write to our tightly packed 32-bit DIB.
            Ok(Update::Pixels(
                std::slice::from_raw_parts(self.bits.cast(), WIDTH * HEIGHT).to_vec(),
            ))
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            // Release the memory DC before its selected bitmap.
            if !self.buffer.is_null() {
                DeleteDC(self.buffer);
            }
            if !self.bitmap.is_null() {
                DeleteObject(self.bitmap);
            }
            if !self.display.is_null() {
                DeleteDC(self.display);
            }
        }
    }
}

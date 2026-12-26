//! Read only iRacing's public SDK mapping in the current Windows session.
//! Each poll releases its mapping so it cannot keep a stopped simulator's
//! telemetry object alive. Nothing is opened by the gallery or on pause.
use super::{Decoder, Sample};
use windows_sys::Win32::{Foundation::CloseHandle, System::Memory::*};

struct View(MEMORY_MAPPED_VIEW_ADDRESS);
impl Drop for View {
    fn drop(&mut self) {
        unsafe {
            UnmapViewOfFile(self.0);
        }
    }
}

pub(super) fn poll(decoder: &mut Decoder) -> Option<Sample> {
    let name = windows_sys::w!("Local\\IRSDKMemMapFileName");
    let handle = unsafe { OpenFileMappingW(FILE_MAP_READ, 0, name) };
    if handle.is_null() {
        *decoder = Decoder::default();
        return None;
    }
    // A view owns its own reference once mapped; the handle always closes.
    let mapped = unsafe { MapViewOfFile(handle, FILE_MAP_READ, 0, 0, 0) };
    unsafe {
        CloseHandle(handle);
    }
    if mapped.Value.is_null() {
        return None;
    }
    let view = View(mapped);
    let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
    let len = std::mem::size_of_val(&info);
    if unsafe { VirtualQuery(view.0.Value, &mut info, len) } != len
        || info.State != MEM_COMMIT
        || info.Protect & (PAGE_NOACCESS | PAGE_GUARD) != 0
        || info.BaseAddress != view.0.Value
    {
        return None;
    }
    decoder.sample(|offset, dst| {
        if offset.checked_add(dst.len())? > info.RegionSize {
            return None;
        }
        // Do not create a Rust reference to simulator-owned mutable memory.
        // SAFETY: the live read-only view covers the entire checked range.
        for (i, byte) in dst.iter_mut().enumerate() {
            *byte = unsafe { view.0.Value.cast::<u8>().add(offset + i).read_volatile() };
        }
        Some(())
    })
}

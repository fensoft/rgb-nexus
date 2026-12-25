//! Observe topology changes without repeatedly enumerating every HID collection.
use core_foundation_sys::{
    base::CFRelease,
    runloop::{kCFRunLoopDefaultMode, CFRunLoopGetCurrent, CFRunLoopRun},
};
use io_kit_sys::hid::{
    base::IOHIDDeviceRef,
    manager::{
        IOHIDManagerCreate, IOHIDManagerRegisterDeviceMatchingCallback,
        IOHIDManagerRegisterDeviceRemovalCallback, IOHIDManagerScheduleWithRunLoop,
        IOHIDManagerSetDeviceMatching,
    },
};
use std::{
    ffi::c_void,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc, Arc,
    },
    thread,
    time::{Duration, Instant},
};

#[derive(Default)]
struct Signal {
    generation: AtomicU64,
    live: AtomicBool,
}

unsafe extern "C" fn changed(context: *mut c_void, _: i32, _: *mut c_void, _: IOHIDDeviceRef) {
    if let Some(signal) = (context as *const Signal).as_ref() {
        signal.generation.fetch_add(1, Ordering::Release);
    }
}

pub(super) struct Watch(Arc<Signal>);
impl Watch {
    pub(super) fn start() -> Option<Self> {
        let signal = Arc::new(Signal::default());
        let worker = signal.clone();
        let (ready, result) = mpsc::sync_channel(1);
        thread::Builder::new()
            .name("hid-hotplug".into())
            .spawn(move || unsafe {
                let manager = IOHIDManagerCreate(std::ptr::null(), 0);
                if manager.is_null() {
                    let _ = ready.send(false);
                    return;
                }
                // The worker retains this Arc until its run loop and all
                // manager callbacks have stopped.
                let context = Arc::as_ptr(&worker) as *mut c_void;
                IOHIDManagerSetDeviceMatching(manager, std::ptr::null());
                IOHIDManagerRegisterDeviceMatchingCallback(manager, changed, context);
                IOHIDManagerRegisterDeviceRemovalCallback(manager, changed, context);
                IOHIDManagerScheduleWithRunLoop(
                    manager,
                    CFRunLoopGetCurrent(),
                    kCFRunLoopDefaultMode,
                );
                worker.live.store(true, Ordering::Release);
                if ready.send(true).is_err() {
                    worker.live.store(false, Ordering::Release);
                    CFRelease(manager.cast());
                    return;
                }
                CFRunLoopRun();
                worker.live.store(false, Ordering::Release);
                CFRelease(manager.cast());
            })
            .ok()?;
        result
            .recv_timeout(Duration::from_secs(1))
            .ok()
            .filter(|ok| *ok)?;
        Some(Self(signal))
    }

    pub(super) fn state(&self) -> (bool, u64) {
        (
            self.0.live.load(Ordering::Acquire),
            self.0.generation.load(Ordering::Acquire),
        )
    }
}

#[derive(Default)]
pub(super) struct ScanPolicy {
    previous: Option<(u64, u64, Instant)>,
}
impl ScanPolicy {
    pub(super) fn needs_scan(
        &self,
        live: bool,
        generation: u64,
        resumes: u64,
        now: Instant,
    ) -> bool {
        !live
            || self.previous.is_none_or(|(old, resume, time)| {
                old != generation
                    || resume != resumes
                    || now.saturating_duration_since(time) >= Duration::from_secs(30)
            })
    }
    pub(super) fn record(&mut self, generation: u64, resumes: u64, now: Instant) {
        self.previous = Some((generation, resumes, now));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hid_callbacks_increment_generation() {
        let signal = Signal::default();
        let context = &signal as *const Signal as *mut c_void;
        unsafe {
            changed(context, 0, std::ptr::null_mut(), std::ptr::null_mut());
            changed(context, 0, std::ptr::null_mut(), std::ptr::null_mut());
        }
        assert_eq!(signal.generation.load(Ordering::Acquire), 2);
    }

    #[test]
    #[ignore = "requires a macOS system with HID devices"]
    fn watcher_observes_existing_hid_devices() {
        let watch = Watch::start().expect("HID watcher should start");
        let deadline = Instant::now() + Duration::from_secs(3);
        while watch.state().1 == 0 && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(10));
        }
        let (live, generation) = watch.state();
        assert!(live && generation > 0, "HID notifications were not delivered");
    }

    #[test]
    fn scan_cache_refreshes_on_hotplug_resume_timeout_or_watcher_failure() {
        let start = Instant::now();
        let mut policy = ScanPolicy::default();
        assert!(policy.needs_scan(true, 0, 0, start));
        policy.record(0, 0, start);
        assert!(!policy.needs_scan(true, 0, 0, start + Duration::from_secs(1)));
        assert!(policy.needs_scan(true, 1, 0, start + Duration::from_secs(1)));
        assert!(policy.needs_scan(true, 0, 1, start + Duration::from_secs(1)));
        assert!(policy.needs_scan(true, 0, 0, start + Duration::from_secs(30)));
        assert!(policy.needs_scan(false, 0, 0, start + Duration::from_secs(1)));
    }
}

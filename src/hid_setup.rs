/// macOS hidapi frees a shared error string during enumeration and open.
/// Keep device I/O and waits outside this non-reentrant critical section.
pub fn with_hid_setup<T>(operation: impl FnOnce() -> T) -> T {
    #[cfg(target_os = "macos")]
    let _guard = {
        static SETUP: std::sync::Mutex<()> = std::sync::Mutex::new(());
        SETUP.lock().unwrap_or_else(|err| err.into_inner())
    };
    operation()
}

#[cfg(all(test, target_os = "macos"))]
#[test]
fn hid_setup_excludes_other_threads() {
    use std::{sync::mpsc, thread, time::Duration};

    let (ready, started) = mpsc::channel();
    let (entered, observed) = mpsc::channel();
    thread::scope(|scope| {
        with_hid_setup(|| {
            scope.spawn(move || {
                ready.send(()).unwrap();
                with_hid_setup(|| entered.send(()).unwrap());
            });
            started.recv().unwrap();
            assert_eq!(
                observed.recv_timeout(Duration::from_millis(100)),
                Err(mpsc::RecvTimeoutError::Timeout)
            );
        });
        observed.recv_timeout(Duration::from_secs(2)).unwrap();
    });
}

// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: João Victor Alves
// Git repository: https://github.com/Nooksd/Windows-Sync-SignalRGB
// Git commit: 3e949e0fbe762a18d462427a4245d35ca102b258
// Source: https://github.com/Nooksd/Windows-Sync-SignalRGB/blob/3e949e0fbe762a18d462427a4245d35ca102b258/WindowsSync.html
// Source SHA-256: 12ec5bde6449680aa2f6993d28de3e2555bfae7f05eb5823e66166c89183396f
// Kernel SHA-256: 1305d395f441a3502292569371582de3aecca22c19cb811957611d8e0771def0  specials/windows.rs
#![allow(
    dead_code,
    unused_imports,
    unused_variables,
    unused_mut,
    unused_parens,
    non_snake_case
)]
use super::*;
pub(super) const INFO: Info = Info {
    key: "12ec5bde6449680aa2f6993d28de3e2555bfae7f05eb5823e66166c89183396f",
    title: "Windows Sync",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};
const ACCENT: &str = "#1F8467";

light_kernel!("specials/windows.rs");

impl Snapshot for Kernel {}

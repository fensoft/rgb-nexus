#![cfg_attr(windows, windows_subsystem = "windows")]

mod desktop;

fn main() -> Result<(), slint::PlatformError> {
    desktop::run()
}

#[cfg(target_os = "macos")]
#[path = "mac.rs"]
mod platform;
#[cfg(windows)]
#[path = "windows.rs"]
mod platform;

#[cfg(test)]
mod tests {
    use super::desktop::*;
    #[test]
    fn settings() {
        let mut p = Profile::default();
        p.effect = 15;
        p.level = 37;
        p.offsets[3] = (15, 10);
        let q = Profile::parse(&p.encode());
        assert_eq!((q.effect, q.level, q.offsets[3]), (15, 37, (15, 10)));
        p.offsets[3].1 = -10;
        assert_eq!(Profile::parse(&p.encode()).offsets[3].1, 0);
        assert!(Profile::parse("broken").effect < rgb_hub::EFFECTS.len());
    }
    #[test]
    fn geometry() {
        let keys = layout();
        assert_eq!(keys.len(), 87);
        for k in &keys {
            assert!(k.x >= 0 && k.x + k.w <= 900);
        }
    }
}

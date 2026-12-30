//! The selected model owns USB identity, memory geometry and allowed images.
#[cfg(test)]
use super::images::{APP, FULL};
use super::{
    catalog::{self, Model},
    images::{self, Image},
};
use hidra::{BusType, Hidra, MaybeFuture, Native};
use sinowisp::{ISPDevice, ISPHandle};
use std::{path::Path, thread, time::Duration};

type Result<T> = std::result::Result<T, String>;
type Progress<'a> = &'a dyn Fn(u8, &'static str);
fn error(e: impl std::fmt::Display) -> String {
    e.to_string()
}

fn scan() -> Result<Hidra<Native>> {
    let api = Hidra::<Native>::builder().build().map_err(error)?;
    #[cfg(target_os = "macos")]
    api.set_open_exclusive(false);
    Ok(api)
}

fn isp(d: &hidra::DeviceInfo) -> bool {
    d.vendor_id() == 0x0603 && matches!(d.product_id(), 0x1020 | 0x1021)
}

// R4 replaces the OEM bcdDevice with zero. Only the matching SMK
// product may re-enter ISP without the board's stock revision.
fn revision_matches(model: &Model, revision: u16, product: Option<&str>) -> bool {
    let Some(stock) = model.revision else {
        return true;
    };
    revision == stock
        || (revision == 0
            && matches!(
                (model.id, product),
                ("apayado-k61", Some("SMK APAYADO K61")) | ("zero-x51", Some("SMK Zero X51"))
            ))
}

// Windows splits the two ISP collections; macOS can expose both on one path.
// Fail closed if there is another matching report, even on an identical keyboard.
fn handles(
    model: &Model,
    api: &Hidra<Native>,
    boot: bool,
) -> Result<(ISPHandle, Option<ISPHandle>)> {
    let mut paths = std::collections::BTreeSet::new();
    for d in api.device_list().filter(|d| d.bus_type() == BusType::Usb) {
        let normal = (d.vendor_id(), d.product_id()) == model.usb();
        if normal && model.id != "zuoya-x51" && (d.usage_page(), d.usage()) == (0xff51, 1) {
            return Err("Le firmware détecté appartient à un autre modèle".into());
        }
        if normal && !revision_matches(model, d.release_number(), d.product_string()) {
            return Err("Révision USB incompatible".into());
        }
        if (!boot && isp(d)) || (boot && normal) {
            return Err("Conflit USB : débranche les autres claviers ISP".into());
        }
        if (boot && isp(d) && d.interface_number() == 0)
            || (!boot && normal && d.interface_number() == model.spec.isp_iface_num)
        {
            paths.insert(d.path());
        }
    }
    let mut cmd = None;
    let mut data = None;
    for path in paths {
        let handle = api.open_path(path).wait().map_err(error)?;
        let mut buf = vec![0; hidra::MAX_REPORT_DESCRIPTOR_SIZE];
        let size = handle
            .get_report_descriptor(&mut buf)
            .wait()
            .map_err(error)?;
        let desc = hidparser::parse_report_descriptor(&buf[..size])
            .map_err(|_| "Descripteur HID invalide")?;
        for field in desc.features {
            let id: Option<u32> = field.report_id.map(Into::into);
            let slot = match id {
                Some(id) if id == model.spec.isp_report_id && field.size_in_bits == 40 => &mut cmd,
                Some(6)
                    if boot && field.size_in_bits == (model.spec.platform.page_size + 1) * 8 =>
                {
                    &mut data
                }
                _ => continue,
            };
            if slot.replace(path).is_some() {
                return Err("Plusieurs claviers compatibles : n’en garde qu’un".into());
            }
        }
    }
    let cmd = cmd.ok_or("Interface de programmation absente")?;
    let open = |p: &str| api.open_path(p).wait().map(ISPHandle::from).map_err(error);
    let xfer = if boot {
        let p = data.ok_or("Interface de transfert ISP absente")?;
        if p == cmd {
            None
        } else {
            Some(open(p)?)
        }
    } else {
        None
    };
    Ok((open(cmd)?, xfer))
}

fn enter(model: &Model) -> Result<ISPDevice> {
    let api = scan()?;
    let (cmd, _) = handles(model, &api, false)?;
    if let Err(e) = cmd.send_feature_report(&[5, 0x75, 0, 0, 0, 0]).wait() {
        if !sinowisp::is_expected_error(&e) {
            return Err(error(e));
        }
    }
    drop(cmd);
    drop(api);
    thread::sleep(Duration::from_secs(2));
    for _ in 0..12 {
        let api = scan()?;
        if api.device_list().any(isp) {
            let (cmd, xfer) = handles(model, &api, true)?;
            return Ok(ISPDevice::new(model.spec, cmd, xfer));
        }
        thread::sleep(Duration::from_millis(250));
    }
    Err("Le clavier n’est pas passé en mode ISP".into())
}

fn validate(model: &Model, a: &[u8], b: &[u8]) -> Result<Image> {
    if a.len() != model.spec.total_flash_size() || a != b {
        return Err("Les deux lectures de la mémoire diffèrent".into());
    }
    let boot = &a[model.app()..];
    if let Some(expected) = model.boot {
        // Some Fensoft profiles publish only a legacy bootloader identifier.
        // Firmware payloads themselves are always pinned by SHA-256.
        let actual = if expected.len() == 32 {
            format!("{:x}", md5::compute(boot))
        } else {
            images::digest(boot)
        };
        // Observed on a ZUOYA X51 running the pinned LampArray R4 application.
        // Do not extend this exception to the shared CIY X77 programmer profile.
        const ZUOYA_BOOT: &str = "2a19bbfd8559c16dc4d673b76c286de4a67c9fbade84f79063e773e3d8c04273";
        if expected != actual && !(model.id == "zuoya-x51" && actual == ZUOYA_BOOT) {
            return Err("Bootloader non reconnu : écriture refusée".into());
        }
    }
    let current = images::application(model, &a[..model.app()])?;
    if catalog::models()
        .iter()
        .any(|other| other.id != model.id && other.accepts(&current.hash))
    {
        return Err("Le firmware détecté appartient à un autre modèle".into());
    }
    Ok(current)
}

trait Flash {
    fn enable(&self) -> Result<()>;
    fn read(&self, n: usize, progress: &dyn Fn(usize, usize)) -> Result<Vec<u8>>;
    fn erase(&self) -> Result<()>;
    fn write(&self, data: &[u8], progress: &dyn Fn(usize, usize)) -> Result<()>;
}
impl Flash for ISPDevice {
    fn enable(&self) -> Result<()> {
        self.enable_firmware().wait().map_err(error)
    }
    fn read(&self, n: usize, progress: &dyn Fn(usize, usize)) -> Result<Vec<u8>> {
        self.read(0, n, progress).wait().map_err(error)
    }
    fn erase(&self) -> Result<()> {
        self.erase().wait().map_err(error)?;
        thread::sleep(Duration::from_secs(2));
        Ok(())
    }
    fn write(&self, data: &[u8], progress: &dyn Fn(usize, usize)) -> Result<()> {
        self.write(0, data, progress).wait().map_err(error)
    }
}

fn program(device: &impl Flash, image: &Image, progress: Progress) -> Result<()> {
    // Same reset-vector staging as Sinowisp's write_cycle. The enable command
    // commits the jump only after every application byte has been verified.
    let mut staged = image.bytes.clone();
    let size = staged.len();
    staged.copy_within(1..3, size - 4);
    progress(45, "Effacement de l’application");
    device.erase()?;
    device.write(&staged, &|i, n| {
        progress(50 + (25 * i / n) as u8, "Écriture")
    })?;
    let back = device.read(size, &|i, n| {
        progress(75 + (23 * i / n) as u8, "Vérification")
    })?;
    sinowisp::verify(&image.bytes, &back).map_err(error)?;
    progress(99, "Activation");
    device.enable()
}

fn can_replace(model: &Model, current: &Image) -> bool {
    if model.accepts(&current.hash) {
        return true;
    }
    if model.oem.is_some() {
        return false;
    }
    if model.id == "zero-x51" {
        // Stock descriptor from R4 smk/tests/check_zero_x51.py. The
        // RE-K70-BYK800 shares the USB ID and bootloader, not this profile.
        return current.bytes.get(0xd91..0xd97) == Some(&[0x8a, 0x25, 0x1a, 0, 0x61, 0x30]);
    }
    let (vid, pid) = model.usb();
    let usb = [vid.to_le_bytes(), pid.to_le_bytes()].concat();
    current.bytes.windows(4).any(|w| w == usb)
}

fn cycle(
    model: &Model,
    device: &impl Flash,
    dir: &Path,
    target: Option<&Image>,
    progress: Progress,
    recover: &dyn Fn(String) -> bool,
) -> Result<String> {
    if let Some(image) = target {
        if model.boot.is_none()
            || image.bytes.len() != model.app()
            || !model.accepts(&images::digest(&image.bytes))
        {
            return Err("Image non reconnue pour ce modèle".into());
        }
    }
    let full = model.spec.total_flash_size();
    device.enable()?;
    let a = device.read(full, &|i, n| {
        progress(5 + (18 * i / n) as u8, "Lecture 1 / 2")
    })?;
    let b = device.read(full, &|i, n| {
        progress(23 + (18 * i / n) as u8, "Lecture 2 / 2")
    })?;
    if a.len() != full || a != b {
        return Err("Les deux lectures de la mémoire diffèrent".into());
    }
    // Keep an exact dump even for an unknown build. A full dump is never a
    // valid programming input. Only a pinned application may be restored.
    images::store(&dir.join("backups"), &a)?;
    let Some(image) = target else {
        if model.boot.is_some() {
            if let Ok(current) = images::decode(model, &a[..model.app()], false) {
                images::store(dir, &current.bytes)?;
                return Ok(current.name.into());
            }
        }
        return Ok(format!("{} · {} KiB", model.name, full / 1024));
    };
    let current = validate(model, &a, &b)?;
    images::store(dir, &current.bytes)?;
    if !can_replace(model, &current) {
        return Err("Firmware installé non reconnu : sauvegardé sans écriture".into());
    }
    if current.hash != image.hash {
        if let Err(failure) = program(device, image, progress) {
            // Do not rediscover a generic ISP device: VID/PID alone cannot
            // identify it. Only the original, still-open session may recover.
            if !recover(failure.clone()) {
                return Err(failure);
            }
            program(device, &current, progress)?;
            return Ok(current.name.into());
        }
    }
    Ok(image.name.into())
}

pub(super) fn run(
    model: &Model,
    dir: &Path,
    target: Option<&Image>,
    progress: Progress,
    recover: &dyn Fn(String) -> bool,
) -> Result<String> {
    progress(3, "Passage en mode ISP");
    let device = enter(model)?;
    cycle(model, &device, dir, target, progress, recover)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn x51() -> &'static Model {
        &catalog::models()[0]
    }
    use std::cell::{Cell, RefCell};

    #[test]
    fn r4_revision_checks_distinguish_stock_and_installed_smk() {
        for (id, rev, product) in [
            ("apayado-k61", 0x2001, "SMK APAYADO K61"),
            ("zero-x51", 0x3061, "SMK Zero X51"),
        ] {
            let model = catalog::models().iter().find(|m| m.id == id).unwrap();
            assert!(revision_matches(model, rev, None));
            assert!(revision_matches(model, 0, Some(product)));
            assert!(!revision_matches(model, 0, None));
            assert!(!revision_matches(model, 0, Some("Gaming KB")));
            assert!(!revision_matches(model, rev + 1, Some(product)));
        }
    }

    #[derive(Default)]
    struct Fake {
        memory: RefCell<Vec<u8>>,
        events: RefCell<Vec<&'static str>>,
        fail_verify: Cell<bool>,
    }

    impl Flash for Fake {
        fn enable(&self) -> Result<()> {
            self.events.borrow_mut().push("enable");
            Ok(())
        }
        fn erase(&self) -> Result<()> {
            self.events.borrow_mut().push("erase");
            let mut mem = self.memory.borrow_mut();
            let app = mem.len() - 4096;
            mem[..app].fill(0);
            Ok(())
        }
        fn read(&self, n: usize, progress: &dyn Fn(usize, usize)) -> Result<Vec<u8>> {
            self.events.borrow_mut().push("read");
            let mut out = self.memory.borrow()[..n].to_vec();
            if n + 4096 == self.memory.borrow().len() && self.fail_verify.get() {
                out[987] ^= 1;
            }
            progress(n / 2048, n / 2048);
            Ok(out)
        }
        fn write(&self, data: &[u8], progress: &dyn Fn(usize, usize)) -> Result<()> {
            self.events.borrow_mut().push("write");
            let mut mem = self.memory.borrow_mut();
            let app = mem.len() - 4096;
            assert_eq!(data.len(), app);
            assert_eq!(data[1..3], data[app - 4..app - 2]);
            mem[..app].copy_from_slice(data);
            mem[app - 4..app - 2].fill(0);
            progress(app / 2048, app / 2048);
            Ok(())
        }
    }

    #[test]
    fn r4_stock_checks_require_more_than_a_shared_usb_id() {
        let find = |id| catalog::models().iter().find(|m| m.id == id).unwrap();
        let zero = find("zero-x51");
        let k61 = find("apayado-k61");
        let mut current = Image {
            bytes: vec![0; zero.app()],
            hash: String::new(),
            name: "mock",
        };
        current.bytes[0xd91..0xd97].copy_from_slice(&[0x8a, 0x25, 0x1a, 0, 0x61, 0x30]);
        assert!(can_replace(zero, &current));
        current.bytes[0xd95] = 0;
        assert!(!can_replace(zero, &current));
        current.bytes[0xd91..0xd97].copy_from_slice(&[0x8a, 0x25, 0x3b, 1, 1, 0x20]);
        assert!(!can_replace(k61, &current));
        current.hash = k61.oem.unwrap().into();
        assert!(can_replace(k61, &current));
    }

    #[test]
    #[ignore = "requires local R4 HEX files; simulated USB only"]
    fn r4_programs_small_boards_without_touching_boot() {
        let dir = std::path::PathBuf::from(std::env::var_os("FENSOFT_FIXTURES").unwrap());
        for id in ["zero-x51", "apayado-k61"] {
            let model = catalog::models().iter().find(|m| m.id == id).unwrap();
            let file = format!("{}_lamparray.hex", model.release.unwrap().file);
            let image = images::load(model, &dir.join(file)).unwrap();
            let fake = Fake::default();
            *fake.memory.borrow_mut() = vec![42; model.spec.total_flash_size()];
            program(&fake, &image, &|_, _| {}).unwrap();
            let mem = fake.memory.borrow();
            assert_eq!(
                images::decode(model, &mem[..model.app()], false)
                    .unwrap()
                    .hash,
                image.hash
            );
            assert!(mem[model.app()..].iter().all(|b| *b == 42));
        }
    }

    #[test]
    fn x51_verify_before_enable_and_preserve_boot() {
        let fake = Fake::default();
        *fake.memory.borrow_mut() = vec![42; FULL];
        let mut bytes = vec![0; APP];
        bytes[..3].copy_from_slice(&[2, 0, 230]);
        let image = Image {
            bytes,
            hash: String::new(),
            name: "mock",
        };
        fake.fail_verify.set(true);
        assert!(program(&fake, &image, &|_, _| {}).is_err());
        assert_eq!(fake.events.take(), ["erase", "write", "read"]);
        fake.fail_verify.set(false);
        program(&fake, &image, &|_, _| {}).unwrap();
        assert_eq!(fake.events.take(), ["erase", "write", "read", "enable"]);
        assert!(fake.memory.borrow()[APP..].iter().all(|b| *b == 42));
    }

    #[test]
    #[ignore = "requires local private X51 fixtures; simulated USB only"]
    fn x51_private_round_trip() {
        let fixture = |key| std::path::PathBuf::from(std::env::var_os(key).unwrap());
        let latest = images::load(x51(), &fixture("X51_HEX")).unwrap();
        assert_eq!(latest.hash, x51().release.unwrap().hash);
        let legacy = images::load(x51(), &fixture("X51_LEGACY")).unwrap();
        let fake = Fake::default();
        let full = std::fs::read(fixture("X51_FULL")).unwrap();
        let stock = validate(x51(), &full, &full).unwrap();
        assert_eq!(stock.hash, images::STOCK);
        let dir = fixture("X51_TEST_DIR");
        *fake.memory.borrow_mut() = full.clone();
        let progress = |_: u8, _: &'static str| {};
        cycle(x51(), &fake, &dir, None, &progress, &|_| panic!()).unwrap();
        assert_eq!(fake.events.take(), ["enable", "read", "read"]);
        assert_eq!(
            images::cached(x51(), &dir, images::STOCK).unwrap().bytes,
            stock.bytes
        );
        for image in [&legacy, &latest, &stock] {
            images::store(&dir, &image.bytes).unwrap();
            assert_eq!(
                cycle(x51(), &fake, &dir, Some(image), &progress, &|_| panic!()).unwrap(),
                image.name
            );
            assert_eq!(
                fake.events.take(),
                ["enable", "read", "read", "erase", "write", "read", "enable"]
            );
        }
        assert_eq!(*fake.memory.borrow(), full);
        fake.fail_verify.set(true);
        let restored = cycle(x51(), &fake, &dir, Some(&latest), &progress, &|_| {
            fake.fail_verify.set(false);
            true
        })
        .unwrap();
        assert_eq!(restored, stock.name);
        assert_eq!(*fake.memory.borrow(), full);
        assert_eq!(
            fake.events.take(),
            [
                "enable", "read", "read", "erase", "write", "read", "erase", "write", "read",
                "enable"
            ]
        );
        fake.memory.borrow_mut()[APP + 134] ^= 1;
        assert!(cycle(x51(), &fake, &dir, Some(&latest), &progress, &|_| panic!()).is_err());
        assert_eq!(fake.events.take(), ["enable", "read", "read"]);
    }

    #[test]
    #[ignore = "read-only check of normal X51 report descriptors; never requests ISP"]
    fn x51_programming_descriptor_only() {
        let api = scan().unwrap();
        handles(x51(), &api, false).unwrap();
    }

    #[test]
    #[ignore = "requires K61 backups, never opens USB"]
    fn k61_stock_geometry_and_revision() {
        let model = catalog::models()
            .iter()
            .find(|m| m.id == "apayado-k61")
            .unwrap();
        let dir = std::path::PathBuf::from(std::env::var_os("K61_FIXTURES").unwrap());
        let read = |name: &str| std::fs::read(dir.join(name)).unwrap();
        let image = validate(
            model,
            &read("lecture-1-32k.bin"),
            &read("lecture-2-32k.bin"),
        )
        .unwrap();
        assert_eq!(image.bytes, read("firmware-28k.bin"));
        assert!(model.accepts(&image.hash));
        assert_eq!(model.revision, Some(0x2001));
    }
    #[test]
    fn wrong_model_is_rejected_before_usb() {
        let fake = Fake::default();
        let image = Image {
            bytes: vec![0; APP],
            hash: x51().release.unwrap().hash.into(),
            name: "untrusted",
        };
        assert!(cycle(
            x51(),
            &fake,
            Path::new("."),
            Some(&image),
            &|_, _| {},
            &|_| false
        )
        .is_err());
        assert!(fake.events.borrow().is_empty());
    }

    #[test]
    fn x51_backup_does_not_require_a_known_bootloader() {
        let fake = Fake::default();
        *fake.memory.borrow_mut() = vec![0; FULL];
        let dir = std::env::temp_dir().join(format!("x51-backup-{}", std::process::id()));
        cycle(x51(), &fake, &dir, None, &|_, _| {}, &|_| panic!()).unwrap();
        assert_eq!(fake.events.take(), ["enable", "read", "read"]);
        let dump = dir
            .join("backups")
            .join(format!("{}.bin", images::digest(&fake.memory.borrow())));
        assert_eq!(std::fs::read(&dump).unwrap(), vec![0; FULL]);
        std::fs::remove_file(dump).unwrap();
        std::fs::remove_dir(dir.join("backups")).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    #[ignore = "requires local ZUOYA X51 R4 dump; no USB"]
    fn x51_r4_dump() {
        let full = std::fs::read(std::env::var_os("X51_R4_DUMP").unwrap()).unwrap();
        let current = validate(x51(), &full, &full).unwrap();
        assert_eq!(current.hash, x51().release.unwrap().hash);
        assert!(can_replace(x51(), &current));
    }

    #[test]
    fn x51_requires_two_matching_reads_and_known_bootloader() {
        let mut a = vec![0; FULL];
        a[..3].copy_from_slice(&[2, 0, 230]);
        let mut b = a.clone();
        b[30] = 9;
        assert!(validate(x51(), &a, &b).is_err());
        a[30] = 9;
        assert!(validate(x51(), &a, &b).is_err());
        assert!(validate(x51(), &a[..APP], &b[..APP]).is_err());
    }
}

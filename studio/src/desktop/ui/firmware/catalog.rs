//! Fensoft/sinowisp, lamparray branch: 57 programmer profiles plus the
//! ZUOYA X51, Zero X51, X77 ISO layout and K61. A USB identity is not a firmware identity.
use super::images;
use sinowisp::*;
use std::sync::LazyLock;

pub(super) const LAMPARRAY_TAG: &str = "2.1.0-lamparray-r4";
const R2: &str = "2.1.0-lamparray-r2";
pub(super) const R1: &str = "2.1.0-lamparray-r1";
pub(super) const SINOWISP_REPO: &str = "https://github.com/fensoft/sinowisp";

pub(super) struct Provider {
    pub name: &'static str,
    pub repository: &'static str,
    pub firmware_tag: &'static str,
    pub models: fn() -> &'static [Model],
    pub run: fn(
        &Model,
        &std::path::Path,
        Option<&images::Image>,
        &dyn Fn(u8, &'static str),
        &dyn Fn(String) -> bool,
    ) -> Result<String, String>,
    pub fetch: fn(&Model) -> Result<images::Image, String>,
}
pub(super) const PROVIDERS: &[Provider] = &[Provider {
    name: "Sinowisp",
    repository: SINOWISP_REPO,
    firmware_tag: LAMPARRAY_TAG,
    models,
    run: super::protocol::run,
    fetch: images::fetch,
}];

#[derive(Clone, Copy)]
pub(super) struct Release {
    pub file: &'static str,
    pub hash: &'static str,
    pub older: &'static [(&'static str, &'static str)],
    pub leds: usize,
    pub mono: bool,
}
impl Release {
    pub fn tag_for(&self, hash: &str) -> Option<&'static str> {
        if hash == self.hash {
            return Some(LAMPARRAY_TAG);
        }
        self.older
            .iter()
            .find_map(|&(tag, pin)| (hash == pin).then_some(tag))
    }
}
#[derive(Clone)]
pub(super) struct Model {
    pub id: &'static str,
    pub name: String,
    pub spec: DeviceSpec,
    pub release: Option<Release>,
    pub oem: Option<&'static str>,
    pub boot: Option<&'static str>,
    pub revision: Option<u16>,
}
impl Model {
    pub fn app(&self) -> usize {
        self.spec.platform.firmware_size
    }
    pub fn usb(&self) -> (u16, u16) {
        (self.spec.vendor_id, self.spec.product_id)
    }
    pub fn directory(&self) -> std::path::PathBuf {
        rgb_hub::keyboards::firmware_directory().join(self.id)
    }
    pub fn usb_label(&self) -> String {
        let (vid, pid) = self.usb();
        let rev = self
            .revision
            .map(|n| format!(" · REV {n:04X}"))
            .unwrap_or_default();
        format!("{vid:04X}:{pid:04X}{rev}")
    }
    pub fn matches(&self, q: &str) -> bool {
        let norm = |s: &str| {
            s.chars()
                .filter(char::is_ascii_alphanumeric)
                .collect::<String>()
                .to_ascii_lowercase()
        };
        q.is_empty()
            || norm(&format!("{} {} {}", self.name, self.id, self.usb_label())).contains(&norm(q))
    }
    pub fn accepts(&self, hash: &str) -> bool {
        self.oem == Some(hash)
            || self.release.is_some_and(|r| r.tag_for(hash).is_some())
            || (self.id == "zuoya-x51" && hash == images::LEGACY)
    }
}
const X77_BOOT: &str = "ba957588b74a8c35705dbd54e022c180136d1f73da843a92331458770d35e7f8";
const K61_STOCK: &str = "ef77db1ff28d87d4870f9f3e1bb4779e59a2a10c4e306d5332a43f876ea9670e";
const K61_BOOT: &str = "11ddffd1660fc3e30928b9d244e0ce3a574313346e1b1efb6d7182d1339842ca";
// The fork corrects DK68SE from SH68F90 to SH68F903A (28 KiB + 4 KiB).
const SH903: DeviceSpec = DeviceSpec {
    platform: PlatformSpec {
        firmware_size: 28672,
        bootloader_size: 4096,
        page_size: 2048,
    },
    ..DEVICE_DIERYA_DK68SE
};
fn profile(id: &'static str, name: &str, spec: DeviceSpec) -> Model {
    Model {
        id,
        name: name.into(),
        spec,
        release: None,
        oem: None,
        boot: None,
        revision: None,
    }
}
pub(super) fn models() -> &'static [Model] {
    static ALL: LazyLock<Vec<Model>> = LazyLock::new(|| {
        let mut rows = Vec::new();
        // Pins cover the complete zero-padded ISP application, not the HEX text.
        // Five R2 applications are identical to R4. Only Thor needs a distinct R2 pin.
        let releases = [
            (
                "zuoya-x51",
                "ZUOYA X51",
                DEVICE_CIY_X77,
                "ciy-x77_x51",
                87,
                false,
                "623b1c11922d5b35d7fbb611f9ae55dfc2df553bda40e5eee0beaa7b725b0d0b",
                &[(
                    R1,
                    "9e46e5859b9ad22eb8df8ad5c8e51a899cc5a14b589d1d071911e5ee97007aab",
                )][..],
                X77_BOOT,
            ),
            (
                "ciy-x77",
                "CIY X77 · ANSI",
                DEVICE_CIY_X77,
                "ciy-x77_default",
                87,
                false,
                "0a5226d8c383d1cb6abf9d1f4cc853778de5100ba0aa21730f78fa9e6dd19d00",
                &[(
                    R1,
                    "9766a9fbaaa97a3b53cffcdbe8b78c2fb8ac315c9188d0bdc750dad52d5bbb27",
                )][..],
                X77_BOOT,
            ),
            (
                "ciy-x77-iso",
                "CIY X77 · ISO",
                DEVICE_CIY_X77,
                "ciy-x77_iso",
                88,
                false,
                "68bbe81301fed01e6fcf23365b59c90ad6251efd70517eb76f01e27dc3ec176f",
                &[(
                    R1,
                    "051b6ae6ce91d73e286bbe5c1d7c6d929b08ee06adf8a3ba63c531b6ae180616",
                )][..],
                X77_BOOT,
            ),
            (
                "nuphy-air60",
                "NuPhy Air60 v1",
                DEVICE_NUPHY_AIR60,
                "nuphy-air60_default",
                64,
                false,
                "c3c5029fd5eae41245aa92f54819228078d6004c3a62156131c8e71d9fff90ef",
                &[(
                    R1,
                    "d32d99d711d744425cab175391ca5510ee9674e9654978309820c27704f0eb49",
                )][..],
                "3e0ebd0c440af5236d7ff8872343f85d",
            ),
            (
                "eyooso-z11",
                "E-YOOSO Z11",
                DEVICE_EYOOSO_Z11,
                "eyooso-z11_default",
                61,
                true,
                "e580a80d91f2ce73cd297741f216d82481cf9398ff5dc485a34aa3f82436d8c4",
                &[(
                    R1,
                    "1045d669620d6fdc76a72c5268a12c87e0cfe961a1aa8c3d0cc0fb6033279f6d",
                )][..],
                "3e0ebd0c440af5236d7ff8872343f85d",
            ),
            (
                "genesis-thor-300",
                "Genesis Thor 300",
                DEVICE_GENESIS_THOR_300,
                "genesis-thor-300_default",
                87,
                true,
                "387c79a4676311454b77a1f4f9f06a9aa7814ef427b3692ad45016746149abaf",
                &[
                    (
                        R1,
                        "6a410713eb9388e70e98e7f1cd20e4ed622768c1c7859c8fbd7355668a8f5435",
                    ),
                    (
                        R2,
                        "a19d000983bc4ba7081b297e5410da4aca68663eb78b7ced9b309edc3a7a213f",
                    ),
                ][..],
                "e57490acebcaabfcff84a0ff013955d9",
            ),
        ];
        for (id, name, spec, file, leds, mono, hash, older, boot) in releases {
            rows.push(Model {
                release: Some(Release {
                    file,
                    hash,
                    older,
                    leds,
                    mono,
                }),
                boot: Some(boot),
                oem: (id == "zuoya-x51").then_some(images::STOCK),
                ..profile(id, name, spec)
            });
        }
        rows.push(Model {
            revision: Some(0x2001),
            release: Some(Release {
                file: "apayado-k61_default",
                hash: "3436ddb05608d00353c661fcdb26f0e5b8590d327a6afc2a4a27126600a1394c",
                older: &[],
                leds: 61,
                mono: true,
            }),
            oem: Some(K61_STOCK),
            boot: Some(K61_BOOT),
            ..profile("apayado-k61", "APAYADO K61", SH903)
        });
        rows.push(Model {
            revision: Some(0x3061),
            boot: Some("13df4ce2933f9654ffef80d6a3c27199"),
            release: Some(Release {
                file: "zero-x51_default",
                hash: "1302d3ce687fb3a61f28933837a2d8650348f1a209f244d0985b946cc1c83252",
                older: &[],
                leds: 87,
                mono: true,
            }),
            ..profile("zero-x51", "Zero X51", DEVICE_RE_K70_BYK800)
        });
        let featured = rows.len();
        for (&id, &spec) in DEVICES.entries() {
            if rows[..featured].iter().any(|m| m.id == id) {
                continue;
            }
            let name = id.replace('-', " ").to_ascii_uppercase();
            rows.push(profile(
                id,
                &name,
                if id == "dierya-dk68se" { SH903 } else { spec },
            ));
        }
        // Profiles added by Fensoft after the published sinowisp 2.1.0 crate.
        for (id, name, pid) in [
            ("eyooso-z88", "E-YOOSO Z88", 0x0049),
            ("irok-fe75", "IROK FE75", 0x00fc),
            ("redragon-k681", "Redragon K681", 0x010c),
        ] {
            rows.push(profile(
                id,
                name,
                DeviceSpec {
                    vendor_id: 0x258a,
                    product_id: pid,
                    ..DEVICE_BASE_SH68F90
                },
            ));
        }
        rows.push(profile(
            "stoga-mk25",
            "STOGA MK25",
            DeviceSpec {
                reboot: true,
                ..DEVICE_CIY_X77
            },
        ));
        rows[featured..].sort_by_key(|m| m.id);
        rows
    });
    &ALL
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn r4_and_distinct_older_images_are_model_specific() {
        assert_eq!(PROVIDERS[0].firmware_tag, "2.1.0-lamparray-r4");
        for model in models() {
            let Some(release) = model.release else {
                continue;
            };
            for (tag, pin) in
                std::iter::once((LAMPARRAY_TAG, release.hash)).chain(release.older.iter().copied())
            {
                assert_eq!(release.tag_for(pin), Some(tag));
                assert_eq!(pin.len(), 64);
                assert_eq!(models().iter().filter(|m| m.accepts(pin)).count(), 1);
            }
        }
    }

    #[test]
    fn fensoft_catalog_covers_profiles_layouts_and_stock() {
        let all = models();
        assert_eq!(all.len(), 61);
        assert_eq!(
            all.iter()
                .map(|m| m.id)
                .collect::<std::collections::HashSet<_>>()
                .len(),
            61
        );
        for id in sinowisp::DEVICES.keys() {
            assert!(all.iter().any(|m| m.id == *id));
        }
        assert_eq!(all.iter().filter(|m| m.release.is_some()).count(), 8);
        assert_eq!(all.iter().filter(|m| m.oem.is_some()).count(), 2);
        for id in ["dierya-dk68se", "apayado-k61", "genesis-thor-300"] {
            assert_eq!(all.iter().find(|m| m.id == id).unwrap().app(), 28672);
        }
        assert_ne!(all[0].release.unwrap().hash, all[1].release.unwrap().hash);
        assert_ne!(all[1].release.unwrap().hash, all[2].release.unwrap().hash);
        assert!(all.iter().all(|m| m.app() % m.spec.platform.page_size == 0));
    }
}

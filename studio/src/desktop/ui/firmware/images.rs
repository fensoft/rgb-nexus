use super::catalog::{Model, LAMPARRAY_TAG, SINOWISP_REPO};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Read, Write},
    path::Path,
};

#[cfg(test)]
pub(super) const APP: usize = 60 * 1024;
#[cfg(test)]
pub(super) const FULL: usize = 64 * 1024;
pub(super) const STOCK: &str = "b0e2716419a352013f193c356025a1dd846f9f5c5e66454b520643d51f0156b9";
pub(super) const LEGACY: &str = "b64726b3bc07dc0a151a3a8b21b9d2c67740f0ca3c91c5ee7c1067e0dd1512ae";

pub(super) fn digest(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}

pub(super) struct Image {
    pub bytes: Vec<u8>,
    pub hash: String,
    pub name: &'static str,
}

// ISP reads can expose the jump that the bootloader writes on enable.
// Never silently trim a full dump or another application's reserved data.
fn normalize(b: &mut [u8], size: usize) -> Result<(), String> {
    if b.len() != size
        || size < 8
        || b[0] != 2
        || usize::from(u16::from_be_bytes([b[1], b[2]])) >= size - 5
    {
        return Err("Image invalide pour ce modèle".into());
    }
    if b[size - 5..size - 2] == b[..3] {
        b[size - 5..size - 2].fill(0);
    }
    if b[size - 5..] != [0; 5] {
        return Err("Zone réservée non vide".into());
    }
    Ok(())
}

pub(super) fn decode(model: &Model, raw: &[u8], hex: bool) -> Result<Image, String> {
    let bytes = if hex {
        let text = std::str::from_utf8(raw).map_err(|_| "HEX invalide")?;
        if !text.trim_end().ends_with(":00000001FF") {
            return Err("HEX incomplet".into());
        }
        let mut b =
            sinowisp::from_ihex(text, model.app()).map_err(|_| "HEX invalide ou hors limites")?;
        b.resize(model.app(), 0);
        b
    } else {
        raw.to_vec()
    };
    let image = application(model, &bytes)?;
    if !model.accepts(&image.hash) {
        return Err("Image non reconnue pour ce modèle".into());
    }
    Ok(image)
}

pub(super) fn application(model: &Model, raw: &[u8]) -> Result<Image, String> {
    let mut bytes = raw.to_vec();
    normalize(&mut bytes, model.app())?;
    let hash = digest(&bytes);
    let name = match hash.as_str() {
        LEGACY => "SMK · X51 NKRO · 6a2c3c4",
        _ if model.oem == Some(&hash) => "OEM",
        _ => model
            .release
            .and_then(|r| r.tag_for(&hash))
            .unwrap_or("Sauvegarde locale"),
    };
    Ok(Image { bytes, hash, name })
}

pub(super) fn load(model: &Model, path: &Path) -> Result<Image, String> {
    let hex = match path
        .extension()
        .and_then(|v| v.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "bin" => false,
        "hex" => true,
        _ => return Err("Format attendu : .bin ou .hex".into()),
    };
    let mut buf = Vec::new();
    fs::File::open(path)
        .and_then(|f| f.take(512 * 1024 + 1).read_to_end(&mut buf))
        .map_err(|e| e.to_string())?;
    if buf.len() > 512 * 1024 {
        return Err("Fichier trop volumineux".into());
    }
    decode(model, &buf, hex)
}

pub(super) fn cached(model: &Model, dir: &Path, hash: &str) -> Option<Image> {
    load(model, &dir.join(format!("{hash}.bin")))
        .ok()
        .filter(|v| v.hash == hash)
}

pub(super) fn fetch(model: &Model) -> Result<Image, String> {
    let release = model.release.ok_or("Aucune image disponible")?;
    let url = format!(
        "{SINOWISP_REPO}/releases/download/{LAMPARRAY_TAG}/{}_lamparray.hex",
        release.file
    );
    let mut buf = Vec::new();
    ureq::get(&url)
        .timeout(std::time::Duration::from_secs(30))
        .call()
        .map_err(|e| e.to_string())?
        .into_reader()
        .take(524289)
        .read_to_end(&mut buf)
        .map_err(|e| e.to_string())?;
    if buf.len() > 524288 {
        return Err("Fichier trop volumineux".into());
    }
    let image = decode(model, &buf, true)?;
    if image.hash != release.hash {
        return Err("Empreinte de version incorrecte".into());
    }
    store(&model.directory(), &image.bytes)?;
    Ok(image)
}

// Content-addressed, never overwrite a previous backup (including a damaged one).
pub(super) fn store(dir: &Path, bytes: &[u8]) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("{}.bin", digest(bytes)));
    match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
    {
        Ok(mut f) => f
            .write_all(bytes)
            .and_then(|_| f.sync_all())
            .map_err(|e| e.to_string())?,
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => (),
        Err(e) => return Err(e.to_string()),
    }
    if fs::read(&path).map_err(|e| e.to_string())? != bytes {
        return Err("Sauvegarde locale endommagée".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn x51_rejects_raw_full_flash_and_unknown_images() {
        let decode = |raw: &[u8], hex| super::decode(&super::super::catalog::models()[0], raw, hex);
        assert!(decode(&vec![0; 65536], false).is_err());
        assert!(decode(&vec![0; APP], false).is_err());
        assert!(decode(b":01F00000010E\n:00000001FF", true).is_err());
        assert!(decode(b":00000001FF", true).is_err());
    }

    #[test]
    fn x51_only_normalizes_the_mirrored_application_vector() {
        let mut b = vec![0; APP];
        b[..3].copy_from_slice(&[2, 0, 230]);
        b[APP - 5..APP - 2].copy_from_slice(&[2, 0, 230]);
        normalize(&mut b, APP).unwrap();
        assert_eq!(&b[APP - 5..], &[0; 5]);
        b[APP - 5..APP - 2].copy_from_slice(&[2, 0, 229]);
        assert!(normalize(&mut b, APP).is_err());
    }

    #[test]
    #[ignore = "requires local copies of Fensoft HEX files; no USB or network"]
    fn fensoft_images_match_only_their_own_model() {
        let dir = std::path::PathBuf::from(std::env::var_os("FENSOFT_FIXTURES").unwrap());
        let models = super::super::catalog::models();
        for m in models {
            let Some(release) = m.release else { continue };
            let file = dir.join(format!("{}_lamparray.hex", release.file));
            let image = load(m, &file).unwrap();
            assert_eq!(image.hash, release.hash);
            assert_eq!(image.name, "2.1.0-lamparray-r4");
            if !release.older.is_empty() {
                for (key, tag) in [
                    ("FENSOFT_R1", "2.1.0-lamparray-r1"),
                    ("FENSOFT_R2", "2.1.0-lamparray-r2"),
                ] {
                    let Some(old) = std::env::var_os(key) else {
                        continue;
                    };
                    let old = std::path::PathBuf::from(old).join(file.file_name().unwrap());
                    let previous = load(m, &old).unwrap();
                    let identical = key == "FENSOFT_R2" && m.id != "genesis-thor-300";
                    assert_eq!(previous.hash == image.hash, identical);
                    assert_eq!(previous.name, if identical { LAMPARRAY_TAG } else { tag });
                }
            }
            assert_eq!(image.bytes.len(), m.app());
            for other in models.iter().filter(|v| v.id != m.id) {
                assert!(
                    decode(other, &image.bytes, false).is_err(),
                    "{} -> {}",
                    m.id,
                    other.id
                );
            }
            store(&dir.join(m.id), &image.bytes).unwrap();
        }
    }
}

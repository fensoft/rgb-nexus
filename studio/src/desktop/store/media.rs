//! Profiles carry a content digest, never an arbitrary path or URL. Only a
//! file explicitly chosen in the foreground may enter the media library.
use super::*;
use std::path::Path;
const INVALID: &str = "Sélectionnez une image ou un GIF dans les réglages de l’effet.";
fn path(key: &str) -> Result<PathBuf, String> {
    if key.len() != 64 || !key.bytes().all(|c| matches!(c,b'0'..=b'9'|b'a'..=b'f')) {
        return Err(INVALID.into());
    }
    Ok(market::cache().join("media").join(key))
}
fn read(file: &Path) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    if !file.is_file() {
        return Err(INVALID.into());
    }
    fs::File::open(file)
        .and_then(|f| {
            f.take(media_effects::MAX_BYTES as u64 + 1)
                .read_to_end(&mut bytes)
        })
        .map_err(|_| INVALID)?;
    if bytes.len() > media_effects::MAX_BYTES {
        return Err("Image trop volumineuse (8 Mio maximum).".into());
    }
    Ok(bytes)
}
pub(crate) fn load(params: &Value) -> Result<Vec<u8>, String> {
    let key = params["media"].as_str().ok_or(INVALID)?;
    let dest = path(key)?;
    if dest.is_symlink() {
        return Err(INVALID.into());
    }
    let bytes = read(&dest)?;
    if format!("{:x}", Sha256::digest(&bytes)) != key {
        return Err(INVALID.into());
    }
    Ok(bytes)
}
pub(crate) fn import(file: &Path) -> Result<String, String> {
    let bytes = read(file)?;
    match image::guess_format(&bytes) {
        Ok(image::ImageFormat::Png | image::ImageFormat::Jpeg | image::ImageFormat::Gif) => {}
        _ => return Err("Choisissez une image PNG, JPEG ou GIF.".into()),
    }
    let key = format!("{:x}", Sha256::digest(&bytes));
    let dest = path(&key)?;
    let dir = dest.parent().unwrap();
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    if dir.is_symlink() || dest.is_symlink() {
        return Err(INVALID.into());
    }
    if dest.exists() && read(&dest)? == bytes {
        return Ok(key);
    }
    let temp = dest.with_extension(format!("{}.tmp", std::process::id()));
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut out = options.open(&temp).map_err(|e| e.to_string())?;
    let result = out.write_all(&bytes);
    drop(out);
    if let Err(e) = result.and_then(|_| fs::rename(&temp, &dest)) {
        let _ = fs::remove_file(temp);
        return Err(e.to_string());
    }
    Ok(key)
}
#[test]
fn arbitrary_file_names_are_not_media_ids() {
    for s in [
        "",
        "../secret",
        "https://example.test/a.gif",
        "/tmp/test.png",
        &"F".repeat(64),
    ] {
        assert!(path(s).is_err());
    }
}

// Called by the isolated library test so it never writes to the user cache.
#[cfg(test)]
pub(crate) fn verify_stored_image(root: &Path) {
    let source = root.join("sample.png");
    image::RgbImage::from_pixel(5, 5, image::Rgb([37, 143, 225]))
        .save(&source)
        .unwrap();
    let hash = import(&source).unwrap();
    assert_eq!(import(&source).unwrap(), hash);
    fs::remove_file(source).unwrap();
    let params = json!({"media":hash});
    let raw = load(&params).unwrap();
    for (_, kind) in media_effects::registered() {
        let mut effect = kind.instance(&params, &raw).unwrap();
        assert_eq!(effect.frame(0., &[[150, 80]]), [[37, 143, 225]]);
    }
    fs::write(path(&hash).unwrap(), b"modified").unwrap();
    assert!(load(&params).is_err());
}

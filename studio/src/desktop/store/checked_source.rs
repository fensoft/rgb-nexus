//! Canonical post-verification HTML, shared by Studio and the offline generator.
use serde_json::Value;
use sha2::{Digest, Sha256};
pub(super) const SCRIPT_LIMIT: usize = 2_000_000;
// Preserve the original download digest even for legacy patterns whose generator
// inserted this adapter without a consumer. Only strip it AFTER verification.
pub(super) const PIXEL_AUDIO_HOOK: &str = "audio(){const f=engine.audio.freq;frequencyData=Array.from({length:32},(_,i)=>(f[i*6]||0)/255);\n        energyAverage=engine.audio.density||0;maxFrequencyMagnitude=Math.max(...frequencyData);\n        maxFrequency=frequencyData.indexOf(maxFrequencyMagnitude)*625;}";

pub(super) fn checked(row: &Value, data: Vec<u8>) -> Result<String, String> {
    if data.len() > SCRIPT_LIMIT || row["sha256"] != format!("{:x}", Sha256::digest(&data)) {
        return Err("Révision modifiée".into());
    }
    let mut html = String::from_utf8(data).map_err(|e| e.to_string())?;
    if row["unusedAudioHook"] == true && row["audio"] == false && row["repo"] == "Pixelblaze" {
        html = html.replacen(PIXEL_AUDIO_HOOK, "", 1);
    }
    if row["helpers"] == true {
        html = with_pixel_helpers(&html);
    }
    Ok(html)
}

// Use exactly the same wrapper for verification and rendering.
pub(crate) fn with_pixel_helpers(html: &str) -> String {
    html.replacen(
        "const _program=",
        &format!(
            "{}\nconst _program=",
            include_str!("../../../runtime/pixel_helpers.js")
        ),
        1,
    )
    .replace(
        "return _noise.get(x,y,z)*2-1",
        "return _noise.get(...[x,y,z].map((v,i)=>_wrap[i]?mod(v,_wrap[i]):v))*2-1",
    )
    .replace(
        "function resetTransform(){",
        "function resetTransform(){_tz=0;",
    )
    .replace("b*u+d*v+f,0)", "b*u+d*v+f,_tz)")
    .replace(
        "const _program=(function(){",
        "const _program=(function(){var livecount=0,secondcolor=0,timer=0;",
    )
}

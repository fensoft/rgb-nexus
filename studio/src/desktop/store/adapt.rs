//! Canonical Marketplace bytes, shared with the offline transpiler.
use serde_json::Value;

pub(super) fn adapt(row: &Value) -> Vec<u8> {
    let header = r#"<meta property="tempo" type="number" label="Tempo (%)" min="1" max="300" default="100">
<meta property="hueFx" type="hue" label="Hue" min="0" max="360" default="0">
<meta property="gain" type="number" label="Gain (%)" min="0" max="200" default="100">
<meta property="scaleFx" type="number" label="Scale (%)" min="10" max="300" default="100">
<meta property="reverseFx" type="boolean" label="Reverse" default="false">
<canvas width="320" height="200"></canvas><script>"#;
    let audio = if row["audio"] == true {
        "const freq=engine.audio.freq,band=n=>(freq[clamp(n/199)*199|0]||0)/255\nconst avg=(start,end)=>freq.slice(start,end).reduce((a,b)=>a+b,0)/((end-start)*255)\nconst bass=avg(0,12),mid=avg(12,75),high=avg(75,200),level=(bass+mid+high)/3"
    } else {
        "const level=0,band=()=>0"
    };
    let js = include_str!("../../../runtime/adapt.js")
        .replace("\r\n", "\n")
        .replace("/*AUDIO*/", audio)
        .replace("/*RECIPE*/", row["recipe"].as_str().unwrap());
    format!(
        "{header}// {}:{}\n{js}</script>",
        row["repo"].as_str().unwrap(),
        row["path"].as_str().unwrap()
    )
    .into_bytes()
}

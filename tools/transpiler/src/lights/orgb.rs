//! Lower the ORGB family after the caller has checked the complete source digest.
//! Each specialization keeps its own animation state. The original scripts use
//! two different first-tick conventions; retain that distinction at emission.
// The optional parameter list declares persistent Kernel fields, not frame
// locals. Accept Rust types and a block so rustfmt can format both in place.
macro_rules! kernel {
    (|$($name:ident:$ty:ty),+ $(,)?| $body:block) => {
        (stringify!($($name:$ty),+), stringify!($body))
    };
    ($body:block) => { ("", stringify!($body)) };
}
mod audio;
mod columns;
mod fields;
mod gradients;
mod particles;
mod patterns;
mod waves;

type Parts = (&'static str, &'static str);
pub(super) fn lower(key: &str, source: &str) -> Option<String> {
    if matches!(key, "32ae7786" | "221684f3") {
        return Some(concat!(part!("orgb/math.rs"), part!("orgb/mosaic.rs")).into());
    }
    let (fields, body) = waves::lower(key)
        .or_else(|| columns::lower(key))
        .or_else(|| audio::lower(key))
        .or_else(|| particles::lower(key))
        .or_else(|| fields::lower(key))
        .or_else(|| gradients::lower(key))
        .or_else(|| patterns::lower(key))?;
    let time = if source.contains("const now = Date.now()") {
        "h.now"
    } else {
        "h.time"
    };
    let tick = if source.contains("lastTime === 0 ?") {
        "let dt=if self.last==0.0 {0.016} else {(now-self.last)/1000.0};self.last=now;if dt<=0.0{return;}"
    } else {
        "let dt=(now-self.last)/1000.0;self.last=now;"
    };
    let dense = if body
        .split_whitespace()
        .collect::<String>()
        .contains("h.points")
    {
        "const DENSE:bool=true;"
    } else {
        ""
    };
    let utilities = part!("orgb/math.rs");
    Some(format!(
        r#"
    {dense}
    {utilities}
    #[derive(Default)]
    struct Kernel {{ last:f64, phase:f64, {fields} }}
    impl Light for Kernel {{
        fn draw(&mut self,c:&mut Canvas,h:&Host){{
            use std::f64::consts::{{PI,TAU}};
            let now={time};
            {tick}
            let n=|key:&str| h.num(key);
            let random=h.flag("random_colors");
            let speed=n("speed");
            {body}
        }}
    }}"#
    ))
}

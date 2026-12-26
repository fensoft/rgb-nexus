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
    if row["pixelCompat"] == true && row["repo"] == "Pixelblaze" {
        html = pixel_controls(&html, row["sha256"].as_str().unwrap());
        let start = "const _program=(function(){\n";
        let end = "\nreturn {before:typeof beforeRender";
        let (prefix, tail) = html.split_once(start).ok_or("invalid pattern start")?;
        let (program, suffix) = tail.rsplit_once(end).ok_or("invalid pattern end")?;
        let normalized = normalize_pixel(program, row["sha256"].as_str().unwrap())?;
        html = format!("{prefix}{start}{normalized}{end}{suffix}");
    }
    if row["helpers"] == true {
        html = with_pixel_helpers(&html);
        if row["pixelCompat"] == true && html.contains("function timer(") {
            html = html.replacen(
                "var livecount=0,secondcolor=0,timer=0;",
                "var livecount=0,secondcolor=0;",
                1,
            );
        }
    }
    if row["pixelCompat"] == true && row["sha256"].as_str().unwrap().starts_with("3d68e41b") {
        html = html
            .replacen(
                "let _tz=0",
                include_str!("../../../runtime/pixel_rotation.js"),
                1,
            )
            .replace(
                "function resetTransform(){_tz=0;",
                "function resetTransform(){_zu=_zv=_tz=0;",
            )
            .replace("_tz*=z", "_zu*=z;_zv*=z;_tz*=z")
            .replace("b*u+d*v+f,_tz)", "b*u+d*v+f,_zu*u+_zv*v+_tz)");
    }
    if row["pixelCompat"] == true && button_pattern(row["sha256"].as_str().unwrap()) {
        html=html.replacen("const _program=", "let _pressedUntil=0;window.onCanvasTapped=()=>{_pressedUntil=performance.now()+120};function buttonPressed(){return +(performance.now()<_pressedUntil);}\nconst _program=",1);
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

#[test]
fn pb_numeric_defaults_and_discrete_indexing() {
    let code = "var t1;var a=array(4);function render(i){t1+=0.1;hsv(a[i/2],1,t1)}";
    let revised = normalize_pixel(code, "test").unwrap();
    assert!(revised.contains("t1=0"));
    assert!(revised.contains("a[Math.trunc(i/2)]"));
    let nested = "/* var x; */ var s='a[i]'; var y=b[a[i/2]];";
    assert_eq!(
        normalize_pixel(nested, "test").unwrap(),
        "/* var x; */ var s='a[i]'; var y=b[Math.trunc(a[Math.trunc(i/2)])];"
    );
    assert!(normalize_pixel("var x = ;", "test").is_err());
}

// Normalize only reviewed revisions after checking the original download.
// Pixelblaze numeric declarations start at zero and subscripts use the
// integer part. Work on syntax nodes, never comments, strings or user HTML.
pub(crate) fn normalize_pixel(source: &str, key: &str) -> Result<String, String> {
    let mut parser = tree_sitter::Parser::new();
    parser
        .set_language(&tree_sitter_javascript::LANGUAGE.into())
        .map_err(|e| e.to_string())?;
    let tree = parser.parse(source, None).ok_or("missing pattern tree")?;
    if tree.root_node().has_error() {
        return Err("invalid Pixelblaze syntax".into());
    }
    let mut edits = Vec::new();
    let mut stack = vec![tree.root_node()];
    while let Some(node) = stack.pop() {
        match node.kind() {
            "variable_declarator" if node.child_by_field_name("value").is_none() => {
                let name = node.child_by_field_name("name").ok_or("missing binding")?;
                if name.kind() == "identifier"
                    && !matches!(
                        &source[name.byte_range()],
                        "magHiBin"
                            | "frequencyData"
                            | "accelerometer"
                            | "pb1"
                            | "pb2"
                            | "particles"
                            | "work_particles"
                            | "pixelsBeforeAfter"
                            | "speed"
                    )
                {
                    edits.push((name.end_byte(), "=0"));
                }
            }
            "subscript_expression" => {
                let index = node.child_by_field_name("index").ok_or("missing index")?;
                if index.kind() != "number" || source[index.byte_range()].contains('.') {
                    edits.push((index.start_byte(), "Math.trunc("));
                    edits.push((index.end_byte(), ")"));
                }
            }
            _ => {}
        }
        let mut cursor = node.walk();
        stack.extend(node.named_children(&mut cursor));
    }
    let mut code = source.to_owned();
    edits.sort_by_key(|e| e.0);
    for (offset, insert) in edits.into_iter().rev() {
        code.insert_str(offset, insert);
    }
    // Implicit globals read before their first assignment.
    let vars=match key.get(..8).unwrap_or_default(){
        "dda44aac"=>"h=0",
        "976e2568"|"93602bea"|"b76c8dab"=>"thirdcolor=0",
        "01d02159"=>"hue=0",
        "6061b989"=>"random3=0,random2=0,pxmagBass=0,pxmagLow=0,pxmagMid=0,pxmagHigh=0,bndmaxBass=0,bndmaxLow=0,bndmaxMid=0,bndmaxHigh=0,bndavgLow=0,bndavgMid=0,bndavgHigh=0,maBass=0,maLow=0,maMid=0,maHigh=0,peakBass=0,peakLow=0,peakMid=0,peakHigh=0,timerdim=0,stopLtma=0,pcount=0,tcnt=0,t=0,random1=0,random4=0,random5=0,white=0,dimwhite=0,bandpeak=0,LowdiminTimer=0,MiddiminTimer=0,HighdiminTimer=0",
        "1815639a"=>"pxmagBass=0,bndmaxBass=0,bndmaxLow=0,bndmaxMid=0,bndmaxHigh=0,peakBass=0,peakLow=0,peakMid=0,peakHigh=0,peak=0,sumStma=0,sumLtma=0,sumBass=0,sumLow=0,sumMid=0,sumHigh=0,pattern=0,timerpeak=0,beat=0,pcount=0,tcnt=0,barwidth=0,t=0,random1=0,random4=0,random5=0,threshold=0",
        "912cf837"=>"accumMs=0,blinkDuration=0,offDuration=0,pixel=0,hue=0,twinkling=0",
        "224eaec3"=>"wingColorSeed=0",
        "30a6a14a"=>"lastWeekday=0",
        "42cc3447"=>"pixel=0,blockBase=0,colour=0,lt=0",
        _=>"",
    };
    if !vars.is_empty() {
        code = format!("var {vars};\n{code}");
    }
    match key.get(..8).unwrap_or_default() {
        // GPIO 26 is a scheduled auxiliary output, never read by the LED algorithm.
        "991290e0" | "8136c3aa" => {
            code = regex::Regex::new(
                r"(?m)^[ \t]*(?:pinMode|digitalWrite)\(26,\s*(?:OUTPUT|HIGH|LOW)\)",
            )
            .unwrap()
            .replace_all(&code, "")
            .replace("hsv24(", "hsv(");
        }
        // Sunrise ships with disableAltMode=true; no selector pin in Studio.
        "1bc7246e" => {
            code = code
                .replace("pinMode(4,INPUT)", "")
                .replace("disableAltMode || digitalRead(4)", "disableAltMode")
        }
        // The preview sends the active-low pulse to the original debounce logic.
        "28eb3adf" => {
            code = code
                .replace("pinMode(buttonPin, INPUT_PULLUP)", "")
                .replace("lastButtonState = HIGH", "lastButtonState = 1")
                .replace("digitalRead(buttonPin)", "(1-buttonPressed())");
        }
        "af6683b1" => {
            // A click is a pulse from the crank sensor. Both coils share
            // the same brightness functions. Select the upper coil (node 0).
            let start = code.find("var intensityStateFns").ok_or("missing states")?;
            let end = code.find("var stateCount").ok_or("missing state count")?;
            code.replace_range(start..end,"var intensityStateFns=[slowPulse,bright,bright,bright,bright,bright,bright,successFlash];\n");
            code = code
                .replace(
                    "var sensorActivatedValue = LOW",
                    "var sensorActivatedValue = 0",
                )
                .replace("pinMode(33, INPUT_PULLDOWN);", "")
                .replace("digitalRead(33)", "(1-buttonPressed())")
                .replace("intensityStateFns[0].length", "intensityStateFns.length")
                .replace("intensityStateFns[1].length", "intensityStateFns.length")
                .replace(
                    "intensityStateFns[Math.trunc(nodeId())]",
                    "intensityStateFns",
                )
                .replace("nodeId()", "0");
        }
        "64be2354" => {
            // ChrisNZ explicitly documents this configuration for matrices
            // without a sensor board: restart each ball once it settles.
            let start = code
                .find("xa = accelerometer")
                .ok_or("missing motion sample")?;
            let end = code[start..]
                .find("for (i = 0; i < width; i++)")
                .ok_or("missing bounce loop")?
                + start;
            code.replace_range(start..end, "");
            code = code
                .replace("var width = 16", "var width = 22")
                .replace("// init(i)", "init(i)");
            code.insert_str(0, "var time=0;\n");
        }
        // Light Organ configures a pin but reads only the audio spectrum.
        "6061b989" => {
            code = code
                .replace("pinMode(35, ANALOG)", "")
                .replace("arraySort(encoded)", "arraySortBy(encoded,orderNumbers)")
                .replace("arraySort(magHiBin)", "arraySortBy(magHiBin,orderNumbers)");
            code += "\nfunction orderNumbers(a,b){return a-b;}";
        }
        // Replace the source strip's fixed 300-pixel half-height with
        // the size calculated from the actual mapped LED count.
        "999a1837" => {
            code = code.replace(
                "abs(300 - (i % (height * 2)) - 1)",
                "abs(height - (i % (height * 2)) - 1)",
            )
        }
        // The pulse cursor is per bin. Localize the scratch variable named
        // time (which otherwise overwrites the adapter's time function).
        "ca4f4d2a" => {
            code = code.replace(
                "if( L3Index < 0) L3Index += 32768;",
                "if( L3Index[index] < 0) L3Index[index] += 32768;",
            );
            code.insert_str(0, "var time=0;\n");
        }
        "2f3a0062" => {
            code = code.replace(
                "hoursInDay = currentWakeTime-HALFRISE",
                "hoursInDay = 7-0.5",
            )
        }
        "458627e9" => {
            // The mapping callback only reads tgtIndex. The original code
            // packs two indices in the halves of a 16.16 fixed-point word.
            code = code
                .replace(
                    "mapPixels(loadTargetCoords)",
                    "loadTargetCoords(tgtIndex,(tgtIndex%22+.5)/22,(floor(tgtIndex/22)+.5)/6)",
                )
                .replace("var render2D=0", "var mappingPhase=0")
                .replace("render2D = renderMapNeighborhood", "mappingPhase=1")
                .replace("render2D = renderDrawColors", "mappingPhase=0")
                .replace("matches.sort()", "arraySortBy(matches,orderNumbers)")
                .replace("neighbors.sort()", "arraySortBy(neighbors,orderNumbers)");
            code = regex::Regex::new(r">>\s*16")
                .unwrap()
                .replace_all(&code, "/65536")
                .into_owned();
            for bits in [16, 8, 6] {
                code = code.replace(&format!("<< {bits}"), &format!("* {}", 1 << bits));
            }
            code+="\nfunction orderNumbers(a,b){return a-b;}\nfunction render2D(i,x,y){if(mappingPhase)renderMapNeighborhood(i,x,y);else renderDrawColors(i,x,y);}";
        }
        "daabd3c2" => {
            // PB's implicit numeric return is zero, not JS undefined.
            let start = code
                .find("function getWindDirection(")
                .ok_or("missing wind function")?;
            let end = code[start..]
                .find("function swapBuffers")
                .ok_or("missing buffer switch")?
                + start;
            let position = code[..end].rfind('}').ok_or("missing wind return")?;
            code.insert_str(position, "\nreturn 0;\n");
        }
        "332c246a" => {
            // Pixelblaze swaps array references via XOR. JS would coerce the
            // color vectors to integers and lose both references.
            let start = code.find("function flip(Pallet)").ok_or("missing flip")?;
            let end = code[start..]
                .find("function beginSunset")
                .ok_or("missing sunset")?
                + start;
            code.replace_range(start..end,"function flip(Pallet){var west=Pallet[0];var east=Pallet[1];Pallet[0]=Pallet[3];Pallet[1]=Pallet[2];Pallet[2]=east;Pallet[3]=west;}\n");
            // Unused timetable of function references: this revision calls its
            // phases directly in ColorChoices().
            if let Some(start) = code.find("var TimeTable =") {
                let end = code[start..].find("]]").ok_or("unfinished timetable")? + start + 2;
                code.replace_range(start..end, "");
            }
            for (i, name) in [
                "inputNumberᵐ",
                "inputNumberᴹ",
                "inputNumberᴍ",
                "rgbPickerMꓪ",
            ]
            .iter()
            .enumerate()
            {
                code = code.replace(name, &format!("control_{i}"));
            }
        }
        // The original program assigns one of two functions to a descriptor.
        // Store the direction and keep the same finite dispatch at the read.
        "035373c8" => {
            code = code.replace("(dir) ? waveForward : waveReverse", "dir");
            for i in 1..=4 {
                let layer = format!("layer{i}");
                code = code.replace(
                    &format!("{layer}[1]({layer}[4])"),
                    &format!("({layer}[1]?waveForward({layer}[4]):waveReverse({layer}[4]))"),
                );
            }
        }
        _ => {}
    }
    // These patterns use a physical controller's ordinal only to select
    // one tile of the display. Studio is a single controller (index zero).
    if key.starts_with("999a1837") || key.starts_with("2ca5f38c") {
        code = format!("function nodeId(){{return 0;}}\n{code}");
    }
    Ok(code)
}

// The legacy importer scanned comments for sliders. Correct the two known
// commented-out declarations only after authenticating the downloaded bytes.
pub(crate) fn pixel_controls(html: &str, key: &str) -> String {
    let mut html = html.to_string();
    let mut add = |index: usize, label: &str, call: &str| {
        let meta = format!(
            r#"<meta property="pb{index}" label="{label}" type="number" min="0" max="100" default="50"><canvas"#
        );
        html = html.replacen("<canvas", &meta, 1);
        html = html.replacen(
            "\nreturn {before:typeof beforeRender",
            &format!("\n{call};\nreturn {{before:typeof beforeRender"),
            1,
        );
    };
    let sliders: &[&str] = match key.get(..8).unwrap_or_default() {
        "64be2354" => {
            // Motion sensitivity has no meaning in automatic bounce mode.
            html=html.replace(r#"<meta property="pb1" label="Motion Sensitivity" type="number" min="0" max="100" default="50">"#,"")
                .replace("sliderMotionSensitivity(window.pb1/100);","");
            for i in [2, 3] {
                html = html
                    .replace(&format!("pb{i}\""), &format!("pb{}\"", i - 1))
                    .replace(&format!("window.pb{i}/"), &format!("window.pb{}/", i - 1));
            }
            return html;
        }
        "332c246a" => {
            for (i, (label, min, max, default, variable)) in SUNRISE_TIMES.iter().enumerate() {
                let index = i + 3;
                let meta = format!(
                    r#"<meta property="pb{index}" label="{label}" type="number" min="{min}" max="{max}" default="{default}"><canvas"#
                );
                html = html.replacen("<canvas", &meta, 1);
                html = html.replacen(
                    "\nreturn {before:typeof beforeRender",
                    &format!("\n{variable}=window.pb{index};\nreturn {{before:typeof beforeRender"),
                    1,
                );
            }
            return html;
        }
        "3f1dde26" => &["sliderParam1"],
        "e931b84f" => &[
            "sliderThreshold",
            "sliderStates",
            "sliderExcited",
            "sliderRefractory",
        ],
        "febff169" => {
            // AutoMap displays exactly one cell. Start at the upper-left key
            // and expose all 132 indices (a percentage skips some cells).
            add(0, "Pixel index", "pixel=round(window.pb0)");
            return html.replace(
                r#"label="Pixel index" type="number" min="0" max="100" default="50""#,
                r#"label="Pixel index" type="number" min="0" max="131" default="0""#,
            );
        }
        "2bbb9504" => {
            add(1, "Deploy (above 0)", "toggleDeployOrRetract(window.pb1>0)");
            return html;
        }
        "4e2777c6" => {
            add(
                2,
                "Primary hue",
                "hsvPickerPrimaryColor(window.pb2/100,1,1)",
            );
            add(
                3,
                "Secondary hue",
                "hsvPickerSecondaryColor((window.pb3/100+0.5)%1,1,1)",
            );
            return html;
        }
        _ => return html,
    };
    for (i, method) in sliders.iter().enumerate() {
        let index = i + 3;
        let meta = format!(r#"<meta property="pb{index}"[^>]*>"#);
        html = regex::Regex::new(&meta)
            .unwrap()
            .replace(&html, "")
            .into_owned();
        html = html.replace(&format!("{method}(window.pb{index}/100);"), "");
    }
    html
}
pub(crate) const SUNRISE_TIMES: [(&str, i32, i32, i32, &str); 4] = [
    ("Wake (minutes after midnight)", 0, 1439, 420, "wakeTime"),
    (
        "Weekend wake (minutes after midnight)",
        0,
        1439,
        540,
        "weekendWakeTime",
    ),
    ("Sleep (minutes after midnight)", 0, 1439, 1260, "sleepTime"),
    ("Sunrise duration (minutes)", 1, 360, 120, "RISE"),
];

pub(crate) fn button_pattern(key: &str) -> bool {
    matches!(
        key,
        "28eb3adffb14b7feabc34e1da2558f77e5c1bbf0ddff5709aeaf14c6d85eb790"
            | "af6683b180d4ad48abbfde6bfaf1aebf3729857bd9bf7ff93ece713b61c5a588"
    )
}

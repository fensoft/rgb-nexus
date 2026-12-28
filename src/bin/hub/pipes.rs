use super::*;
use std::{
    fs::File,
    os::windows::io::{AsRawHandle, FromRawHandle},
    ptr::null_mut,
};
use win::Win32::{
    Foundation::*,
    Security::{
        Authorization::ConvertStringSecurityDescriptorToSecurityDescriptorW, SECURITY_ATTRIBUTES,
    },
    System::{Pipes::*, RemoteDesktop::WTSGetActiveConsoleSessionId},
};
include!("keys.rs");

#[test]
fn chroma_temporarily_overrides_in_process_studio() {
    // Test the actual broker reader on a private pipe, never the installed service.
    let name = format!("RgbHub-test-chroma-{}", std::process::id());
    let server = pipe(&name, false).unwrap();
    let mut client = std::fs::OpenOptions::new()
        .write(true)
        .open(format!(r"\\.\pipe\{name}"))
        .unwrap();
    connect(&server).unwrap();
    let batch = |color| Batch { legacy: [color; 87], devices: vec![] };
    output::configure(&json!({"hid": false}));
    assert_eq!(output::CONFIG.lock().unwrap()["hid"], false);
    assert!(output::send_batch(batch([1; 3])));
    assert_eq!(output::status()["active"], "rust");
    let mut color = [0u8; 19];
    color[..3].copy_from_slice(&[3, 1, 1]);
    color[7] = 1;
    color[11..14].copy_from_slice(&[10, 20, 30]);
    let mut send = |bytes: &[u8]| {
        client.write_all(&(bytes.len() as u32).to_le_bytes()).unwrap();
        client.write_all(bytes).unwrap();
    };
    let mut server = server;
    send(&color);
    read_chroma(&mut server).unwrap();
    assert!(output::send_batch(batch([9; 3])));
    assert_eq!(output::status()["active"], "sdk");
    assert_eq!(state().winner().unwrap().1[1], [10, 20, 30]);
    send(&[5]);
    read_chroma(&mut server).unwrap();
    assert_eq!(state().winner().unwrap().1[1], [9; 3]);
    assert_eq!(output::status()["studioFrames"], 2);
    unsafe { power(std::ptr::null(), 4, std::ptr::null()) };
    assert!(!output::send_batch(batch([2; 3])));
    unsafe { power(std::ptr::null(), 18, std::ptr::null()) };
    assert!(output::send_batch(batch([3; 3])));
    let lease = outputs::UsbLease::acquire().unwrap();
    let opening = thread::spawn(move || {
        while !state().stopping {
            thread::yield_now();
        }
        assert!(outputs::UsbLease::acquire().is_none());
        wait(30);
        drop(lease);
    });
    output::stop();
    assert_eq!(state().usb_workers, 0);
    opening.join().unwrap();
    unsafe { power(std::ptr::null(), 18, std::ptr::null()) };
    assert!(!output::send_batch(batch([4; 3])));
    assert!(output::status()["active"].is_null());
    *state() = State::default();
    output::configure(&json!({}));
}

#[test]
fn v2_named_pipe_frames_are_independent() {
    let name = format!("RgbHub-test-v2-{}", std::process::id());
    let server = pipe(&name, false).unwrap();
    let mut client = std::fs::OpenOptions::new()
        .write(true)
        .open(format!(r"\\.\pipe\{name}"))
        .unwrap();
    connect(&server).unwrap();
    let mut input = io::BufReader::new(server);
    for n in [104, 512, 87, 105] {
        let frame = DeviceFrame {
            device: 5,
            revision: 8,
            colors: vec![[1, 2, 3]; n],
            probe: Some(n - 1),
        };
        let batch = Batch {
            legacy: [[0; 3]; 87],
            devices: vec![frame],
        };
        batch.write_to(&mut client).unwrap();
        assert_eq!(Batch::read_from(&mut input).unwrap(), batch);
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn pipe(name: &str, msg: bool) -> io::Result<File> {
    let mut sd = null_mut();
    unsafe {
        if name == "RgbHubChromaBroker"
            && ConvertStringSecurityDescriptorToSecurityDescriptorW(
                wide("D:P(A;;GA;;;OW)(A;;GA;;;SY)(A;;GRGW;;;S-1-5-19)").as_ptr(),
                1,
                &mut sd,
                null_mut(),
            ) == 0
        {
            return Err(io::Error::last_os_error());
        }
        let sa = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: sd,
            bInheritHandle: 0,
        };
        let h = CreateNamedPipeW(
            wide(&format!(r"\\.\pipe\{name}")).as_ptr(),
            0x80003,
            if msg { 14 } else { 8 },
            1,
            65536,
            65536,
            0,
            &sa,
        );
        let err = io::Error::last_os_error();
        if !sd.is_null() {
            LocalFree(sd);
        }
        if h == INVALID_HANDLE_VALUE {
            return Err(err);
        }
        Ok(File::from_raw_handle(h))
    }
}
fn connect(f: &File) -> io::Result<()> {
    unsafe {
        if ConnectNamedPipe(f.as_raw_handle(), null_mut()) == 0 && GetLastError() != 535 {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(())
}
fn packet(f: &mut File) -> io::Result<Vec<u8>> {
    let mut b = [0; 4];
    f.read_exact(&mut b)?;
    let n = word(&b) as usize;
    if !(1..=65536).contains(&n) {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut b = vec![0; n];
    f.read_exact(&mut b)?;
    Ok(b)
}
fn broker(b: &[u8]) -> Option<Grid> {
    if b.len() < 15 || b[..2] != [3, 1] {
        return None;
    }
    let n = word(&b[7..]) as usize;
    if !matches!(n, 1 | 132 | 192) || b.len() != 15 + 4 * n * (1 + (b[2] == 3) as usize) {
        return None;
    }
    let mut g = BLACK;
    for (i, c) in g.iter_mut().enumerate() {
        let j = match b[2] {
            0 => return Some(BLACK),
            1 => 0,
            2 | 3 if n == 132 => i,
            4 if n == 192 => 25 + i / 22 * 24 + i % 22,
            _ => return None,
        };
        let mut v = word(&b[11 + 4 * j..]);
        if b[2] == 3 {
            let k = word(&b[15 + 4 * (n + i)..]);
            if k & 0x1000000 != 0 {
                v = k
            }
        }
        *c = rgb(v)
    }
    Some(g)
}
fn read_chroma(f: &mut File) -> io::Result<()> {
    let b = packet(f)?;
    if b == [5] || b == [4, 1] {
        state().set("sdk", None)
    } else if let Some(g) = broker(&b) {
        state().set("sdk", Some(g))
    }
    Ok(())
}
fn listen(id: &str, name: &str) -> io::Result<()> {
    if id == "icue" {
        return corsair();
    }
    let mut f = pipe(name, id == "logitech")?;
    connect(&f)?;
    match id {
        "sdk" => {
            state().broker = true;
            loop {
                read_chroma(&mut f)?;
            }
        }
        "logitech" => logitech(f),
        _ => loop {
            let mut g = BLACK;
            f.read_exact(g.as_flattened_mut())?;
            state().set(id, Some(g))
        },
    }
}
pub fn start() {
    let lgs = format!("LGS_LED_SDK-{:08x}", unsafe {
        WTSGetActiveConsoleSessionId()
    });
    for (id, name) in [
        // External rgb-hub CLI only. Studio submits native batches directly.
        ("cli", "RgbHubEffects-v1"),
        ("msi", "RgbHubMsi-v1"),
        ("aura", "RgbHubAura-v1"),
        ("sdk", "RgbHubChromaBroker"),
        ("logitech", &lgs),
        ("icue", ""),
    ] {
        let name = name.to_owned();
        thread::spawn(move || loop {
            let _ = listen(id, &name);
            {
                let mut s = state();
                s.set(id, None);
                s.names.remove(id);
                if id == "sdk" {
                    s.broker = false
                }
            }
            wait(50)
        });
    }
}
fn logitech(mut f: File) -> io::Result<()> {
    let mut b = vec![0; 65536];
    let mut g = None;
    let mut saved = None;
    let mut keys = HashMap::new();
    let mut exclude = Vec::new();
    let mut target = 7;
    loop {
        let n = f.read(&mut b)?;
        if n == 0 {
            return Ok(());
        }
        let mut buf = &b[..n];
        while buf.len() >= 8 {
            let size = word(buf) as usize;
            if !(8..=buf.len()).contains(&size) {
                return Ok(());
            }
            let op = word(&buf[4..]);
            let d = &buf[8..size];
            buf = &buf[size..];
            let args: Vec<_> = d.chunks_exact(4).map(|p| word(p) as usize).collect();
            let color = |k: usize| {
                std::array::from_fn(|i| {
                    (((args[k + i] as i32).clamp(0, 100) * 255 + 50) / 100) as u8
                })
            };
            match op {
                2049 => {
                    let text = String::from_utf16_lossy(
                        &d.chunks_exact(2)
                            .map(|v| u16::from_le_bytes([v[0], v[1]]))
                            .take_while(|v| *v != 0)
                            .collect::<Vec<_>>(),
                    );
                    state().names.insert(
                        "logitech".into(),
                        text.rsplit('\\')
                            .next()
                            .unwrap_or("")
                            .chars()
                            .take(100)
                            .collect(),
                    );
                }
                2051 if args.len() == 1 => target = args[0],
                2052 => saved = g,
                2053 => g = saved,
                2067 if args.len() == 505 => exclude = args[..args[504].min(504)].to_vec(),
                2064 if d.len() == 504 && target & 4 != 0 => {
                    for (i, c) in CELLS.iter().enumerate() {
                        if !exclude.contains(&SCANS[i]) {
                            let j = BITMAP[i] * 4;
                            g.get_or_insert(BLACK)[*c] = [d[j + 2], d[j + 1], d[j]]
                        }
                    }
                }
                2050 if args.len() == 3 && target & 6 != 0 => {
                    for c in CELLS {
                        g.get_or_insert(BLACK)[c] = color(0)
                    }
                }
                2080 if args.len() == 5 && args[0] == 0 && target & 2 != 0 => {
                    for (i, c) in CELLS.iter().enumerate() {
                        if BITMAP[i] % 21 * 5 / 17 == args[1] {
                            g.get_or_insert(BLACK)[*c] = color(2)
                        }
                    }
                }
                2054 | 2055 | 2057 | 2065 | 2066 if !args.is_empty() && target & 4 != 0 => {
                    let mut code = args[0];
                    if op == 2054 && (128..256).contains(&code) {
                        code += 128
                    }
                    if let Some(i) = (if op == 2055 { HID } else { SCANS })
                        .iter()
                        .position(|v| *v == code)
                    {
                        let c = CELLS[i];
                        match op {
                            2065 => {
                                keys.insert(c, g.unwrap_or(BLACK)[c]);
                            }
                            2066 => {
                                if let Some(&v) = keys.get(&c) {
                                    g.get_or_insert(BLACK)[c] = v
                                }
                            }
                            _ if args.len() == 4 => g.get_or_insert(BLACK)[c] = color(1),
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }
        state().set("logitech", g)
    }
}
fn send(f: &mut File, text: &str) -> io::Result<()> {
    let mut b = ((text.len() + 1) as u32).to_le_bytes().to_vec();
    b.extend(text.as_bytes());
    b.push(0);
    f.write_all(&b)
}
fn corsair() -> io::Result<()> {
    let prefix = r"CorsairUtilityEngine\";
    let entry = format!("{prefix}{{4A48E328-2134-4D19-B31F-764ADEFB844C}}");
    let mut input = pipe(&(entry.clone() + "_in"), false)?;
    let mut output = pipe(&(entry + "_out"), false)?;
    connect(&input)?;
    connect(&output)?;
    if !packet(&mut input)?.starts_with(b":pid:") {
        return Ok(());
    }
    let path = format!("{prefix}{}", super::rest::uuid());
    let mut reader = pipe(&(path.clone() + "_in"), false)?;
    let mut writer = pipe(&(path.clone() + "_out"), false)?;
    let callback = pipe(&(path.clone() + "_callback"), false)?;
    send(&mut output, &format!(r"\\.\pipe\{path}"))?;
    connect(&writer)?;
    connect(&reader)?;
    connect(&callback)?;
    drop((input, output));
    let start = Instant::now();
    let mut next = 0.;
    let mut flash = -1.;
    let mut active = false;
    let mut states = std::collections::BTreeMap::new();
    loop {
        let now = start.elapsed().as_secs_f64();
        if active && now >= next {
            next = now + 0.05;
            let white = (1. - (now - flash) * 3.).max(0.);
            let phase = states
                .values()
                .map(|s: &String| s.bytes().map(u64::from).sum::<u64>())
                .sum::<u64>() as f64
                * 0.1;
            state().set(
                "icue",
                Some(std::array::from_fn(|i| {
                    let x = i % 22;
                    let m = 0.64 + 0.36 * (now * 3. + phase - x as f64 * 0.45).cos();
                    (if x < 11 {
                        [245, 24, 55]
                    } else {
                        [18, 115, 255]
                    })
                    .map(|v| (v as f64 * m * (1. - white) + 255. * white) as u8)
                })),
            )
        }
        let mut n = 0;
        if unsafe {
            PeekNamedPipe(
                reader.as_raw_handle(),
                null_mut(),
                0,
                null_mut(),
                &mut n,
                null_mut(),
            )
        } == 0
        {
            return Ok(());
        }
        if n < 4 {
            wait(10);
            continue;
        }
        let mut b = packet(&mut reader)?;
        if b.last() == Some(&0) {
            b.pop();
        }
        let v: Value = serde_json::from_slice(&b)?;
        let method = v["method"].as_str().unwrap_or("");
        send(
            &mut writer,
            if method.ends_with("ProtocolHandshake") {
                r#"{"errorCode":0,"result":true,"serverVersion":"3.0.298","serverProtocolVersion":1,"breakingChanges":false}"#
            } else {
                r#"{"errorCode":0,"result":true}"#
            },
        )?;
        let p = &v["params"];
        let name = p["name"].as_str().unwrap_or("");
        let key = p["key"].as_str().unwrap_or(name);
        match method.trim_start_matches("CgSdk") {
            "SetGame" => {
                state()
                    .names
                    .insert("icue".into(), name.chars().take(80).collect());
            }
            "RequestControl" => active = true,
            "ReleaseControl" => {
                active = false;
                states.clear();
                flash = -1.;
                state().set("icue", None)
            }
            "SetState" | "SetStateWithKey" if states.len() < 512 => {
                states.insert(key.to_owned(), name.to_owned());
            }
            "ClearState" | "ClearStateWithKey" => {
                states.remove(key);
            }
            "ClearAllStates" => states.clear(),
            "SetEvent" | "SetEventWithKey" => flash = now,
            "ClearAllEvents" => flash = -1.,
            _ => {}
        }
    }
}

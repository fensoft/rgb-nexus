use super::*;
use std::io::BufRead;
use std::net::{IpAddr, SocketAddr, TcpStream, UdpSocket};
use tungstenite::{stream::MaybeTlsStream, Message, WebSocket};
#[path = "mqtt.rs"]
mod mqtt;
pub(super) const IDS: &[&str] = &[
    "wled", "artnet", "sacn", "adalight", "hue", "nano", "govee", "lifx", "yeelight", "ha", "mqtt",
];
pub(super) fn missing(id: &str, cfg: &Value) -> Option<&'static str> {
    let blank = |key: &str| cfg[key].as_str().is_none_or(|v| v.trim().is_empty());
    match id {
        "mqtt" => mqtt::validate(cfg).err(),
        "adalight" => blank("port").then_some("Select a serial port"),
        _ if blank("host") => Some("Set the host or IP address"),
        _ if id != "ha" && cfg["host"].as_str()?.parse::<std::net::Ipv4Addr>().is_err() => {
            Some("Enter a valid IPv4 address")
        }
        "ha" | "hue" | "nano" if blank("token") => Some("Enter an access token"),
        "ha" if blank("entity") => Some("Set a light entity"),
        "nano"
            if cfg["panels"]
                .as_array()
                .is_none_or(|a| a.is_empty() || a.len() > 150) =>
        {
            Some("Set 1 to 150 panel IDs")
        }
        _ => None,
    }
}

#[test]
fn startup_notes() {
    for &id in IDS {
        assert!(missing(id, &Value::Null).is_some());
    }
    assert_eq!(missing("adalight", &json!({"port":"COM3"})), None);
    assert_eq!(missing("wled", &json!({"host":"127.0.0.1"})), None);
    assert!(missing("wled", &json!({"host":"bad"})).is_some());
    assert!(missing("ha", &json!({"host":"home.local"})).is_some());
    assert!(missing("nano", &json!({"host":"127.0.0.1","token":"t"})).is_some());
}
fn required<'a>(cfg: &'a Value, k: &str) -> Result<&'a str> {
    cfg[k]
        .as_str()
        .filter(|v| !v.is_empty())
        .ok_or_else(|| format!("Set {k} using the gear button").into())
}
fn put(b: &mut [u8], i: usize, n: usize) {
    b[i..i + 2].copy_from_slice(&(n as u16).to_be_bytes())
}
fn dmx(art: bool, u: u16, seq: u8, data: &[u8]) -> Vec<u8> {
    if art {
        let n = data.len().next_multiple_of(2);
        let mut b = vec![0; 18 + n];
        b[..12].copy_from_slice(b"Art-Net\0\0P\0\x0e");
        b[12] = seq;
        b[14..16].copy_from_slice(&u.to_le_bytes());
        put(&mut b, 16, n);
        b[18..18 + data.len()].copy_from_slice(data);
        return b;
    }
    let n = 126 + data.len();
    let mut b = vec![0; n];
    b[1] = 16;
    b[4..16].copy_from_slice(b"ASC-E1.17\0\0\0");
    for i in [16, 38, 115] {
        put(&mut b, i, 0x7000 + n - i)
    }
    b[21] = 4;
    b[22..38].copy_from_slice(b"RGBHub-Rust-0001");
    b[43] = 2;
    b[44..53].copy_from_slice(b"RGB Nexus");
    b[108] = 100;
    b[111] = seq;
    put(&mut b, 113, u as usize);
    b[117] = 2;
    b[118] = 161;
    b[122] = 1;
    put(&mut b, 123, data.len() + 1);
    b[126..].copy_from_slice(data);
    b
}
fn ada(px: &[Color]) -> Vec<u8> {
    let [a, b] = ((px.len() - 1) as u16).to_be_bytes();
    let mut out = vec![65, 100, 97, a, b, a ^ b ^ 85];
    out.extend_from_slice(px.as_flattened());
    out
}
fn lifx(c: Color, seq: u8) -> Vec<u8> {
    let mut b = vec![0; 49];
    b[0] = 49;
    b[2] = 0;
    b[3] = 0x34;
    b[4..8].copy_from_slice(b"RGBH");
    b[23] = seq;
    b[32] = 102;
    let [h, s, v] = hsv(c);
    for (i, n) in [h as u16 * 257, s as u16 * 257, v as u16 * 257, 3500]
        .into_iter()
        .enumerate()
    {
        b[37 + i * 2..39 + i * 2].copy_from_slice(&n.to_le_bytes())
    }
    b
}
fn packets(id: &str, cfg: &Value, g: &Grid, seq: u8) -> Result<Vec<(u16, Vec<u8>)>> {
    output_packets(id, cfg, g, seq, None)
}
fn output_packets(
    id: &str,
    cfg: &Value,
    g: &Grid,
    seq: u8,
    native: Option<&[Color]>,
) -> Result<Vec<(u16, Vec<u8>)>> {
    let pixels = |grid: &Grid, settings: &Value, max| {
        native.map_or_else(|| super::pixels(grid, settings, max), |px| px.to_vec())
    };
    let mut out = vec![];
    let c = zone(g, 0, 1);
    match id{
 "artnet"|"sacn"=>{let art=id=="artnet";let u=cfg["universe"].as_u64().unwrap_or(1);
 let px=pixels(g,cfg,4096);for(i,chunk)in px.chunks(170).enumerate(){
 let universe=u.checked_add(i as u64).ok_or("universe overflow")?;
 if !(if art{0..=32767}else{1..=63999}).contains(&universe){return Err("invalid universe".into())}
 out.push((if art{6454}else{5568},dmx(art,universe as u16,seq,chunk.as_flattened()))) }}
 "wled" if cfg["protocol"]=="drgb"=>{let mut b=vec![2,2];b.extend_from_slice(pixels(g,cfg,490).as_flattened());out.push((21324,b))}
 "wled"=>{let px=pixels(g,cfg,4096);for (i,chunk) in px.chunks(480).enumerate(){
 let last=i*480+chunk.len()==px.len();let mut b=vec![64+last as u8,0,1,1];b.extend_from_slice(&((i*1440) as u32).to_be_bytes());b.extend_from_slice(&((chunk.len()*3) as u16).to_be_bytes());b.extend_from_slice(chunk.as_flattened());out.push((4048,b))}}
 "nano"=>{let ids=cfg["panels"].as_array().filter(|a|!a.is_empty()&&a.len()<=150).ok_or("Set panel IDs")?;
 let mut b=(ids.len() as u16).to_be_bytes().to_vec();
 let px=pixels(g,&json!({"leds":ids.len()}),150);
 for (panel,color) in ids.iter().zip(px){let key=u16::try_from(panel.as_u64().ok_or("panel ID")?)?;b.extend_from_slice(&key.to_be_bytes());b.extend_from_slice(&color);b.extend_from_slice(&[0,0,1]);}out.push((60222,b))}
 "lifx"=>out.push((56700,lifx(c,seq))),
 "govee"=>out.push((4003,json!({"msg":{"cmd":"colorwc","data":{"color":{"r":c[0],"g":c[1],"b":c[2]},"colorTemInKelvin":0}}}).to_string().into_bytes())),
 _=>return Err("unsupported transport".into())
 }
    Ok(out)
}
type Ws = WebSocket<MaybeTlsStream<TcpStream>>;
fn reply(ws: &mut Ws) -> Result<Value> {
    loop {
        match ws.read()? {
            Message::Text(s) => return Ok(serde_json::from_str(&s)?),
            Message::Ping(_) => ws.flush()?,
            _ => return Err("unexpected WebSocket message".into()),
        }
    }
}
fn tcp(addr: SocketAddr) -> Result<TcpStream> {
    let timeout = Duration::from_secs(3);
    let s = TcpStream::connect_timeout(&addr, timeout)?;
    s.set_read_timeout(Some(timeout))?;
    s.set_write_timeout(Some(timeout))?;
    Ok(s)
}
fn http(url: &str, data: Value) -> Result<()> {
    let r = ureq::AgentBuilder::new()
        .redirects(0)
        .timeout(Duration::from_secs(3))
        .build()
        .put(url)
        .set("Content-Type", "application/json")
        .send_string(&data.to_string())
        .map_err(|_| "Bridge HTTP request failed")?;
    if !(200..300).contains(&r.status()) || r.into_string()?.contains("\"error\"") {
        return Err("Bridge rejected request".into());
    }
    Ok(())
}
type Sender = Box<dyn FnMut(&Grid, u8, Option<&[Color]>) -> Result<()>>;
fn open(id: &str, cfg: &Value) -> Result<Sender> {
    if id == "adalight" {
        let path = required(cfg, "port")?;
        #[cfg(windows)]
        if !path
            .strip_prefix("COM")
            .is_some_and(|s| s.parse::<u16>().is_ok())
        {
            return Err("Expected COM port".into());
        }
        #[cfg(target_os = "macos")]
        if !path.starts_with("/dev/cu.") || path[5..].contains('/') {
            return Err("Expected /dev/cu.*".into());
        }
        let mut port = serialport::new(path, cfg["baud"].as_u64().unwrap_or(115200).try_into()?)
            .timeout(Duration::from_millis(500))
            .open()?;
        let c = cfg.clone();
        return Ok(Box::new(move |g, _, native| {
            let data = native.map_or_else(|| ada(&pixels(g, &c, 4096)), ada);
            Ok(port.write_all(&data)?)
        }));
    }
    let host = required(cfg, "host")?;
    if !host
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b))
    {
        return Err("Use a hostname or IPv4 address".into());
    }
    if id == "ha" {
        use std::net::ToSocketAddrs;
        let port = u16::try_from(cfg["port"].as_u64().unwrap_or(8123))?;
        let addr = (host, port).to_socket_addrs()?.next().ok_or("HA address")?;
        let scheme = if cfg["tls"] == true { "wss" } else { "ws" };
        let url = format!("{scheme}://{host}:{port}/api/websocket");
        let mut ws = tungstenite::client_tls(url.as_str(), tcp(addr)?)?.0;
        let entity = required(cfg, "entity")?.to_owned();
        if !entity.starts_with("light.") {
            return Err("Expected light entity".into());
        }
        if reply(&mut ws)?["type"] != "auth_required" {
            return Err("HA handshake".into());
        }
        ws.send(Message::Text(
            json!({"type":"auth","access_token":required(cfg,"token")?})
                .to_string()
                .into(),
        ))?;
        if reply(&mut ws)?["type"] != "auth_ok" {
            return Err("HA authentication rejected".into());
        }
        let mut n = 0u64;
        return Ok(Box::new(move |g, _, _| {
            n += 1;
            ws.send(Message::Text(json!({"id":n,"type":"call_service","domain":"light","service":"turn_on","service_data":{"entity_id":entity,"rgb_color":zone(g,0,1)}}).to_string().into()))?;
            if reply(&mut ws)?["success"] != true {
                return Err("HA light call failed".into());
            }
            Ok(())
        }));
    }
    let ip: IpAddr = host.parse()?;
    if id == "yeelight" {
        let mut socket = io::BufReader::new(tcp((ip, 55443).into())?);
        return Ok(Box::new(move |g, seq, _| {
            let [r, g, b] = zone(g, 0, 1);
            let rgb = u32::from_be_bytes([0, r, g, b]);
            let cmd = if rgb == 0 {
                json!({"id":seq,"method":"set_power","params":["off","sudden",0]})
            } else {
                json!({"id":seq,"method":"set_scene","params":["color",rgb,100]})
            };
            write!(socket.get_mut(), "{}\r\n", cmd)?;
            for _ in 0..10 {
                let mut line = String::new();
                socket.by_ref().take(8192).read_line(&mut line)?;
                let v: Value = serde_json::from_str(&line)?;
                if v["id"] == seq {
                    if v.get("error").is_some() {
                        return Err("Yeelight rejected request".into());
                    }
                    return Ok(());
                }
            }
            Err("Missing Yeelight reply".into())
        }));
    }
    if id == "hue" {
        let url = format!(
            "http://{ip}/api/{}/lights/{}/state",
            required(cfg, "token")?,
            cfg["light"].as_u64().unwrap_or(1)
        );
        return Ok(Box::new(move |g, _, _| {
            let [h, s, v] = hsv(zone(g, 0, 1));
            http(
                &url,
                json!({"on":v!=0,"hue":h as u16*257,"sat":s.min(254),"bri":v.clamp(1,254),"transitiontime":1}),
            )
        }));
    }
    if id == "nano" {
        packets(id, cfg, &BLACK, 1)?;
        http(
            &format!(
                "http://{ip}:16021/api/v1/{}/effects",
                required(cfg, "token")?
            ),
            json!({"write":{"command":"display","animType":"extControl","extControlVersion":"v2"}}),
        )?;
    }
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    let cfg = cfg.clone();
    let kind = id.to_owned();
    Ok(Box::new(move |g, seq, native| {
        for (port, b) in output_packets(&kind, &cfg, g, seq, native)? {
            socket.send_to(&b, (ip, port))?;
        }
        Ok(())
    }))
}
pub(super) fn stream(id: &'static str, cfg: &Value, quit: &AtomicBool) -> Result<()> {
    if id == "mqtt" {
        return mqtt::stream(cfg, quit);
    }
    let mut send = open(id, cfg)?;
    register((id, 0), None, 1, None);
    {
        let mut s = state();
        s.diagnostics.open((id, 0));
        s.errors.remove(id);
        s.output_notes.insert(id, "Ready");
    }
    let mut seq = 1u8;
    let mut previous = None;
    let limit = match id {
        "yeelight" => 1100,
        "ha" | "hue" => 500,
        "govee" => 250,
        _ => 10,
    };
    while !quit.load(Ordering::Relaxed) {
        let delay = interval(id).max(limit);
        let (sample, native) = {
            let mut s = state();
            (s.read_frame((id, 0)), s.canvas_colors((id, 0)).0)
        };
        if let Some((g, stamp)) = sample {
            let frame = native
                .as_ref()
                .map_or_else(|| mapped(id, &g), |v| [v[0]; 132]);
            if matches!(id, "ha" | "hue" | "govee" | "lifx" | "yeelight") {
                let c = zone(&frame, 0, 1);
                if previous == Some(c) {
                    wait(delay.max(16));
                    continue;
                }
                previous = Some(c);
            }
            send(&frame, seq, native.as_deref())?;
            let now = Instant::now();
            seq = seq.wrapping_add(1).max(1);
            let mut s = state();
            s.output_notes.remove(id);
            s.outputs.insert(id, 1);
            s.errors.remove(id);
            s.written((id, 0), stamp, now);
        }
        wait(delay.max(16))
    }
    Ok(())
}
#[test]
fn wire() {
    let g = [[1, 2, 3]; 132];
    let c = json!({"leds":481,"universe":1,"panels":[42]});
    let p = packets("wled", &c, &g, 1).unwrap();
    assert_eq!(p.len(), 2);
    assert_eq!(&p[1].1[..10], &[65, 0, 1, 1, 0, 0, 5, 160, 0, 3]);
    assert_eq!(packets("artnet", &c, &g, 1).unwrap()[1].1[14], 2);
    assert_eq!(packets("sacn", &c, &g, 1).unwrap()[0].1.len(), 636);
    assert_eq!(&ada(&[[1, 2, 3]]), b"Ada\0\0U\x01\x02\x03");
    assert_eq!(packets("nano", &c, &g, 1).unwrap()[0].1.len(), 10);
    assert_eq!(lifx([255, 0, 0], 1).len(), 49);
}

#[test]
fn websocket_loopback() {
    let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = server.local_addr().unwrap().port();
    let task = thread::spawn(move || {
        let (socket, _) = server.accept().unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let mut ws = tungstenite::accept(socket).unwrap();
        for (msg, key, expected) in [
            (r#"{"type":"auth_required"}"#, "access_token", "test"),
            (r#"{"type":"auth_ok"}"#, "service", "turn_on"),
        ] {
            ws.send(Message::Text(msg.into())).unwrap();
            let v: Value = serde_json::from_str(ws.read().unwrap().to_text().unwrap()).unwrap();
            assert_eq!(v[key], expected);
            if key == "service" {
                assert_eq!(v["service_data"]["rgb_color"], json!([8, 12, 16]));
            }
        }
        ws.send(Message::Text(
            r#"{"type":"result","id":1,"success":true}"#.into(),
        ))
        .unwrap();
    });
    let mut send = open(
        "ha",
        &json!({"host":"127.0.0.1","port":port,"entity":"light.test","token":"test"}),
    )
    .unwrap();
    send(&[[8, 12, 16]; 132], 1, None).unwrap();
    task.join().unwrap();
}
#[test]
fn udp_loopback() {
    let socket = UdpSocket::bind("127.0.0.1:4048").unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    let mut send = open("wled", &json!({"host":"127.0.0.1","leds":2})).unwrap();
    send(&[[1, 2, 3]; 132], 1, None).unwrap();
    let mut b = [0; 32];
    assert_eq!(socket.recv(&mut b).unwrap(), 16);
    assert_eq!(&b[10..16], &[1, 2, 3, 1, 2, 3]);
    send(&BLACK, 2, Some(&[[8, 0, 9], [0, 2, 4]])).unwrap();
    assert_eq!(socket.recv(&mut b).unwrap(), 16);
    assert_eq!(&b[10..16], &[8, 0, 9, 0, 2, 4]);
}

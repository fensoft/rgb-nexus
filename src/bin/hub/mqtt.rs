//! MQTT 3.1.1 publisher: one in-flight QoS 1 command, clean session, no retained commands.
use super::*;
use std::io::{Read, Write};
use std::net::ToSocketAddrs;
use std::time::Instant;

fn field<'a>(cfg: &'a Value, k: &str) -> &'a str {
    cfg[k].as_str().unwrap_or("")
}
pub(super) fn validate(cfg: &Value) -> std::result::Result<(&str, u16), &'static str> {
    let broker = field(cfg, "broker").trim();
    if broker.is_empty() {
        return Err("Set the MQTT broker");
    }
    let (host, port) = match broker.rsplit_once(':') {
        Some((h, p)) => (
            h,
            p.parse::<u16>()
                .ok()
                .filter(|p| *p > 0)
                .ok_or("Invalid broker port")?,
        ),
        None => (broker, if cfg["tls"] == true { 8883 } else { 1883 }),
    };
    let host = host.trim_matches(['[', ']']);
    if rustls::pki_types::ServerName::try_from(host).is_err() {
        return Err("Use a broker hostname or IP");
    }
    let topic = field(cfg, "topic");
    if topic.trim().is_empty() || topic.contains(['#', '+', '\0']) || topic.len() > 65535 {
        return Err("Set a non-wildcard command topic");
    }
    if field(cfg, "username").is_empty() && !field(cfg, "password").is_empty() {
        return Err("Set the MQTT username");
    }
    Ok((host, port))
}
fn string(b: &mut Vec<u8>, s: &str) -> Result<()> {
    b.extend(u16::try_from(s.len())?.to_be_bytes());
    b.extend(s.as_bytes());
    Ok(())
}
trait Transport: Read + Write {}
impl<T: Read + Write> Transport for T {}
fn exchange(s: &mut dyn Transport, kind: u8, b: &[u8], expected: &[u8]) -> Result<()> {
    let mut packet = vec![kind];
    let mut len = b.len();
    loop {
        let digit = (len % 128) as u8;
        len /= 128;
        packet.push(if len > 0 { digit | 128 } else { digit });
        if len == 0 {
            break;
        }
    }
    packet.extend(b);
    s.write_all(&packet)?;
    s.flush()?;
    let mut reply = vec![0; expected.len()];
    s.read_exact(&mut reply)?;
    if reply != expected {
        return Err(match reply.as_slice() {
            [32, 2, _, 4 | 5] => "MQTT: check login and permissions",
            [32, 2, _, _] => "MQTT connection rejected",
            _ => "Unexpected MQTT acknowledgement",
        }
        .into());
    }
    Ok(())
}
fn connect(cfg: &Value) -> Result<Box<dyn Transport>> {
    let (host, port) = validate(cfg)?;
    let addr = (host, port)
        .to_socket_addrs()?
        .find_map(|a| tcp(a).ok())
        .ok_or("Cannot connect to MQTT broker")?;
    let mut s: Box<dyn Transport> = if cfg["tls"] == true {
        let roots =
            rustls::RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        // Keep the same single provider as ureq and tungstenite. Adding a second
        // one would make rustls's implicit provider selection ambiguous.
        #[expect(deprecated, reason = "rustls 0.23 deprecates ring for lack of post-quantum support")]
        let provider = rustls::crypto::ring::default_provider();
        let config = rustls::ClientConfig::builder_with_provider(Arc::new(provider))
            .with_safe_default_protocol_versions()?
            .with_root_certificates(roots)
            .with_no_client_auth();
        let client = rustls::ClientConnection::new(Arc::new(config), host.to_owned().try_into()?)?;
        Box::new(rustls::StreamOwned::new(client, addr))
    } else {
        Box::new(addr)
    };
    let mut b = vec![0, 4, b'M', b'Q', b'T', b'T', 4, 2, 0, 30];
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos() as u64;
    string(&mut b, &format!("rgbhub{nonce:016x}"))?;
    for (key, flag) in [("username", 128), ("password", 64)] {
        let v = field(cfg, key);
        if !v.is_empty() {
            b[7] |= flag;
            string(&mut b, v)?
        }
    }
    exchange(&mut *s, 16, &b, &[32, 2, 0, 0])?;
    Ok(s)
}
fn publish(
    s: &mut dyn Transport,
    topic: &str,
    id: u16,
    [r, g, b]: Color,
    percent: u8,
) -> Result<()> {
    let mut buf = vec![];
    string(&mut buf, topic)?;
    buf.extend(id.to_be_bytes());
    let command = if percent == 0 || r | g | b == 0 {
        json!({"state":"OFF"})
    } else {
        let brightness = (255 * u16::from(percent) + 50) / 100;
        json!({"state":"ON","brightness":brightness,"color":{"r":r,"g":g,"b":b}})
    };
    buf.extend(serde_json::to_vec(&command)?);
    let [hi, lo] = id.to_be_bytes();
    exchange(s, 0x32, &buf, &[64, 2, hi, lo])
}
pub(super) fn stream(cfg: &Value, quit: &AtomicBool, generation: u64) -> Result<()> {
    let mut s = connect(cfg)?;
    register(("mqtt", 0), None, 1, None);
    {
        let mut st = state();
        st.diagnostics.open(("mqtt", 0));
        st.errors.remove("mqtt");
        st.output_notes.insert("mqtt", "Ready");
    }
    let mut previous = None;
    let mut last = Instant::now();
    let mut id = 1u16;
    loop {
        let Some(RemoteFrame {
            frame,
            native,
            percent,
            sleep,
        }) = snapshot(
            &mut state(),
            "mqtt",
            generation,
            quit.load(Ordering::Relaxed),
        )
        else {
            break;
        };
        if let Some((grid, stamp)) = frame {
            if sleep {
                publish(&mut *s, field(cfg, "topic"), id, grid[0], percent)?;
                break;
            }
            let rgb = native.map_or_else(|| zone(&mapped("mqtt", &grid), 0, 1), |v| v[0]);
            if previous != Some((rgb, percent)) {
                publish(&mut *s, field(cfg, "topic"), id, rgb, percent)?;
                id = id.wrapping_add(1).max(1);
                previous = Some((rgb, percent));
                last = Instant::now();
                let mut st = state();
                st.output_notes.remove("mqtt");
                st.outputs.insert("mqtt", 1);
                st.written(("mqtt", 0), stamp, last);
            }
        }
        if last.elapsed() >= Duration::from_secs(15) {
            exchange(&mut *s, 192, &[], &[208, 0])?;
            last = Instant::now();
        }
        wait_frame(interval("mqtt").clamp(100, 1000), generation);
    }
    s.write_all(&[224, 0])?;
    s.flush()?;
    Ok(())
}
#[test]
fn broker_round_trip() -> Result<()> {
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    let cfg = json!({"broker":listener.local_addr()?.to_string(),"username":"tester","password":"secret","topic":"strip/set"});
    let server = std::thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        for (kind, ack) in [
            (16, [32, 2, 0, 0]),
            (50, [64, 2, 0, 1]),
            (50, [64, 2, 0, 2]),
            (50, [64, 2, 0, 3]),
        ] {
            let mut h = [0; 2];
            socket.read_exact(&mut h).unwrap();
            assert_eq!(h[0], kind);
            let mut data = vec![0; h[1] as usize];
            socket.read_exact(&mut data).unwrap();
            if kind == 16 {
                assert_eq!(data[7], 194);
                assert!(data.ends_with(b"\0\x06tester\0\x06secret"))
            } else {
                assert_eq!(&data[2..11], b"strip/set");
                let v: Value = serde_json::from_slice(&data[13..]).unwrap();
                if ack[3] == 1 {
                    assert_eq!(
                        v,
                        json!({"state":"ON","brightness":255,"color":{"r":12,"g":34,"b":56}})
                    )
                } else if ack[3] == 2 {
                    assert_eq!(v, json!({"state":"OFF"}))
                } else {
                    assert_eq!(v["brightness"], 64);
                }
            }
            socket.write_all(&ack).unwrap();
        }
    });
    let mut s = connect(&cfg)?;
    publish(&mut *s, "strip/set", 1, [12, 34, 56], 100)?;
    let mut hub = State::default();
    hub.suspended = true;
    hub.outputs.insert("mqtt", 1);
    let off = snapshot(&mut hub, "mqtt", 0, true).unwrap();
    publish(
        &mut *s,
        "strip/set",
        2,
        off.frame.unwrap().0[0],
        off.percent,
    )?;
    publish(&mut *s, "strip/set", 3, [3, 9, 14], 25)?;
    server.join().unwrap();
    assert!(validate(&json!({"broker":"localhost","topic":"bad/#"})).is_err());
    assert_eq!(
        validate(&json!({"broker":"localhost","topic":"a","tls":true}))?.1,
        8883
    );
    Ok(())
}

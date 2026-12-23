use crate::{decode, grid, packet, Frame, EFFECTS};
use std::{
    fs::{File, OpenOptions},
    io::{self, Read, Write},
    net::UdpSocket,
    time::Duration,
};
pub type Input = Box<dyn FnMut(f32) -> io::Result<Option<Frame>>>;
pub type Output = Box<dyn FnMut(&Frame) -> io::Result<()>>;
pub type SceneOutput = Box<dyn FnMut(crate::scene::Batch) -> io::Result<()>>;

/// Open v2 first. A v1 bridge expects exactly 396 grid bytes, not a handshake.
pub fn scene_output() -> io::Result<(bool, SceneOutput)> {
    negotiate(
        OpenOptions::new()
            .write(true)
            .open(r"\\.\pipe\RgbHubEffects-v2"),
        || open(OUTPUTS, "hub"),
    )
}
fn negotiate(
    file: io::Result<File>,
    legacy: impl FnOnce() -> io::Result<Output>,
) -> io::Result<(bool, SceneOutput)> {
    match file {
        Ok(mut file) => Ok((true, Box::new(move |batch| batch.write_to(&mut file)))),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            let mut legacy = legacy()?;
            Ok((false, Box::new(move |batch| legacy(&batch.legacy))))
        }
        Err(e) => Err(e),
    }
}
#[test]
fn v2_absent_uses_legacy_image_only() {
    let (native, mut send) = negotiate(Err(io::ErrorKind::NotFound.into()), || {
        Ok(Box::new(|frame| {
            assert_eq!(frame, &[[7; 3]; 87]);
            Ok(())
        }))
    })
    .unwrap();
    assert!(!native);
    send(crate::scene::Batch {
        legacy: [[7; 3]; 87],
        devices: vec![crate::scene::DeviceFrame {
            device: 42,
            revision: 8,
            colors: vec![[2; 3]; 104],
            probe: Some(98),
        }],
    })
    .unwrap();
    assert!(
        negotiate(Err(io::ErrorKind::PermissionDenied.into()), || panic!(
            "no fallback on denied access"
        ))
        .is_err()
    );
}
pub struct Plugin<T> {
    pub id: &'static str,
    pub open: fn(&str) -> io::Result<T>,
}
pub fn open<T>(list: &[Plugin<T>], spec: &str) -> io::Result<T> {
    let (id, arg) = spec.split_once(':').unwrap_or((spec, ""));
    let p = list
        .iter()
        .find(|p| p.id == id)
        .ok_or_else(|| io::Error::other(format!("Plugin inconnu : {id}")))?;
    (p.open)(arg)
}

pub const INPUTS: &[Plugin<Input>] = &[
    Plugin {
        id: "effect",
        open: |id| {
            let e = EFFECTS
                .iter()
                .find(|e| e.id == id)
                .ok_or_else(|| io::Error::other("Effet inconnu"))?;
            Ok(Box::new(move |t| Ok(Some(e.render(t)))))
        },
    },
    Plugin {
        id: "demo",
        open: |_| {
            let mut last = None;
            Ok(Box::new(move |t| {
                let i = (t / 6.) as usize % EFFECTS.len();
                if last != Some(i) {
                    println!("{}", EFFECTS[i].id);
                    last = Some(i);
                }
                Ok(Some(EFFECTS[i].render(t % 6.)))
            }))
        },
    },
    Plugin {
        id: "raw",
        open: |path| {
            let mut file = File::open(path)?;
            Ok(Box::new(move |_| {
                let mut f = [[0; 3]; 87];
                if file.read(&mut f[0][..1])? == 0 {
                    return Ok(None);
                }
                file.read_exact(&mut f.as_flattened_mut()[1..])?;
                Ok(Some(f))
            }))
        },
    },
    Plugin {
        id: "wled",
        open: |addr| {
            let socket = UdpSocket::bind(addr)?;
            socket.set_read_timeout(Some(Duration::from_secs(2)))?;
            Ok(Box::new(move |_| {
                let mut b = [0; 65535];
                loop {
                    let n = socket.recv(&mut b)?;
                    if n == 2 && b[..2] == [2, 0] {
                        return Ok(None);
                    }
                    if let Some(f) = decode(&b[..n]) {
                        return Ok(Some(f));
                    }
                }
            }))
        },
    },
];
pub const OUTPUTS: &[Plugin<Output>] = &[
    Plugin {
        id: "hub",
        open: |_| {
            let mut file = OpenOptions::new()
                .write(true)
                .open(r"\\.\pipe\RgbHubEffects-v1")?;
            Ok(Box::new(move |f| file.write_all(grid(f).as_flattened())))
        },
    },
    Plugin {
        id: "raw",
        open: |path| {
            let mut file = File::create_new(path)?;
            Ok(Box::new(move |f| file.write_all(f.as_flattened())))
        },
    },
    Plugin {
        id: "wled",
        open: |addr| {
            let socket = UdpSocket::bind("0.0.0.0:0")?;
            socket.connect(addr)?;
            Ok(Box::new(move |f| socket.send(&packet(f)).map(|_| ())))
        },
    },
    Plugin {
        id: "preview",
        open: |_| {
            print!("\x1b[2J");
            Ok(Box::new(|f| {
                let mut out = io::stdout().lock();
                write!(out, "\x1b[H")?;
                for row in grid(f).chunks(22) {
                    for [r, g, b] in row {
                        write!(out, "\x1b[48;2;{r};{g};{b}m  ")?;
                    }
                    writeln!(out, "\x1b[0m")?;
                }
                out.flush()
            }))
        },
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn udp() {
        let listener = UdpSocket::bind("127.0.0.1:0").unwrap();
        listener
            .set_read_timeout(Some(Duration::from_secs(1)))
            .unwrap();
        let mut send = open(OUTPUTS, &format!("wled:{}", listener.local_addr().unwrap())).unwrap();
        let frame = EFFECTS[2].render(0.7);
        send(&frame).unwrap();
        let mut b = [0; 300];
        let n = listener.recv(&mut b).unwrap();
        assert_eq!(n, 263);
        assert_eq!(&b[..2], &[2, 2]);
        assert_eq!(&b[2..n], frame.as_flattened());
    }
    #[test]
    fn input() {
        assert!(open(INPUTS, "effect:missing").is_err());
        for e in EFFECTS {
            let mut source = open(INPUTS, &format!("effect:{}", e.id)).unwrap();
            assert_eq!(source(2.).unwrap(), Some(e.render(2.)));
        }
    }
}

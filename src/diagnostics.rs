//! Bounded session metrics. No wall-clock synchronization or HID paths on the wire.
use serde_json::{json, Value};
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

#[derive(Default)]
pub struct Meter {
    events: VecDeque<Instant>,
    times: VecDeque<u64>,
}

impl Meter {
    pub fn record(&mut self, now: Instant, latency: Option<Duration>) {
        // At most 200 Hz per worker; keep enough events for two seconds.
        if self.events.len() == 512 {
            self.events.pop_front();
        }
        self.events.push_back(now);
        if let Some(t) = latency {
            if self.times.len() == 128 {
                self.times.pop_front();
            }
            self.times.push_back(t.as_micros() as u64);
        }
    }

    pub fn fps(&self, now: Instant) -> f64 {
        let old = self
            .events
            .partition_point(|&t| now.saturating_duration_since(t) >= Duration::from_secs(2));
        (self.events.len() - old) as f64 / 2.
    }

    /// Nearest-rank p50 and p95 in microseconds. Only called for snapshots.
    pub fn percentiles(&self) -> Option<(u64, u64)> {
        let n = self.times.len();
        if n == 0 {
            return None;
        }
        let mut values = [0; 128];
        for (dst, src) in values.iter_mut().zip(&self.times) {
            *dst = *src;
        }
        values[..n].sort_unstable();
        Some((
            values[n.div_ceil(2) - 1],
            values[(95 * n).div_ceil(100) - 1],
        ))
    }
}

// The second field distinguishes HID paths locally. Network outputs have one destination.
pub type Key = (&'static str, u64);
#[derive(Default)]
struct Entry {
    key: Key,
    number: u64,
    meter: Meter,
    last_seen: Option<u64>,
    opened: Option<Instant>,
    last_write: Option<Instant>,
    online: bool,
    opens: u64,
    writes: u64,
    errors: u64,
    replaced: u64,
}

#[derive(Default)]
pub struct Outputs {
    entries: Vec<Entry>,
    serial: u64,
}

impl Outputs {
    fn entry(&mut self, key: Key) -> Option<&mut Entry> {
        if let Some(i) = self.entries.iter().position(|v| v.key == key) {
            return self.entries.get_mut(i);
        }
        // Keep history across hotplug without unbounded growth or evicting live devices.
        if self.entries.len() >= 64 {
            let i = self.entries.iter().position(|v| !v.online)?;
            self.entries.remove(i);
        }
        self.serial += 1;
        self.entries.push(Entry {
            key,
            number: self.serial,
            ..Default::default()
        });
        self.entries.last_mut()
    }

    pub fn open(&mut self, key: Key) {
        if let Some(v) = self.entry(key) {
            v.online = true;
            v.opened = Some(Instant::now());
            v.opens += 1;
            v.last_seen = None;
            v.meter = Meter::default();
        }
    }

    pub fn close(&mut self, key: Key, failed: bool) {
        if let Some(v) = self.entry(key) {
            v.online = false;
            v.errors += u64::from(failed);
        }
    }

    /// Count skipped changes at consumption time, even if mapping suppresses the write.
    pub fn observe(&mut self, key: Key, seq: u64, received: Instant) -> Option<Instant> {
        let v = self.entry(key)?;
        if let Some(prev) = v.last_seen.replace(seq) {
            if prev == seq {
                return None;
            }
            v.replaced += seq.saturating_sub(prev).saturating_sub(1);
        }
        // A newly opened output may replay a solid color set hours earlier.
        v.opened
            .filter(|&opened| received >= opened)
            .map(|_| received)
    }

    pub fn written(&mut self, key: Key, received: Option<Instant>, now: Instant) {
        if let Some(v) = self.entry(key) {
            v.last_write = Some(now);
            v.writes += 1;
            v.meter
                .record(now, received.map(|t| now.saturating_duration_since(t)));
        }
    }

    pub fn snapshot(&self, now: Instant) -> Value {
        Value::Array(self.entries.iter().map(|v| {
            let latency = v.meter.percentiles();
            json!({
                "id": v.key.0, "instance":v.number, "online":v.online,
                "fps":if v.online { v.meter.fps(now) } else { 0. },
                "p50Us":latency.map(|p|p.0), "p95Us":latency.map(|p|p.1),
                "ageMs":v.last_write.map(|t|now.saturating_duration_since(t).as_millis() as u64),
                "errors":v.errors, "reconnects":v.opens.saturating_sub(1), "replaced":v.replaced,
                "writes":v.writes
            })
        }).collect())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stale_frame_before_open_is_not_a_latency_sample() {
        let mut book = Outputs::default();
        let key = ("lamp", 9);
        let now = Instant::now();
        book.open(key);
        let stamp = book.observe(key, 1, now - Duration::from_secs(60));
        book.written(key, stamp, Instant::now());
        assert!(book.snapshot(Instant::now())[0]["p95Us"].is_null());
    }
    #[test]
    fn history_never_evicts_online_devices() {
        let mut book = Outputs::default();
        book.open(("lamp", 0));
        for i in 1..1000 {
            book.open(("lamp", i));
            book.close(("lamp", i), true);
        }
        let rows = book.snapshot(Instant::now());
        assert_eq!(rows.as_array().unwrap().len(), 64);
        assert_eq!(rows[0]["online"], true);
        assert_eq!(rows[63]["instance"], 1000);
    }

    #[test]
    fn bounded_and_idle() {
        let start = Instant::now();
        let mut meter = Meter::default();
        for n in 1..=2000 {
            meter.record(
                start + Duration::from_millis(n * 10),
                Some(Duration::from_micros(n)),
            );
        }
        let now = start + Duration::from_secs(20);
        assert_eq!(meter.fps(now), 100.);
        assert_eq!(meter.fps(now + Duration::from_secs(3)), 0.);
        assert_eq!(meter.percentiles(), Some((1936, 1994)));
        assert_eq!(meter.times.len(), 128);
        assert!(meter.events.len() <= 512);
    }
    #[test]
    fn slow_device_then_disconnect_and_reconnect() {
        let mut book = Outputs::default();
        let key = ("lamp", 4);
        book.open(key);
        book.open(("lamp", 5));
        let start = Instant::now();
        let a = book.observe(key, 1, start);
        book.written(key, a, start + Duration::from_millis(40));
        let b = book.observe(key, 4, start + Duration::from_millis(45));
        book.written(key, b, start + Duration::from_millis(95));
        let repeat = book.observe(key, 4, start);
        book.written(key, repeat, start + Duration::from_secs(1));
        book.close(key, true);
        let rows = book.snapshot(start + Duration::from_secs(2));
        assert_eq!(rows[0]["replaced"], 2);
        assert_eq!(rows[0]["p95Us"], 50000);
        assert_eq!(rows[0]["ageMs"], 1000);
        assert_eq!(rows[0]["errors"], 1);
        assert_eq!(rows[0]["online"], false);
        assert_eq!(rows[1]["online"], true);
        assert!(rows[1]["ageMs"].is_null());
        book.open(key);
        book.observe(key, 500, start);
        let rows = book.snapshot(start + Duration::from_secs(3));
        assert_eq!(rows[0]["reconnects"], 1);
        assert_eq!(rows[0]["replaced"], 2);
        assert_eq!(rows[0]["fps"], 0.);
    }
}

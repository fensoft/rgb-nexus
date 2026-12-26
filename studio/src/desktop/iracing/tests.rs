use super::*;

fn put(data: &mut [u8], at: usize, word: u32) {
    data[at..at + 4].copy_from_slice(&word.to_le_bytes());
}

// Deliberately use a nonzero current slot, odd byte offsets, and variables
// in a different order than their position in the telemetry row.
fn fixture() -> Vec<u8> {
    let mut data = vec![0; 2200];
    for (i, n) in [
        (0, 2),
        (4, 1),
        (12, 42),
        (16, 512),
        (20, 112),
        (24, 6),
        (28, 640),
        (32, 2),
        (36, 24),
        (40, 120),
        (44, 1),
        (48, 119),
        (52, 2000),
        (56, 119),
        (64, 120),
        (68, 2100),
        (72, 120),
    ] {
        put(&mut data, i, n);
    }
    for (index, (name, offset)) in [
        ("RPM", 1),
        ("IsOnTrack", 0),
        ("PlayerCarSLBlinkRPM", 17),
        ("PlayerCarSLLastRPM", 13),
        ("PlayerCarSLFirstRPM", 5),
        ("PlayerCarSLShiftRPM", 9),
    ]
    .into_iter()
    .enumerate()
    {
        let start = 640 + 144 * index;
        put(&mut data, start, if name == "IsOnTrack" { 1 } else { 4 });
        put(&mut data, start + 4, offset);
        put(&mut data, start + 8, 1);
        data[start + 16..start + 16 + name.len()].copy_from_slice(name.as_bytes());
    }
    data[2100] = 1;
    for (i, n) in [5700f32, 4000., 5600., 5800., 6000.]
        .into_iter()
        .enumerate()
    {
        put(&mut data, 2101 + i * 4, n.to_bits());
    }
    data
}

fn read(data: &[u8], cache: &mut Decoder) -> Option<Sample> {
    cache.sample(|offset, dst| {
        dst.copy_from_slice(data.get(offset..offset.checked_add(dst.len())?)?);
        Some(())
    })
}

#[test]
fn live_map_selects_completed_row_and_validates_scalar_types_and_bounds() {
    let mut data = fixture();
    let frame = read(&data, &mut Decoder::default()).unwrap();
    assert_eq!(frame.tick, 120);
    assert_eq!(frame.rpm, 5700.);
    assert_eq!(frame.range, [4000., 5600., 5800., 6000.]);
    for (offset, invalid) in [
        (0, 0),
        (4, 0),
        (24, u32::MAX),
        (28, u32::MAX),
        (32, 5),
        (36, 4),
        (44, 2),
        (68, u32::MAX),
        (72, 121),
        (640, 1),
        (644, 21),
        (648, 2),
        (2100, 0),
    ] {
        let mut bad = data.clone();
        put(&mut bad, offset, invalid);
        assert!(
            read(&bad, &mut Decoder::default()).is_none(),
            "offset {offset}"
        );
    }
    data.truncate(2103);
    assert!(read(&data, &mut Decoder::default()).is_none());
}

#[test]
fn missing_live_bands_fall_back_to_session_and_refresh_on_car_change() {
    let mut data = fixture();
    put(&mut data, 24, 2);
    let yaml=b"DriverInfo:\n DriverCarSLFirstRPM: 4000\n DriverCarSLShiftRPM: 5000\n DriverCarSLLastRPM: 5000\n DriverCarSLBlinkRPM: 5600\n";
    data[112..112 + yaml.len()].copy_from_slice(yaml);
    let mut cache = Decoder::default();
    assert_eq!(
        read(&data, &mut cache).unwrap().range,
        [4000., 5000., 5000., 5600.]
    );
    let second = b"DriverInfo:\n DriverCarRedLine: 10000\n\0";
    data[112..112 + second.len()].copy_from_slice(second);
    put(&mut data, 12, 43);
    assert_eq!(
        read(&data, &mut cache).unwrap().range,
        [8000., 9300., 9700., 10000.]
    );
}

#[test]
fn fractional_fill_redline_flash_and_staleness_follow_companion() {
    let mut bar = Instance::new(&serde_json::json!({"barBrightness":50}));
    let mut sample = Sample {
        tick: 120,
        rpm: 5700.,
        range: [4000., 5600., 5800., 6000.],
    };
    let points = [[0, 0], [99, 199], [100, 99], [260, 0], [280, 199], [319, 0]];
    assert_eq!(
        bar.render(Some(sample), Duration::ZERO, &points),
        [
            [0, 128, 0],
            [0, 128, 0],
            [128, 100, 0],
            [64, 0, 0],
            [0; 3],
            [0; 3]
        ]
    );
    sample.rpm = 6000.;
    assert_eq!(
        bar.render(Some(sample), Duration::from_millis(150), &points),
        [[128, 0, 0]; 6]
    );
    assert_eq!(
        bar.render(Some(sample), Duration::from_millis(225), &points),
        [[0; 3]; 6]
    );
    assert_eq!(
        bar.render(Some(sample), Duration::from_millis(2100), &points),
        [[0; 3]; 6]
    );
    sample.tick += 1;
    assert_eq!(
        bar.render(Some(sample), Duration::from_millis(2101), &points),
        [[128, 0, 0]; 6]
    );
    assert_eq!(
        bar.render(None, Duration::from_millis(2102), &points),
        [[0; 3]; 6]
    );
}

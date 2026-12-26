use super::*;

const FULL: [u8; 4] = [0, 0, 100, 100];

#[test]
fn four_corners_keep_their_orientation_and_color() {
    let mut image = vec![[0, 0, 0]; WIDTH * HEIGHT];
    image[0] = [255, 0, 0];
    image[159] = [0, 255, 0];
    image[99 * 160] = [0, 0, 255];
    image[99 * 160 + 159] = [255; 3];
    let corners = [[0, 0], [319, 0], [0, 199], [319, 199]];
    for edges in [false, true] {
        assert_eq!(
            corners.map(|point| image[index(point, FULL, edges)]),
            [[255, 0, 0], [0, 255, 0], [0, 0, 255], [255; 3]]
        );
    }
}

#[test]
fn crop_includes_its_last_pixel_and_edges_project_to_nearest_side() {
    let crop = [25, 10, 50, 60];
    assert_eq!(index([0, 0], crop, false), 10 * 160 + 40);
    assert_eq!(index([319, 199], crop, false), 69 * 160 + 119);
    assert_eq!(index([160, 50], crop, false), 25 * 160 + 80);
    assert_eq!(index([160, 50], crop, true), 10 * 160 + 80);
    assert_eq!(index([300, 100], crop, true), 40 * 160 + 119);
    assert_eq!(index([319, 199], [99, 99, 1, 1], true), 15999);
}

#[test]
fn smoothing_is_optional_and_converges_even_at_maximum() {
    assert_eq!(smooth(10, 200, 0), 200);
    assert_eq!(smooth(0, 200, 50), 100);
    assert_eq!(smooth(200, 0, 50), 100);
    assert!(smooth(0, 200, 100) < 100);
    let mut value = 0;
    for _ in 0..255 {
        value = smooth(value, 255, 100);
    }
    assert_eq!(value, 255);
    assert_eq!(smooth(2, 1, 100), 1);
}

#[test]
fn failed_monitors_do_not_hide_other_layers_or_leave_stale_colors() {
    let mut pool = Pool::default();
    let screen = |id: &str| Screen {
        display: id.into(),
        edges: false,
        smoothing: 50,
        region: FULL,
        ..Screen::default()
    };
    let requests = [(1, screen("A")), (2, screen("B")), (3, screen("A"))];
    let points = Arc::new(vec![[0, 0]]);
    let mut frames = LayerFrames {
        colors: vec![None; 4],
        errors: vec![None; 4],
    };
    let mut stops = vec![];
    let mut sources = std::collections::HashMap::new();
    pool.update_with(&requests, &points, &mut frames, |display, _| {
        let (stop, signal) = mpsc::channel();
        stops.push(signal);
        let latest = Arc::new(Mutex::new(Latest::default()));
        latest.lock().unwrap().publish(if display == "B" {
            Err(DENIED)
        } else {
            Ok(Update::Pixels(vec![[10, 20, 200, 0]; WIDTH * HEIGHT]))
        });
        sources.insert(display.to_owned(), latest.clone());
        Ok(Arc::new(Worker {
            _stop: stop,
            latest,
        }))
    });
    assert_eq!(stops.len(), 2);
    assert!(frames.colors[0].is_none());
    assert_eq!(frames.colors[1].as_ref().unwrap()[0], [200, 20, 10]);
    assert_eq!(frames.errors[2].as_deref(), Some(DENIED));
    assert_eq!(frames.colors[1], frames.colors[3]);

    let reuse = |_: &str, _: u8| panic!("Unexpected second worker");
    sources["A"]
        .lock()
        .unwrap()
        .publish(Ok(Update::Pixels(vec![[0; 4]; WIDTH * HEIGHT])));
    for _ in 0..2 {
        pool.update_with(&requests, &points, &mut frames, reuse);
        // One new capture, not two smoothing steps on an unchanged generation.
        assert_eq!(frames.colors[1].as_ref().unwrap()[0], [100, 10, 5]);
    }
    sources["A"].lock().unwrap().publish(Err(MISSING));
    sources["B"]
        .lock()
        .unwrap()
        .publish(Ok(Update::Pixels(vec![[0; 4]; WIDTH * HEIGHT])));
    pool.update_with(&requests, &points, &mut frames, reuse);
    assert!(frames.colors[1].is_none());
    assert_eq!(frames.errors[1].as_deref(), Some(MISSING));
    assert!(frames.errors[2].is_none());
    assert!(frames.colors[2].is_some());

    pool.update(&[], &points, &mut frames);
    for signal in stops {
        assert_eq!(signal.try_recv(), Err(mpsc::TryRecvError::Disconnected));
    }
}

#[test]
fn disconnect_interrupts_a_slow_worker_without_taking_another_frame() {
    let (stop, signal) = mpsc::channel();
    let (started, ready) = mpsc::channel();
    let task = thread::spawn(move || {
        let mut count = 0;
        run(1, signal, &Mutex::new(Latest::default()), || {
            count += 1;
            started.send(()).unwrap();
            Err(MISSING)
        });
        count
    });
    ready.recv_timeout(Duration::from_secs(3)).unwrap();
    drop(stop);
    assert_eq!(task.join().unwrap(), 1);
}

#[test]
fn screen_effect_and_primary_layer_share_only_an_active_reader() {
    let source = Mutex::new(std::sync::Weak::new());
    let (stop, signal) = mpsc::channel();
    let first = Worker::share(&source, || {
        Ok(Worker {
            _stop: stop,
            latest: Default::default(),
        })
    })
    .unwrap();
    let second = Worker::share(&source, || panic!("duplicate display reader")).unwrap();
    drop(first);
    assert_eq!(signal.try_recv(), Err(mpsc::TryRecvError::Empty));
    drop(second);
    assert_eq!(signal.try_recv(), Err(mpsc::TryRecvError::Disconnected));
}

#[test]
fn waiting_for_a_replacement_display_discards_pixels_and_smoothing_even_if_poll_skips_the_gap() {
    for skip in [false, true] {
        let mut pool = Pool::default();
        let latest = Arc::new(Mutex::new(Latest::default()));
        let requests = [(
            0,
            Screen {
                smoothing: 90,
                ..Screen::default()
            },
        )];
        let points = Arc::new(vec![[0, 0]]);
        let mut frames = LayerFrames {
            colors: vec![None],
            errors: vec![None],
        };
        let (stop, _) = mpsc::channel();
        let worker = Arc::new(Worker {
            _stop: stop,
            latest: latest.clone(),
        });
        let reader = |_: &str, _| Ok(worker.clone());
        let publish = |update| latest.lock().unwrap().publish(Ok(update));
        publish(Update::Pixels(vec![[0, 0, 200, 0]; WIDTH * HEIGHT]));
        pool.update_with(&requests, &points, &mut frames, reader);
        assert_eq!(frames.colors[0].as_ref().unwrap()[0], [200, 0, 0]);
        let old = Arc::downgrade(&worker.image().unwrap().unwrap());
        publish(Update::Idle);
        assert!(old.upgrade().is_some());
        publish(Update::Waiting);
        assert!(old.upgrade().is_none());
        if !skip {
            pool.update_with(&requests, &points, &mut frames, reader);
            assert!(frames.colors[0].is_none());
            assert!(worker.image().unwrap().is_none());
        }
        publish(Update::Pixels(vec![[170, 0, 0, 0]; WIDTH * HEIGHT]));
        pool.update_with(&requests, &points, &mut frames, reader);
        assert_eq!(frames.colors[0].as_ref().unwrap()[0], [0, 0, 170]);
        if skip {
            assert!(worker.image().unwrap().is_none());
        }
        assert_eq!(worker.image().unwrap().unwrap()[0], [170, 0, 0, 0]);
    }
}

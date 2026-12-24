//! Editor-only state. Geometry is in canvas thousandths, not window pixels.
use super::*;
use scene::{Item, Scene};

const CANVAS: [f64; 2] = [835., 392.];

#[derive(Clone, Copy)]
pub(super) enum Action {
    Undo,
    Redo,
    Lock,
    Group,
    Ungroup,
    Move(i32, i32),
    SetX(i32),
    SetY(i32),
    SetWidth(i32),
    SetHeight(i32),
    Rotate(i32),
    Scale(f64),
    Mirror,
    Bend(i32),
    Corner,
    Shape(scene::Shape),
    Reset(scene::Shape),
    Snap,
    Glow,
    Background,
    Enable,
}

#[derive(Default)]
pub(super) struct Edit {
    pub selected: Vec<usize>,
    pub guides: [Option<i32>; 2],
    origin: Option<Arc<Scene>>,
    undo: Vec<Change>,
    redo: Vec<Change>,
}

struct Change {
    before: Arc<Scene>,
    after: Arc<Scene>,
}

fn same_device(a: &Item, b: &Item) -> bool {
    a.family == b.family && a.binding == b.binding
}

impl Change {
    // Apply only edited fields. The bridge can append devices or update bindings,
    // capabilities and automatic shapes between any two editor events.
    fn apply(&self, scene: &mut Scene, redo: bool) {
        let (from, to) = if redo {
            (&self.before, &self.after)
        } else {
            (&self.after, &self.before)
        };
        fn restore<T: Copy + Eq>(current: &mut T, from: T, to: T) {
            if *current == from {
                *current = to;
            }
        }
        if scene.zones == from.zones
            && scene
                .items
                .iter()
                .zip(&from.items)
                .all(|(item, old)| same_device(item, old))
        {
            scene.zones.clone_from(&to.zones);
        }
        if scene.desk == from.desk {
            scene.desk.clone_from(&to.desk);
        }
        restore(&mut scene.enabled, from.enabled, to.enabled);
        restore(&mut scene.snap, from.snap, to.snap);
        restore(&mut scene.glow, from.glow, to.glow);
        restore(&mut scene.background, from.background, to.background);
        for ((item, a), b) in scene.items.iter_mut().zip(&from.items).zip(&to.items) {
            if !same_device(a, b) || !same_device(item, a) {
                continue;
            }
            restore(&mut item.rect, a.rect, b.rect);
            restore(&mut item.unrotated, a.unrotated, b.unrotated);
            restore(&mut item.aspect, a.aspect, b.aspect);
            restore(&mut item.locked, a.locked, b.locked);
            restore(&mut item.hidden, a.hidden, b.hidden);
            restore(&mut item.brightness, a.brightness, b.brightness);
            if item.name == a.name {
                item.name.clone_from(&b.name);
            }
            if item.strip == a.strip {
                item.strip.clone_from(&b.strip);
            }
            // A virtual LED map and its dimensions are a single edit. Physical
            // output counts, by contrast, belong to the live bridge.
            if a.custom.is_some()
                && b.custom.is_some()
                && item.custom == a.custom
                && (item.count, item.columns) == (a.count, a.columns)
            {
                item.custom.clone_from(&b.custom);
                item.count = b.count;
                item.columns = b.columns;
            }
            restore(&mut item.group, a.group, b.group);
            restore(&mut item.bend, a.bend, b.bend);
            restore(&mut item.corner, a.corner, b.corner);
            if a.custom_shape || b.custom_shape {
                restore(&mut item.shape, a.shape, b.shape);
                restore(&mut item.custom_shape, a.custom_shape, b.custom_shape);
            }
        }
    }
}

impl Edit {
    pub fn primary(&self, scene: &Scene) -> Option<usize> {
        self.selected
            .iter()
            .rev()
            .copied()
            .find(|&i| i < scene.items.len())
            .or_else(|| (!scene.items.is_empty()).then_some(0))
    }

    pub fn select(&mut self, scene: &Scene, index: usize, ctrl: bool) {
        let Some(item) = scene.items.get(index) else {
            return;
        };
        let member =
            |i: usize| i == index || (item.group != 0 && scene.items[i].group == item.group);
        let selected = self.selected.contains(&index);
        if !ctrl && !selected {
            self.selected.clear();
        }
        self.selected
            .retain(|&i| i < scene.items.len() && !member(i));
        if !ctrl || !selected {
            self.selected
                .extend((0..scene.items.len()).filter(|&i| i != index && member(i)));
            self.selected.push(index);
        }
    }

    pub fn begin(&mut self, scene: &Arc<Scene>) {
        self.end(scene);
        self.selected.retain(|&i| i < scene.items.len());
        if self.selected.is_empty() && !scene.items.is_empty() {
            self.select(scene, 0, false);
        }
        self.origin = Some(scene.clone());
    }

    pub fn end(&mut self, scene: &Arc<Scene>) {
        self.guides = [None; 2];
        if let Some(before) = self.origin.take().filter(|s| s != scene) {
            if self.undo.len() == 64 {
                self.undo.remove(0);
            }
            self.undo.push(Change {
                before,
                after: scene.clone(),
            });
            self.redo.clear();
        }
    }

    pub fn drag(&mut self, scene: &mut Arc<Scene>, dx: i32, dy: i32, resize: bool) {
        self.guides = [None; 2];
        let Some(base) = &self.origin else { return };
        let Some(i) = self.primary(base) else { return };
        if !resize {
            self.guides = translate(base, scene, &self.selected, [dx, dy], base.snap);
            return;
        }
        let start = &base.items[i];
        let Some(item) = Arc::make_mut(scene).items.get_mut(i) else {
            return;
        };
        if item.locked || !same_device(start, item) {
            return;
        }
        item.rect = start.rect;
        item.unrotated = start.unrotated;
        item.aspect = start.aspect;
        if (dx, dy) != (0, 0) {
            fit(item, Size::Drag(dx, dy));
            if base.snap {
                // Snap only the long physical axis; the short edge of a strip
                // would otherwise amplify a tiny correction into a huge jump.
                let r = item.rect;
                let axis = usize::from(r.h * 392 > r.w * 835);
                let [lo, hi] = span(item, axis);
                if let Some((_, edge)) = alignment(base, &[i], axis, &[hi], 1 + lo - hi, 1000 - hi)
                {
                    fit(item, Size::SnapEdge(axis, edge - lo));
                    if span(item, axis)[1] == edge {
                        self.guides[axis] = Some(edge);
                    }
                }
            }
        }
    }

    pub fn command(&mut self, scene: &mut Arc<Scene>, action: Action) {
        use Action::*;
        if matches!(action, Undo | Redo) {
            self.end(scene);
            let redo = matches!(action, Redo);
            let (src, dst) = if redo {
                (&mut self.redo, &mut self.undo)
            } else {
                (&mut self.undo, &mut self.redo)
            };
            if let Some(change) = src.pop() {
                change.apply(Arc::make_mut(scene), redo);
                dst.push(change);
                // Restoring a group must also restore its selection semantics,
                // even if the user selected just one member in the meantime.
                for i in std::mem::take(&mut self.selected) {
                    self.select(scene, i, !self.selected.contains(&i));
                }
            }
            return;
        }
        let standalone = self.origin.is_none();
        if standalone {
            self.begin(scene);
        }
        self.apply(scene, action);
        if standalone {
            self.end(scene);
        }
    }

    fn apply(&self, scene: &mut Arc<Scene>, action: Action) {
        use Action::*;
        let i = self.primary(scene);
        if matches!(action, Move(..) | SetX(_) | SetY(_)) {
            let Some(i) = i else { return };
            let r = scene.items[i].rect;
            let delta = match action {
                Move(x, y) => [x, y],
                SetX(x) => [x.clamp(0, 1000) - r.x, 0],
                SetY(y) => [0, y.clamp(0, 1000) - r.y],
                _ => unreachable!(),
            };
            translate(&scene.clone(), scene, &self.selected, delta, false);
            return;
        }

        let s = Arc::make_mut(scene);
        match action {
            Snap => s.snap = !s.snap,
            Glow => s.glow = !s.glow,
            Background => s.background = !s.background,
            Enable => s.enabled = !s.enabled,
            Lock | Group | Ungroup | Mirror => {
                let Some(i) = i else { return };
                let locked = s.items[i].locked;
                let group = if matches!(action, Group) {
                    if self.selected.len() < 2 {
                        return;
                    }
                    (1..)
                        .find(|&g| !s.items.iter().any(|a| a.group == g))
                        .unwrap()
                } else {
                    0
                };
                for &j in &self.selected {
                    let Some(item) = s.items.get_mut(j) else {
                        continue;
                    };
                    match action {
                        Lock => item.locked = !locked,
                        Mirror if !item.locked => item.rect.mirror = !item.rect.mirror,
                        Group | Ungroup => item.group = group,
                        _ => {}
                    }
                }
            }
            _ => {
                let Some(i) = i else { return };
                let item = &mut s.items[i];
                if item.locked {
                    return;
                }
                match action {
                    SetWidth(w) => fit(item, Size::Width(w)),
                    SetHeight(h) => fit(item, Size::Height(h)),
                    Scale(f) => fit(item, Size::Scale(f)),
                    Rotate(angle) => {
                        // Slider positions are absolute. Don't inherit the temporary
                        // downscaling required to fit some intermediate angle.
                        if let Some(start) = self.origin.as_ref().and_then(|s| s.items.get(i)) {
                            if !same_device(start, item) {
                                return;
                            }
                            item.rect = start.rect;
                            item.unrotated = start.unrotated;
                            item.aspect = start.aspect;
                        }
                        let angle = angle.rem_euclid(360);
                        if angle != item.rect.rotation {
                            fit(item, Size::Rotate(angle));
                        }
                    }
                    Bend(v) => item.bend = v.clamp(-100, 100),
                    Corner => item.corner = !item.corner,
                    Shape(shape) => {
                        item.shape = shape;
                        item.custom_shape = true;
                    }
                    Reset(shape) => {
                        item.strip = Default::default();
                        item.shape = shape;
                        item.custom_shape = false;
                        item.aspect = None;
                        item.unrotated = None;
                        item.bend = 0;
                        item.corner = false;
                        item.rect = workspace::preset(&item.family, shape, i);
                    }
                    _ => unreachable!(),
                }
            }
        }
    }
}

fn span(item: &Item, axis: usize) -> [i32; 2] {
    let r = item.rect;
    if axis == 0 {
        [r.x, r.x + r.w]
    } else {
        [r.y, r.y + r.h]
    }
}

fn marks([lo, hi]: [i32; 2]) -> [i32; 3] {
    [lo, (lo + hi) / 2, hi]
}

/// Prefer a nearby device or canvas alignment over the grid.
fn alignment(
    base: &Scene,
    moving: &[usize],
    axis: usize,
    edges: &[i32],
    min: i32,
    max: i32,
) -> Option<(i32, i32)> {
    let targets = base
        .items
        .iter()
        .enumerate()
        .filter(|(i, _)| !moving.contains(i))
        .flat_map(|(_, item)| marks(span(item, axis)))
        .chain([0, 500, 1000]);
    let grid = (edges[0] + 25) / 50 * 50;
    let fits = |offset: i32| offset.abs() <= [6, 12][axis] && (min..=max).contains(&offset);
    targets
        .flat_map(|pos| edges.iter().map(move |&edge| (pos - edge, pos)))
        .filter(|&(offset, _)| fits(offset))
        .min_by_key(|(offset, _)| offset.abs())
        .or_else(|| fits(grid - edges[0]).then_some((grid - edges[0], grid)))
}

/// Clamp the entire selection, not each device in isolation.
fn translate(
    base: &Scene,
    scene: &mut Arc<Scene>,
    selected: &[usize],
    mut delta: [i32; 2],
    snap: bool,
) -> [Option<i32>; 2] {
    let moving: Vec<_> = selected
        .iter()
        .copied()
        .filter(|&i| {
            scene
                .items
                .get(i)
                .zip(base.items.get(i))
                .is_some_and(|(item, start)| !item.locked && same_device(item, start))
        })
        .collect();
    let mut guides = [None; 2];
    if moving.is_empty() {
        return guides;
    }
    for axis in 0..2 {
        let [lo, hi] = moving.iter().fold([1000, 0], |[lo, hi], &i| {
            let [a, b] = span(&base.items[i], axis);
            [lo.min(a), hi.max(b)]
        });
        let step = &mut delta[axis];
        *step = (*step).clamp(-lo, 1000 - hi);
        if !snap || *step == 0 {
            continue;
        }
        let edges = marks([lo + *step, hi + *step]);
        let best = alignment(base, &moving, axis, &edges, -edges[0], 1000 - edges[2]);
        if let Some((offset, pos)) = best {
            *step += offset;
            guides[axis] = Some(pos);
        }
    }
    let items = &mut Arc::make_mut(scene).items;
    for i in moving {
        items[i].rect.x = base.items[i].rect.x + delta[0];
        items[i].rect.y = base.items[i].rect.y + delta[1];
    }
    guides
}

#[derive(Clone, Copy)]
pub(super) enum Size {
    Width(i32),
    Height(i32),
    Scale(f64),
    Rotate(i32),
    Physical(f64),
    Drag(i32, i32),
    SnapEdge(usize, i32),
}

/// Keep an exact reference aspect separate from the current physical size.
/// Only the projected bounding box is rounded to canvas thousandths.
pub(super) fn fit(item: &mut Item, request: Size) {
    let actual = item.dimensions();
    let r = &mut item.rect;
    let mut basis = item.aspect.unwrap_or(actual);
    if item.aspect.is_some() && item.unrotated.is_none() && matches!(r.rotation, 90 | 270) {
        // Legacy profiles stored their reference in the current orientation.
        basis.swap(0, 1);
    }
    if let Size::Rotate(angle) = request {
        r.rotation = angle;
    }
    let [a, b] = basis.map(f64::from);
    let (sin, cos) = (r.rotation as f64).to_radians().sin_cos();
    let w = a * cos.abs() + b * sin.abs();
    let h = a * sin.abs() + b * cos.abs();
    let [cw, ch] = CANVAS;
    let [aw, ah] = actual.map(f64::from);
    let current = (aw * a + ah * b) / (a * a + b * b);
    let scale = match request {
        Size::Width(n) | Size::SnapEdge(0, n) => n as f64 * cw / w,
        Size::Height(n) | Size::SnapEdge(_, n) => n as f64 * ch / h,
        Size::Scale(f) | Size::Physical(f) => current * f,
        Size::Rotate(_) => current,
        Size::Drag(dx, dy) => {
            let x = (r.w as f64 + dx as f64) * cw;
            let y = (r.h as f64 + dy as f64) * ch;
            (x * w + y * h) / (w * w + h * h)
        }
    };
    let anchored = matches!(request, Size::Drag(..) | Size::SnapEdge(..));
    let (max_w, max_h) = if anchored {
        (1000 - r.x, 1000 - r.y)
    } else {
        (1000, 1000)
    };
    let upper = (max_w as f64 * cw / w).min(max_h as f64 * ch / h);
    let lower = if matches!(request, Size::Physical(_)) {
        0.
    } else {
        (28000. / a.max(b)).max(6000. / a.min(b))
    };
    let scale = scale.max(lower).min(upper);
    let nw = ((w * scale / cw).round() as i32).clamp(1, max_w);
    let nh = ((h * scale / ch).round() as i32).clamp(1, max_h);
    if !anchored {
        r.x += r.w / 2 - nw / 2;
        r.y += r.h / 2 - nh / 2;
    }
    r.w = nw;
    r.h = nh;
    r.constrain();
    item.aspect = Some(basis);
    item.unrotated = Some([a, b].map(|v| ((v * scale).round() as u32).max(1)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use Action::*;

    fn devices() -> Arc<scene::Scene> {
        let mut scene = Arc::new(scene::Scene::default());
        workspace::reconcile(
            &mut scene,
            &[
                workspace::fixture("hid", 87, 1),
                workspace::fixture("kone", 1, 2),
                workspace::fixture("aura", 16, 3),
            ],
        );
        scene
    }

    #[test]
    fn groups_move_as_a_unit_and_ctrl_toggles_the_whole_group() {
        let mut s = devices();
        let mut edit = Edit::default();
        edit.select(&s, 0, false);
        edit.select(&s, 1, true);
        edit.command(&mut s, Group);
        edit.select(&s, 2, false);
        edit.select(&s, 0, true);
        assert_eq!(edit.primary(&s), Some(0));
        assert_eq!(edit.selected.len(), 3);
        edit.select(&s, 1, true);
        assert_eq!(edit.selected, [2]);
        edit.select(&s, 1, false);
        edit.command(&mut s, Move(2000, -2000));
        assert_eq!((s.items[0].rect.x, s.items[0].rect.y), (175, 0));
        assert_eq!((s.items[1].rect.x, s.items[1].rect.y), (896, 42));
        assert_eq!(s.items[2].rect.x, 66);
        edit.command(&mut s, Ungroup);
        assert!(s.items.iter().all(|i| i.group == 0));
        edit.select(&s, 1, true);
        assert_eq!(edit.selected, [0]);
        edit.command(&mut s, Undo);
        assert_eq!(edit.primary(&s), Some(0));
        edit.command(&mut s, Move(-1, 0));
        assert_eq!((s.items[0].rect.x, s.items[1].rect.x), (174, 895));
    }

    #[test]
    fn drag_is_absolute_and_undo_preserves_hotplug_and_hardware_metadata() {
        let mut s = devices();
        Arc::make_mut(&mut s).snap = false;
        let mut edit = Edit::default();
        edit.begin(&s);
        edit.drag(&mut s, 9, 0, false);
        edit.drag(&mut s, 17, -2, false);
        edit.end(&s);
        assert_eq!((s.items[0].rect.x, s.items[0].rect.y), (83, 347));
        workspace::reconcile(
            &mut s,
            &[
                workspace::fixture("hid", 105, 1),
                workspace::fixture("wled", 96, 4),
            ],
        );
        edit.command(&mut s, Undo);
        assert_eq!(s.items[0].rect.x, 66);
        assert_eq!(s.items[0].count, 105);
        assert_eq!(s.items[3].count, 96);
        edit.command(&mut s, Redo);
        assert_eq!(s.items[0].rect.x, 83);
        Arc::make_mut(&mut s).items[0].binding = "replacement".into();
        edit.command(&mut s, Undo);
        assert_eq!(s.items[0].rect.x, 83);
        assert_eq!(s.items[0].binding, "replacement");
    }

    #[test]
    fn drag_snaps_to_neighbours_and_grid_but_arrows_are_precise() {
        let mut s = devices();
        Arc::make_mut(&mut s).snap = true;
        let mut edit = Edit::default();
        edit.begin(&s);
        edit.drag(&mut s, 110, 49, false);
        assert_eq!(s.items[0].rect.x, 177); // right edge meets the mouse at 787
        assert_eq!(edit.guides[0], Some(787));
        edit.drag(&mut s, 32, 0, false);
        assert_eq!(s.items[0].rect.x, 100);
        edit.end(&s);
        assert_eq!(edit.guides, [None; 2]);
        edit.command(&mut s, Move(1, -1));
        assert_eq!((s.items[0].rect.x, s.items[0].rect.y), (101, 348));
    }

    #[test]
    fn resizing_snaps_the_long_axis_without_stretching_the_other() {
        let mut s = devices();
        Arc::make_mut(&mut s).snap = true;
        let mut edit = Edit::default();
        edit.begin(&s);
        edit.drag(&mut s, 109, 70, true);
        let r = s.items[0].rect;
        assert_eq!((r.x, r.y, r.x + r.w), (66, 349, 787));
        assert_eq!(edit.guides[0], Some(787));
        assert_eq!(r.h, 460);
    }

    #[test]
    fn locked_devices_reject_commands_and_gestures() {
        let mut s = devices();
        let mut edit = Edit::default();
        edit.command(&mut s, Lock);
        let locked = s.clone();
        for action in [
            SetX(120),
            SetY(40),
            Move(12, 0),
            Rotate(33),
            Scale(2.),
            Mirror,
            SetWidth(250),
            SetHeight(120),
            Shape(scene::Shape::Line),
            Bend(45),
            Corner,
            Reset(scene::Shape::Point),
        ] {
            edit.command(&mut s, action);
        }
        edit.begin(&s);
        edit.drag(&mut s, 15, 20, false);
        edit.drag(&mut s, 15, 20, true);
        edit.end(&s);
        assert_eq!(s, locked);
        edit.command(&mut s, Undo);
        assert!(!s.items[0].locked);
    }

    #[test]
    fn rotation_slider_keeps_the_starting_size_and_is_one_undo_step() {
        let mut s = devices();
        let mut edit = Edit::default();
        edit.select(&s, 2, false);
        let original = s.clone();
        edit.begin(&s);
        edit.command(&mut s, Rotate(90)); // must shrink to fit the narrow axis
        edit.command(&mut s, Rotate(180));
        edit.end(&s);
        let r = s.items[2].rect;
        assert_eq!((r.w, r.h, r.rotation), (825, 85, 180));
        edit.command(&mut s, Undo);
        assert_eq!(s, original);
    }

    #[test]
    fn legacy_orientation_is_not_applied_twice() {
        let mut s = devices();
        let item = &mut Arc::make_mut(&mut s).items[0];
        item.rect.rotation = 270;
        item.rect.w = 120;
        item.rect.h = 510;
        item.aspect = Some([100000, 200000]);
        let mut edit = Edit::default();
        edit.command(&mut s, Rotate(0));
        assert_eq!(s.items[0].aspect, Some([200000, 100000]));
        edit.command(&mut s, SetWidth(400));
        let r = s.items[0].rect;
        assert_eq!((r.w, r.h), (400, 426));
    }

    #[test]
    fn resizing_and_free_rotation_never_feed_rounding_back_into_the_aspect() {
        for i in 0..3 {
            let mut s = devices();
            let mut edit = Edit::default();
            edit.select(&s, i, false);
            let initial = s.items[i].rect;
            edit.begin(&s);
            for delta in [-2000, 2000, 0] {
                edit.drag(&mut s, delta, delta, true);
                let r = s.items[i].rect;
                assert!(r.valid());
                assert_eq!((r.x, r.y), (initial.x, initial.y));
                assert!((r.w * initial.h - r.h * initial.w).abs() <= (initial.w + initial.h) / 2);
            }
            edit.end(&s);
            assert_eq!(s.items[i].rect, initial);
            for angle in [45, 90, 237, 360] {
                edit.command(&mut s, Rotate(angle));
                for action in [SetWidth(750), SetHeight(400), Scale(0.9), Scale(1.1)]
                    .into_iter()
                    .cycle()
                    .take(100)
                {
                    edit.command(&mut s, action);
                    let r = s.items[i].rect;
                    assert!(r.valid());
                    let (sn, cs) = (angle as f64).to_radians().sin_cos();
                    let (w, h) = ((initial.w * 835) as f64, (initial.h * 392) as f64);
                    let a = (cs.abs() * w + sn.abs() * h) / 835.;
                    let b = (sn.abs() * w + cs.abs() * h) / 392.;
                    assert!((r.w as f64 * b - r.h as f64 * a).abs() <= (a + b) / 2. + 1e-6);
                }
            }
            assert_eq!(s.items[i].rect.rotation, 0);
        }
    }
}

//! Typed Pixelblaze arrays. Cloning a binding shares the array and its writes.
use super::pixel::Runtime;
use std::{
    cell::RefCell,
    collections::{HashMap, VecDeque},
    rc::Rc,
};

const LIMIT: usize = 65_536;

#[derive(Clone, Default)]
pub struct Buffer<T: Clone + Default = f64>(Rc<RefCell<Array<T>>>);
pub type Grid = Buffer<Buffer>;
pub type Volume = Buffer<Grid>;
pub type Tensor = Buffer<Volume>;

#[derive(Default)]
struct Array<T> {
    // A hole is distinct from an explicit zero or NaN: reduce and sort skip it.
    items: Vec<Option<T>>,
    // Only a few programs use fractional keys. Keep ordinary buffers compact.
    properties: Option<Box<Properties<T>>>,
}

#[derive(Default)]
struct Properties<T> {
    values: HashMap<u64, T>,
    order: VecDeque<u64>,
}

impl<T: Clone + Default> Buffer<T> {
    pub fn zeros(n: f64) -> Self {
        // Each nested array needs its own binding until explicitly aliased.
        let items = (0..(n as usize).min(LIMIT))
            .map(|_| Some(T::default()))
            .collect();
        Self(Rc::new(RefCell::new(Array {
            items,
            properties: None,
        })))
    }

    pub fn from_vec(data: Vec<T>) -> Self {
        let items = data.into_iter().map(Some).collect();
        Self(Rc::new(RefCell::new(Array {
            items,
            properties: None,
        })))
    }

    pub fn length(&self) -> f64 {
        self.0.borrow().items.len() as f64
    }

    fn lookup(&self, i: f64) -> Option<T> {
        let array = self.0.borrow();
        if i >= 0. && i.fract() == 0. {
            array.items.get(i as usize)?.clone()
        } else {
            array.properties.as_ref()?.values.get(&i.to_bits()).cloned()
        }
    }

    pub fn row(&self, i: f64) -> T {
        self.lookup(i).unwrap_or_default()
    }

    pub fn set(&self, i: f64, value: T) -> T {
        let mut array = self.0.borrow_mut();
        if (0.0..LIMIT as f64).contains(&i) && i.fract() == 0. {
            let index = i as usize;
            if index >= array.items.len() {
                array.items.resize(index + 1, None);
            }
            array.items[index] = Some(value.clone());
        } else if i.is_finite() && (i < 0. || i.fract() != 0.) {
            // JS treats these as named properties, not elements. A moving
            // fractional cursor can produce a new key on every frame.
            let props = array.properties.get_or_insert_with(Default::default);
            let key = i.to_bits();
            if !props.values.contains_key(&key) {
                if props.order.len() == LIMIT {
                    let oldest = props.order.pop_front().unwrap();
                    props.values.remove(&oldest);
                }
                props.order.push_back(key);
            }
            props.values.insert(key, value.clone());
        }
        value
    }
}

impl Buffer {
    pub fn get(&self, i: f64) -> f64 {
        self.lookup(i).unwrap_or(f64::NAN)
    }

    pub fn palette(&self, pb: &Runtime) {
        let array = self.0.borrow();
        let colors: Vec<_> = array.items.iter().map(|x| x.unwrap_or(f64::NAN)).collect();
        pb.set_palette(&colors);
    }

    pub fn sum(&self) -> f64 {
        self.0.borrow().items.iter().flatten().sum()
    }

    pub fn sort_by(&self, mut compare: impl FnMut(f64, f64) -> f64) -> Self {
        // Snapshot before invoking callbacks: a comparator may read or mutate
        // this array via another binding. Holes sort after all present values.
        let (len, mut values) = {
            let array = self.0.borrow();
            (
                array.items.len(),
                array.items.iter().flatten().copied().collect::<Vec<_>>(),
            )
        };
        // Stable merges always consume one value per comparison. Unlike
        // slice::sort_by this does not require the callback to be a total order.
        let mut scratch = vec![0.; values.len()];
        let mut width = 1;
        while width < values.len() {
            for (src, dst) in values.chunks(2 * width).zip(scratch.chunks_mut(2 * width)) {
                let (mut left, mut right) = src.split_at(width.min(src.len()));
                for out in dst {
                    let next = if left.is_empty()
                        || (!right.is_empty() && compare(left[0], right[0]) > 0.)
                    {
                        &mut right
                    } else {
                        &mut left
                    };
                    *out = next[0];
                    *next = &next[1..];
                }
            }
            std::mem::swap(&mut values, &mut scratch);
            width *= 2;
        }
        let mut sorted = values.into_iter();
        for item in &mut self.0.borrow_mut().items[..len] {
            *item = sorted.next();
        }
        self.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fractional_properties_are_exact_and_do_not_affect_array_elements() {
        let a = Buffer::zeros(2.);
        let b = a.clone();
        b.set(0.1 + 0.2, 4.);
        b.set(0.3, 5.);
        b.set(-1.25, 6.);
        assert_eq!(a.get(0.1 + 0.2), 4.);
        assert_eq!(a.get(0.3), 5.);
        assert_eq!(a.get(-1.25), 6.);
        assert_eq!(a.get(0.), 0.);
        assert_eq!(a.length(), 2.);
        assert_eq!(a.sum(), 0.);
    }

    #[test]
    fn continuously_changing_keys_keep_recent_writes_with_bounded_storage() {
        let a = Buffer::default();
        for i in 0..=LIMIT {
            a.set(i as f64 + 0.5, 1.);
        }
        assert!(a.get(0.5).is_nan());
        assert_eq!(a.get(LIMIT as f64 + 0.5), 1.);
        assert_eq!(a.length(), 0.);
    }

    #[test]
    fn extending_an_array_leaves_holes_not_zeros() {
        let a = Buffer::zeros(1.9);
        a.set(3., 12.);
        assert_eq!(a.length(), 4.);
        assert_eq!(a.get(-0.), 0.);
        assert!(a.get(2.).is_nan());
        assert_eq!(a.sum(), 12.);
    }

    #[test]
    fn nested_writes_follow_explicit_aliases_only() {
        let a = Tensor::zeros(2.);
        let row = Buffer::zeros(1.);
        let plane = Grid::from_vec(vec![row.clone()]);
        a.row(0.).set(0., plane);
        row.set(0., 15.);
        assert_eq!(a.row(0.).row(0.).row(0.).get(0.), 15.);
        assert_eq!(a.row(1.).length(), 0.);
    }

    #[test]
    fn sort_is_stable_moves_holes_last_and_allows_alias_reads() {
        let a = Buffer::from_vec(vec![3., -2., 2.]);
        a.set(4., 1.);
        let alias = a.clone();
        let result = a.sort_by(|x, y| {
            assert_eq!(alias.length(), 5.);
            x.abs() - y.abs()
        });
        assert_eq!([0., 1., 2., 3.].map(|i| alias.get(i)), [1., -2., 2., 3.]);
        assert!(alias.get(4.).is_nan());
        result.set(0., 9.);
        assert_eq!(a.get(0.), 9.);
    }

    #[test]
    fn inconsistent_comparators_terminate_without_losing_values() {
        let a = Buffer::from_vec((0..100).map(f64::from).collect());
        let mut sign = 1.;
        a.sort_by(|_, _| {
            sign = -sign;
            sign
        });
        a.sort_by(|x, y| x - y);
        for i in 0..100 {
            assert_eq!(a.get(i as f64), i as f64);
        }
    }
}

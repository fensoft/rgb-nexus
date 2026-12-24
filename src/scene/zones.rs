//! A named selection is a reusable address set, not a color layer. Overlapping
//! zones therefore have no implicit priority: the last stroke wins per LED.
use super::{MAX_DEVICES, MAX_PIXELS};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Zones {
    pub named: BTreeMap<String, BTreeSet<(usize, usize)>>,
    // Two levels keep the keys JSON-compatible and the paint sparse.
    colors: BTreeMap<usize, BTreeMap<usize, [u8; 3]>>,
}

impl Zones {
    pub fn painted(&self, item: usize) -> impl Iterator<Item = usize> + '_ {
        self.colors
            .get(&item)
            .into_iter()
            .flat_map(|row| row.keys().copied())
    }
    pub fn color(&self, item: usize, led: usize) -> Option<[u8; 3]> {
        self.colors.get(&item)?.get(&led).copied()
    }

    pub fn paint(&mut self, item: usize, led: usize, color: Option<[u8; 3]>) {
        if let Some(rgb) = color {
            self.colors.entry(item).or_default().insert(led, rgb);
        } else if let Some(row) = self.colors.get_mut(&item) {
            row.remove(&led);
            if row.is_empty() {
                self.colors.remove(&item);
            }
        }
    }

    pub fn remove_item(&mut self, idx: usize) {
        let shift = |i: usize| i - usize::from(i > idx);
        self.colors = std::mem::take(&mut self.colors)
            .into_iter()
            .filter(|(i, _)| *i != idx)
            .map(|(i, row)| (shift(i), row))
            .collect();
        self.named.retain(|_, members| {
            *members = members
                .iter()
                .copied()
                .filter(|(i, _)| *i != idx)
                .map(|(i, led)| (shift(i), led))
                .collect();
            !members.is_empty()
        });
    }

    pub fn remove_led(&mut self, item: usize, led: usize) {
        if let Some(row) = self.colors.get_mut(&item) {
            *row = std::mem::take(row)
                .into_iter()
                .filter(|(k, _)| *k != led)
                .map(|(k, v)| (k - usize::from(k > led), v))
                .collect();
            if row.is_empty() {
                self.colors.remove(&item);
            }
        }
        self.named.retain(|_, members| {
            *members = members
                .iter()
                .copied()
                .filter(|&address| address != (item, led))
                .map(|(i, k)| (i, k - usize::from(i == item && k > led)))
                .collect();
            !members.is_empty()
        });
    }

    // An unplugged device or a temporarily shorter strip must retain its data.
    pub fn valid(&self) -> bool {
        self.valid_for(MAX_DEVICES)
    }

    pub fn valid_for(&self, devices: usize) -> bool {
        self.colors
            .iter()
            .all(|(&i, row)| i < devices && row.keys().all(|&led| led < MAX_PIXELS))
            && self.named.iter().all(|(name, members)| {
                !name.trim().is_empty()
                    && !name.chars().any(char::is_control)
                    && !members.is_empty()
                    && members
                        .iter()
                        .all(|&(i, led)| i < devices && led < MAX_PIXELS)
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn black_is_a_color_and_erasing_does_not_forget_the_group() {
        let mut zones = Zones::default();
        zones.named.insert("Équipe".into(), [(0, 4), (1, 4)].into());
        zones.paint(0, 4, Some([0; 3]));
        zones.paint(1, 4, Some([7, 42, 16]));
        let value = serde_json::to_value(&zones).unwrap();
        let mut restored: Zones = serde_json::from_value(value).unwrap();
        assert_eq!(restored, zones);
        assert_eq!(restored.color(0, 4), Some([0; 3]));
        restored.paint(0, 4, None);
        assert_eq!(restored.color(0, 4), None);
        assert_eq!(restored.color(1, 4), Some([7, 42, 16]));
        assert_eq!(restored.named["Équipe"].len(), 2);
        assert!(restored.valid());
    }

    #[test]
    fn removing_an_item_shifts_both_color_and_membership_and_drops_empty_groups() {
        let mut zones = Zones::default();
        zones
            .named
            .insert("A".into(), [(0, 1), (1, 2), (2, 1)].into());
        zones.named.insert("B".into(), [(1, 2)].into());
        zones.paint(1, 2, Some([10; 3]));
        zones.paint(2, 1, Some([20; 3]));
        zones.remove_item(1);
        assert_eq!(zones.named["A"], [(0, 1), (1, 1)].into());
        assert!(!zones.named.contains_key("B"));
        assert_eq!(zones.color(1, 2), None);
        assert_eq!(zones.color(1, 1), Some([20; 3]));
        assert_eq!(zones.color(2, 1), None);
    }

    #[test]
    fn out_of_range_imports_are_not_valid() {
        let mut zones = Zones::default();
        zones.named.insert("A".into(), [(MAX_DEVICES, 0)].into());
        assert!(!zones.valid());
        zones.named.clear();
        zones
            .colors
            .entry(0)
            .or_default()
            .insert(MAX_PIXELS, [0; 3]);
        assert!(!zones.valid());
    }
}

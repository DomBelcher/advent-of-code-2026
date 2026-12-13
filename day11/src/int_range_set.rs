use std::{cmp::Ordering, collections::HashMap, fmt::Debug};

use crate::range::Range;

// this is terribly inefficient
// it would probably be a lot better with e.g.
// a B-tree or red-black tree underpinning it
// but it seems to work
// no idea how feasible either of those is in safe/unsafe rust
#[derive(PartialEq, Eq)]
pub struct IntRangeSet {
    pub ordered_starts: Vec<i64>,
    // ranges keyed by start
    ranges: HashMap<i64, Range>,
}

impl IntRangeSet {
    pub fn new() -> IntRangeSet {
        return IntRangeSet {
            ordered_starts: vec![],
            ranges: HashMap::<i64, Range>::new(),
        };
    }

    pub fn len(&self) -> usize {
        return self.ranges.len();
    }

    pub fn size(&self) -> i64 {
        return self.ranges().fold(0, |acc, range| acc + range.size());
    }

    pub fn ranges<'a>(&'a self) -> Box<dyn 'a + Iterator<Item = &'a Range>> {
        return Box::new(self.ranges.values());
    }

    pub fn into_values(self) -> Vec<Range> {
        return self.ranges.into_values().collect();
    }

    fn find_start_index_for(&self, search_value: i64) -> Option<usize> {
        let mut lower_bound = 0;
        let mut upper_bound = self.ordered_starts.len();

        while lower_bound < upper_bound {
            let idx = (upper_bound - lower_bound) / 2 + lower_bound;

            let value_at_idx = self.ordered_starts[idx];
            if value_at_idx == search_value {
                return Some(idx);
            }
            if value_at_idx < search_value {
                // index is too low
                lower_bound = idx;
            } else {
                upper_bound = idx;
            }
        }

        return None;
    }

    pub fn merge(&mut self, other: IntRangeSet) {
        for range in other.into_values() {
            self.insert(range);
        }
    }

    // pub fn remove(&mut self, range: &Range) {
    //     if let Some(ordered_starts_idx) = self.find_start_index_for(range.start.value()) {
    //         self.ordered_starts.remove(ordered_starts_idx);
    //     }
    //     self.ranges.remove(&range.start.value());
    // }

    fn remove_by_idx(&mut self, start_idx: usize) {
        if start_idx >= self.ordered_starts.len() {
            return;
        }
        let start_val = self.ordered_starts[start_idx];
        self.ranges.remove(&start_val);
        self.ordered_starts.remove(start_idx);
    }

    pub fn insert(&mut self, new_range: Range) {
        let new_range = match new_range.is_default() {
            true => new_range,
            false => new_range.as_default(),
        };
        if self.ranges.get(&new_range.start.value()) == Some(&new_range) {
            return;
        }

        // println!("----INSERT----");
        // println!("Current set: {:?}", self);
        // println!("Inserting range: {:?}", new_range);
        // if !new_range.is_default() {
        //     new_range = new_range.as_default();
        // }

        let last_range_idx_below_start = self.find_last_start_idx_below(new_range.start.value());
        let last_range_idx_below_end = self.find_last_start_idx_below(new_range.end.value());

        let insertion_pos;
        let to_delete: Option<Deletion>;

        // no ranges with start before this range
        // => insert at start
        if last_range_idx_below_start.is_none() {
            insertion_pos = 0;
            let full_range;
            if last_range_idx_below_end.is_some() {
                let n_deletions = last_range_idx_below_end.unwrap();
                to_delete = Some(Deletion::new(0, n_deletions + 1));
                full_range = new_range
                    .continuous_union(
                        self.get_range_by_idx(n_deletions)
                            .expect("Range must exist"),
                    )
                    .expect("Ranges must overlap");
            } else {
                to_delete = None;
                full_range = new_range;
            }
            return self.do_insertion(full_range, insertion_pos, to_delete);
        }

        // exists range with start before this range
        // => check for overlap
        let last_range_idx_below_start = last_range_idx_below_start.expect("is some");
        let last_range_idx_below_end = last_range_idx_below_end
            .expect("if there's a range before the start, there must be one before the end");
        let mut spanned_ranges = if last_range_idx_below_start + 1 >= last_range_idx_below_end {
            0
        } else {
            last_range_idx_below_end - last_range_idx_below_start - 1
        };

        // println!("idx before start: {}", last_range_idx_below_start);
        // println!("idx before end: {}", last_range_idx_below_end);

        let last_range_before_start = self
            .get_range_by_idx(last_range_idx_below_start)
            .expect("range known to exist");

        let last_range_before_end = self
            .get_range_by_idx(last_range_idx_below_end)
            .expect("range known to exist");

        // println!("range before start: {:?}", last_range_before_start);
        // println!("range before end: {:?}", last_range_before_end);

        let overlaps_with_prev = last_range_before_start.contains(new_range.start.value());
        let overlaps_with_last = last_range_before_end.contains(new_range.end.value());

        let with_prev = new_range.continuous_union(last_range_before_start);

        let mut full_range;
        if with_prev.is_some() {
            // prev range overlaps with new_range
            // => insert at prev range position
            // => union with new_range
            insertion_pos = last_range_idx_below_start;
            full_range = with_prev.expect("already checked for overlap");
            spanned_ranges += 1;
        } else {
            insertion_pos = last_range_idx_below_start + 1;
            full_range = new_range;
        }

        if last_range_idx_below_start != last_range_idx_below_end {
            let with_last = full_range.continuous_union(last_range_before_end);
            if with_last.is_some() {
                full_range = with_last.expect("Already checked for overlap");
                spanned_ranges += 1;
            }
        }

        // println!("insertion position: {}", insertion_pos);
        // println!("delete n ranges: {}", spanned_ranges);

        // if overlaps_with_last {
        //     // last range overlaps with new_range
        //     // => union with new_range
        //     full_range = full_range
        //         .continuous_union(last_range_before_end)
        //         .expect("Already checked for overlap");
        // }
        to_delete = Some(Deletion::new(insertion_pos, spanned_ranges));

        return self.do_insertion(full_range, insertion_pos, to_delete);
    }

    fn do_insertion(
        &mut self,
        new_range: Range,
        insertion_position: usize,
        deletion: Option<Deletion>,
    ) {
        if let Some(deletion_op) = deletion {
            for deletion_idx in
                deletion_op.start_idx..(deletion_op.start_idx + deletion_op.n_deletions)
            {
                self.remove_by_idx(deletion_op.start_idx);
            }
            // self.ordered_starts
            //     .remove(deletion_op.start_idx, deletion_op.n_deletions);
        }
        self.ordered_starts
            .insert(insertion_position, new_range.start.value());
        self.ranges.insert(new_range.start.value(), new_range);
        // println!("After insertion: {:?}", self);
    }

    fn get_range_by_idx(&self, start_idx: usize) -> Option<&Range> {
        return self
            .ordered_starts
            .get(start_idx)
            .and_then(|start_value| self.ranges.get(start_value));
    }

    fn find_last_start_idx_below(&self, search_value: i64) -> Option<usize> {
        if self.ordered_starts.len() == 0 || self.ordered_starts[0] > search_value {
            return None;
        }

        let mut lower_bound = 0;
        let mut upper_bound = self.ordered_starts.len();

        while lower_bound < upper_bound {
            // println!("{}-{}", lower_bound, upper_bound);
            let idx = (upper_bound - lower_bound) / 2 + lower_bound;
            let value_at_idx = self.ordered_starts[idx];

            let next_value = self.ordered_starts.get(idx + 1);

            if value_at_idx <= search_value + 1 && next_value.is_none_or(|&nv| nv > search_value) {
                return Some(idx);
            }

            if value_at_idx < search_value {
                // index is too low
                lower_bound = idx;
            } else {
                upper_bound = idx;
            }
        }

        return None;
    }

    // fn find_next_start_idx_above (&self, search_value: i64)

    // pub fn insert(&mut self, new_range: Range) {
    //     let mut insertions = vec![];
    //     let mut removals = vec![];

    //     let mut range_keys = self.ranges.keys().map(|v| *v).collect::<Vec<_>>();
    //     range_keys.sort_by(|k1, k2| {
    //         let cmp0 = k1.0.cmp(&k2.0);
    //         if cmp0 != Ordering::Equal {
    //             return cmp0;
    //         }
    //         return k1.1.cmp(&k2.1);
    //     });

    //     self.insert_(new_range, &range_keys, 0, &mut insertions, &mut removals);

    //     for removal in removals {
    //         self.ranges.remove(&(removal.start, removal.end));
    //     }
    //     for insertion in insertions {
    //         self.ranges
    //             .insert((insertion.start, insertion.end), insertion);
    //     }
    // }

    // pub fn insert_(
    //     &mut self,
    //     new_range: Range,
    //     range_keys: &Vec<(i64, i64)>,
    //     current_key_idx: usize,
    //     insertions: &mut Vec<Range>,
    //     removals: &mut Vec<Range>,
    //     // key_iter: &mut SliceIter<(i64, i64)>,
    // ) {
    //     let mut inserted = false;
    //     for (key_idx, range_key) in range_keys[current_key_idx..].iter().enumerate() {
    //         let current_range = self.ranges.get(range_key).expect("must be set");
    //         if let Some(union) = current_range.union(&new_range) {
    //             // let c = current_range.clone();
    //             // insertions.push(union);
    //             removals.push(current_range.clone());
    //             self.insert_(
    //                 union,
    //                 range_keys,
    //                 key_idx + 1,
    //                 insertions,
    //                 removals,
    //                 // key_iter,
    //             );
    //             inserted = true;
    //         }
    //     }

    //     if !inserted {
    //         insertions.push(new_range);
    //     }
    // }

    pub fn print_ranges(&self) {
        println!("{:?}", self.ranges);
    }
}

struct Deletion {
    start_idx: usize,
    n_deletions: usize,
}

impl Deletion {
    fn new(start_idx: usize, n_deletions: usize) -> Deletion {
        return Deletion {
            start_idx,
            n_deletions,
        };
    }
}

impl Debug for IntRangeSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{:?}",
            self.ordered_starts
                .iter()
                .map(|v| self.ranges.get(v))
                .collect::<Option<Vec<_>>>()
                .unwrap()
        )
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn should_add_single_range() {
        let mut set = IntRangeSet::new();

        set.insert(Range::new(0, 1));
        let mut expected_ranges = HashMap::new();
        expected_ranges.insert(0, Range::new(0, 1));

        assert_eq!(set.ordered_starts, vec![0]);
        assert_eq!(set.ranges, expected_ranges);
    }

    #[test]
    fn should_combine_two_overlapping_ranges() {
        let mut set = IntRangeSet::new();

        set.insert(Range::new(0, 2));
        set.insert(Range::new(1, 3));

        let mut expected_ranges = HashMap::new();
        expected_ranges.insert(0, Range::new(0, 3));

        assert_eq!(set.ordered_starts, vec![0]);
        assert_eq!(set.ranges, expected_ranges);
    }

    #[test]
    fn should_combine_three_overlapping_ranges() {
        let mut set = IntRangeSet::new();

        set.insert(Range::new(0, 2));
        set.insert(Range::new(4, 6));
        set.insert(Range::new(1, 4));

        let mut expected_ranges = HashMap::new();
        expected_ranges.insert(0, Range::new(0, 6));

        assert_eq!(set.ordered_starts, vec![0]);
        assert_eq!(set.ranges, expected_ranges);
    }

    #[test]
    fn should_add_many_disjoint_ranges() {
        let mut set = IntRangeSet::new();

        set.insert(Range::new(0, 2));
        set.insert(Range::new(3, 5));
        set.insert(Range::new(6, 6));
        set.insert(Range::new(7, 10));
        set.insert(Range::new(11, 20));
        set.insert(Range::new(25, 100));

        let mut expected_ranges = HashMap::new();
        expected_ranges.insert(0, Range::new(0, 2));
        expected_ranges.insert(3, Range::new(3, 5));
        expected_ranges.insert(6, Range::new(6, 6));
        expected_ranges.insert(7, Range::new(7, 10));
        expected_ranges.insert(11, Range::new(11, 20));
        expected_ranges.insert(25, Range::new(25, 100));

        assert_eq!(set.ordered_starts, vec![0, 3, 6, 7, 11, 25]);
        assert_eq!(set.ranges, expected_ranges);
    }

    #[test]
    fn should_combine_many_disjoint_ranges() {
        let mut set = IntRangeSet::new();

        set.insert(Range::new(0, 2));
        set.insert(Range::new(3, 5));
        set.insert(Range::new(6, 6));
        set.insert(Range::new(7, 10));
        set.insert(Range::new(11, 20));
        set.insert(Range::new(25, 100));

        set.insert(Range::new(4, 17));

        let mut expected_ranges = HashMap::new();
        expected_ranges.insert(0, Range::new(0, 2));
        expected_ranges.insert(3, Range::new(3, 20));
        expected_ranges.insert(25, Range::new(25, 100));

        assert_eq!(set.ordered_starts, vec![0, 3, 25]);
        assert_eq!(set.ranges, expected_ranges);
    }

    #[test]
    fn should_add_several_ranges() {
        let mut range_set = IntRangeSet::new();

        range_set.insert(Range::new(1031, 1032));
        assert_eq!(range_set.ordered_starts, vec![1031]);
        range_set.insert(Range::new(1052, 1053));
        assert_eq!(range_set.ordered_starts, vec![1031, 1052]);
        range_set.insert(Range::new(1048, 1050));
        assert_eq!(range_set.ordered_starts, vec![1031, 1048, 1052]);
        range_set.insert(Range::new(1040, 1042));
        assert_eq!(range_set.ordered_starts, vec![1031, 1040, 1048, 1052]);
        range_set.insert(Range::new(1034, 1036));
        assert_eq!(range_set.ordered_starts, vec![1031, 1034, 1040, 1048, 1052]);
        range_set.insert(Range::new(1042, 1044));
        assert_eq!(range_set.ordered_starts, vec![1031, 1034, 1040, 1048, 1052]);
    }
}

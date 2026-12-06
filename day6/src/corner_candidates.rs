use std::{collections::HashSet, println};

#[derive(Debug)]
pub struct CornerCandidates {
    pub corner_id: i32,
    pub x_candidates: HashSet<i32>,
    pub y_candidates: HashSet<i32>,
}

impl CornerCandidates {
    pub fn new(corner_id: i32) -> Self {
        return CornerCandidates {
            corner_id: corner_id,
            x_candidates: HashSet::new(),
            y_candidates: HashSet::new(),
        };
    }

    pub fn solve(candidate_list: &Vec<CornerCandidates>) -> Option<(i32, i32)> {
        if candidate_list.len() == 0 {
            return None;
        }
        let corner_idx = candidate_list[0].corner_id;

        if candidate_list
            .iter()
            .any(|candidate| candidate.corner_id != corner_idx)
        {
            return None;
        }

        let mut x_candidates = candidate_list[0].x_candidates.clone();
        let mut y_candidates = candidate_list[0].y_candidates.clone();

        for candidates in candidate_list {
            x_candidates = x_candidates
                .intersection(&candidates.x_candidates)
                .map(|i| *i)
                .collect();

            y_candidates = y_candidates
                .intersection(&candidates.y_candidates)
                .map(|i| *i)
                .collect();
        }

        if x_candidates.len() != 1 || y_candidates.len() != 1 {
            println!("Unable to solve, left with candidates:");
            println!("x: {:?}", x_candidates);
            println!("y: {:?}", y_candidates);

            return None;
        }

        return Some((
            *x_candidates.iter().next().unwrap(),
            *y_candidates.iter().next().unwrap(),
        ));
    }
}

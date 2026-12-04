use std::collections::HashMap;
use crate::{AOCHelper, Part};

const HELPER: AOCHelper = AOCHelper { year: 2026, day: 1 };

pub fn main() {
    let data = HELPER.get_data();
    HELPER.print_result(Part::One, part_1(&data));
    HELPER.print_result(Part::Two, part_2(&data));
}

fn part_1(data: &str) -> i64 {
    let mut counts: HashMap<u32, u32> = HashMap::new();
    data.lines().for_each(|s| {
        let n = s.parse::<u32>().unwrap();
        *counts.entry(n).or_insert(0) += 1;
    });
    let mut top = counts.iter().collect::<Vec<(&u32, &u32)>>();
    top.sort_by(|a, b| b.1.cmp(a.1));

    (top[0].0 * top[1].0 * top[2].0) as i64
}

fn part_2(data: &str) -> i64 {
    let mut counts: HashMap<u32, u32> = HashMap::new();
    data.lines().for_each(|s| {
        let n = s.parse::<u32>().unwrap();
        *counts.entry(n).or_insert(0) += 1;
    });
    let mut top = counts.iter().collect::<Vec<(&u32, &u32)>>();
    top.sort_by(|a, b| a.1.cmp(b.1));
    (top[0].0 * top[1].0 * top[2].0) as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {

        let result = part_1(&HELPER.get_test_data()[0]);
        assert_eq!(result, 186276);
    }

    #[test]
    fn test_part_2() {

        let result = part_2(&HELPER.get_test_data()[0]);
        assert_eq!(result, 193050);
    }
}
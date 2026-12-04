use std::collections::HashMap;
use crate::{AOCHelper, Part};

const HELPER: AOCHelper = AOCHelper { year: 2026, day: 3 };

pub fn main() {
    let data = HELPER.get_data();
    HELPER.print_result(Part::One, part_1(&data));
    HELPER.print_result(Part::Two, part_2(&data));
}

fn part_1(data: &str) -> i64 {
    todo!()
}

fn part_2(data: &str) -> i64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let data = HELPER.get_test_data();
        assert_eq!(part_1(&data[0]), 1);
        assert_eq!(part_1(&data[1]), 1);
        assert_eq!(part_1(&data[2]), 1);
        assert_eq!(part_1(&data[3]), 1);
        assert_eq!(part_1(&data[4]), 2);
        assert_eq!(part_1(&data[5]), 2);
        assert_eq!(part_1(&data[6]), 2);
        assert_eq!(part_1(&data[7]), 2);
        assert_eq!(part_1(&data[8]), 5);
        assert_eq!(part_1(&data[9]), 30);
    }

    #[test]
    fn test_part_2() {
        let data = HELPER.get_test_data();
        todo!()
    }
}
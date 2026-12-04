use std::cmp::max;
use std::collections::{HashMap, HashSet};
use crate::{AOCHelper, Part};

const HELPER: AOCHelper = AOCHelper { year: 2026, day: 3 };

pub fn main() {
    let data = HELPER.get_data();
    HELPER.print_result(Part::One, part_1(&data));
    // HELPER.print_result(Part::Two, part_2(&data));
}

fn part_1(data: &str) -> i64 {
    let mut first: Vec<(usize, usize)> = Vec::new();
    let mut map: HashMap<usize, HashSet<usize>> = HashMap::new();

    let max_size = max(data.lines().next().unwrap().len(), data.lines().count());

    for (line_idx, line) in data.lines().enumerate() {
        for (idx, char) in line.chars().enumerate() {
            if char == '#' {
                first.push((idx, line_idx));
                if let Some(l) = map.get_mut(&line_idx) {
                    l.insert(idx);
                } else {
                    map.insert(line_idx, HashSet::from([idx]));
                };
            }
        }
    }

    let mut counter: i64 = 0;

    for (x, y) in first {
        for i in 1..max_size {
            let row = y + i;
            let column = x + i;
            // Same row
            if map.get(&y).is_some() && map.get(&y).unwrap().contains(&column)
                // Same column
                && map.get(&row).is_some() && map.get(&row).unwrap().contains(&x)
                // bottom right
                && map.get(&row).unwrap().contains(&column) {
                counter += 1;
            }
        }
    }

    counter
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
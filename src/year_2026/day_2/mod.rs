use std::cmp::PartialEq;
use std::collections::HashMap;
use crate::{AOCHelper, Part};

const HELPER: AOCHelper = AOCHelper { year: 2026, day: 2 };

pub fn main() {
    let data = HELPER.get_data();
    HELPER.print_result(Part::One, part_1(&data));
    HELPER.print_result(Part::Two, part_2(&data));
}

#[derive(PartialEq, Copy, Clone)]
#[repr(u8)]
enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5
}

impl Waypoint {
    fn distance_to_next(&self, waypoint: Waypoint) -> u32 {
        if self == &waypoint {
            return 6;
        }

        let s = *self as u32;
        let w = waypoint as u32;

        (w + 6 - s) % 6
    }
}

impl TryFrom<char> for Waypoint {
    type Error = &'static str;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err("No")
        }
    }
}

fn part_1(data: &str) -> i64 {
    let mut sum = 0;
    let mut prev = Waypoint::Red;
    for char in data.chars() {
        let c = Waypoint::try_from(char).unwrap();
        sum += prev.distance_to_next(c);
        prev = c;
}

    sum as i64
}

fn part_2(data: &str) -> i64 {
    let mut d: Vec<char> = data.chars().collect();
    let order: HashMap<char, u8> = [('r', 5), ('v', 4), ('b', 3), ('g', 2), ('y', 1), ('o', 0)].iter().cloned().collect();
    d.sort_by(|a, b| order.get(b).cmp(&order.get(a)));
    part_1(&d.iter().collect::<String>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let data = HELPER.get_test_data();
        assert_eq!(part_1(&data[0]), 16);
        assert_eq!(part_1(&data[1]), 11);
        assert_eq!(part_1(&data[2]), 30);
        assert_eq!(part_1(&data[3]), 35);
    }

    #[test]
    fn test_part_2() {
        let data = HELPER.get_test_data();
        assert_eq!(part_2(&data[4]), 32);
        assert_eq!(part_2(&data[5]), 33);
        assert_eq!(part_2(&data[6]), 55);
        assert_eq!(part_2(&data[7]), 103);
    }
}
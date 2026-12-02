use std::collections::HashMap;
use std::iter::Map;
use crate::get_data;

pub fn main() {
    part_1();
    part_2();
}

pub fn part_1() {
    let data = get_data(2026, 1);
    let mut counts: HashMap<u32, u32> = HashMap::new();
    data.lines().for_each(|s| {
        let n = s.parse::<u32>().unwrap();
        *counts.entry(n).or_insert(0) += 1;
    });
    let mut top = counts.iter().collect::<Vec<(&u32, &u32)>>();
    top.sort_by(|a, b| b.1.cmp(a.1));
    println!("Day 1, part 1: {}", top[0].0 * top[1].0 * top[2].0)
}

pub fn part_2() {
    let data = get_data(2026, 1);
    let mut counts: HashMap<u32, u32> = HashMap::new();
    data.lines().for_each(|s| {
        let n = s.parse::<u32>().unwrap();
        *counts.entry(n).or_insert(0) += 1;
    });
    let mut top = counts.iter().collect::<Vec<(&u32, &u32)>>();
    top.sort_by(|a, b| a.1.cmp(b.1));
    println!("Day 1, part 2: {}", top[0].0 * top[1].0 * top[2].0)
}
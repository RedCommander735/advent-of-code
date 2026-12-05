use std::cmp::max;
use std::collections::{HashMap, HashSet};
use crate::{AOCHelper, Part};

const HELPER: AOCHelper = AOCHelper { year: 2026, day: 3 };

pub fn main() {
    let data = HELPER.get_data();
    HELPER.print_result(Part::One, part_1(&data));
    HELPER.print_result(Part::Two, part_2(&data));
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

    for (ux, uy) in first {
        let x = ux as isize;
        let y = uy as isize;
        for ui in 1..max_size {
            let i = ui as isize;
            let row = y + i;
            let column = x + i;

            for j in 0..i {

                let ubottom_left = (x - j, row - j);
                let ubottom_right = (column - j * 2, row);
                let utop_right = (column - j, y + j);

                if ubottom_left.0 < 0 || ubottom_left.1 < 0 || ubottom_right.0 < 0 || ubottom_right.1 < 0 || utop_right.0 < 0 || utop_right.1 < 0 ||
                    ubottom_left.0 >= max_size as isize || ubottom_left.1 >= max_size as isize || ubottom_right.0 >= max_size as isize || ubottom_right.1 >= max_size as isize || utop_right.0 >= max_size as isize || utop_right.1 >= max_size as isize {
                    continue
                }

                let bottom_left = (ubottom_left.0 as usize, ubottom_left.1 as usize);
                let bottom_right = (ubottom_right.0 as usize, ubottom_right.1 as usize);
                let top_right = (utop_right.0 as usize, utop_right.1 as usize);

                if map.get(&bottom_left.1).is_some() && map.get(&bottom_left.1).unwrap().contains(&bottom_left.0)
                    && map.get(&top_right.1).is_some() && map.get(&top_right.1).unwrap().contains(&top_right.0)
                    && map.get(&bottom_right.1).is_some() && map.get(&bottom_right.1).unwrap().contains(&bottom_right.0) {
                    counter += 1;
                    // visualize_corner_indecies(bottom_left, top_right, bottom_right, data)
                }
            }
        }
    }

    counter
}

fn visualize_corner_indecies(bl: (usize, usize), tr: (usize, usize), br: (usize, usize), data: &str) {
    let mut vis = data.lines().map(|x| {x.to_string()}).collect::<Vec<String>>();
    replace_char_at(&mut vis[bl.1], bl.0, '*');
    replace_char_at(&mut vis[br.1], br.0, '*');
    replace_char_at(&mut vis[tr.1], tr.0, '*');

    let s: String = vis.iter().map(|x| { x.chars().flat_map(|c| [c, ' ']).collect::<String>().to_owned() + "\n" }).fold("".to_string(), |s, x| {
        s + &x
    });

    println!("{s}\n -----------------------\n");
}

fn replace_char_at(s: &mut String, char_idx: usize, replacement: char) -> bool {
    let mut chars = s.char_indices();

    let Some((start, ch)) = chars.nth(char_idx) else {
        return false; // index out of bounds
    };

    let end = start + ch.len_utf8();
    let mut buf = [0u8; 4];
    s.replace_range(start..end, replacement.encode_utf8(&mut buf));
    true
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
        assert_eq!(part_2(&data[0]), 1);
        assert_eq!(part_2(&data[11]), 1);
        assert_eq!(part_2(&data[12]), 1);
        assert_eq!(part_2(&data[13]), 6);
        assert_eq!(part_2(&data[14]), 6);
        assert_eq!(part_2(&data[15]), 5);
        assert_eq!(part_2(&data[16]), 196);
    }
}
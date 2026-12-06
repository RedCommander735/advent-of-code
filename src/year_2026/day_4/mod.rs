use std::cmp::max;
use std::collections::{HashMap, HashSet};
use regex::{Regex, RegexBuilder};
use crate::{AOCHelper, Part};

const HELPER: AOCHelper = AOCHelper { year: 2026, day: 4 };

pub fn main() {
    let data = HELPER.get_data();
    // HELPER.print_result(Part::One, part_1(&data));
    HELPER.print_result(Part::Two, part_2(&data));
}

struct Code {
    exp: Regex,
    len: usize,
    done: bool
}

fn part_1(data: &str) -> i64 {
    let mut codes: Vec<Code> = Vec::new();

    let chars = ['r', 'v', 'b', 'g', 'y', 'o'];
    let mut max_len = 0;

    for line in data.lines() {
        let exp = RegexBuilder::new(&("^".to_string() + &line.replace("?", ".") + "$"))
            .size_limit(64 * 1024 * 1024) // 64 MiB
            .dfa_size_limit(64 * 1024 * 1024)
            .build();
        if exp.is_err() {
            println!("{:?}", exp.err().unwrap());
            panic!()
        }
        codes.push(Code { exp: exp.unwrap(), len: line.len(), done: false });
        if line.len() > max_len { max_len = line.len() }
    }

    println!("Max length: {max_len}");

    let mut prev_iteration: Vec<String> = vec!["r".to_string(), "v".to_string(), "b".to_string(), "g".to_string(), "y".to_string(), "o".to_string()];
    let mut inst_len = 1;

    let mut acc = 0;
    while inst_len <= max_len {
        println!("Instruction length: {inst_len}");
        for s in &prev_iteration {
            for code in &mut codes {
                if code.done { continue }
                let r = (code.len as f32 / inst_len as f32).ceil() as usize;
                if code.exp.is_match(&s.repeat(r)[..code.len]) {
                    acc += inst_len;
                    code.done = true;
                }
            }
        }

        let mut next: Vec<String> = Vec::new();

        for s in prev_iteration {
            for char in chars {
                next.push(format!("{s}{char}"))
            }
        }

        prev_iteration = next;
        inst_len += 1;

    }

    acc as i64
}

fn part_2(data: &str) -> i64 {
    let data = data.replace("\n", "");

    let chars = ['r', 'v', 'b', 'g', 'y', 'o'];
    let pattern: &[u8] = data.as_bytes();

    let max_len = pattern.len();
    println!("Max length: {max_len}");

    let mut expected = vec![0u8; max_len.max(1)];

    for m in 1..=max_len {
        println!("Instruction length: {m}");
        let slot_char = &mut expected[..m];
        slot_char.fill(0);

        let valid = {
            let mut ret = true;
            for (i, &b) in pattern.iter().enumerate() {
                if b == b'?' {
                    continue;
                }
                let k = i % m;
                if slot_char[k] == 0 {
                    slot_char[k] = b;
                } else if slot_char[k] != b {
                    ret = false
                }
            }

            ret
        };

        if valid {
            return m as i64;
        }
    }

    -1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let data = HELPER.get_test_data();
        assert_eq!(part_1(&data[0]), 16);
    }

    #[test]
    fn test_part_2() {
        let data = HELPER.get_test_data();
        assert_eq!(part_2(&data[1]), 16);
    }
}
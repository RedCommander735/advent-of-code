use std::collections::HashSet;
use crate::{AOCHelper, Part};

const HELPER: AOCHelper = AOCHelper { year: 2026, day: 5 };

pub fn main() {
    let data = HELPER.get_data();
    HELPER.print_result(Part::One, part_1(&data));
    // HELPER.print_result(Part::Two, part_2(&data));
}

#[derive(Eq, PartialEq, Hash, Ord, PartialOrd)]
enum Button {
    Number(String),
    Multiply(u32),
    Divide(u32),
    Map(String, String, bool),
    Oct,
    Back,
    None
}

impl Button {
    fn apply_to(&self, s: &str) -> String {
        match self {
            Button::Number(num) => {
                if s == "0" {
                    format!("{num}")
                } else {
                    format!("{s}{num}")
                }
            }
            Button::Multiply(num) => format!("{}", s.parse::<u32>().unwrap() * num),
            Button::Divide(num) => format!("{}", s.parse::<u32>().unwrap() / num),
            Button::Map(from, to, _) => s.replace(from, to),
            Button::Oct => {
                let num = u32::from_str_radix(&s, 8).unwrap();
                format!("{num}")
            }
            Button::Back => s[..s.len()-1].to_string(),
            Button::None => s.to_string()
        }
    }
}

fn parse_buttons(s: &str) -> Button {
    let s = &s[1..s.len()-1];
    if s.len() == 1 {
        Button::Number(s.to_string())
    } else {
        let c: Vec<char> = s.chars().collect();
        match c[0] {
            '*' => Button::Multiply(s[1..].parse::<u32>().unwrap()),
            '/' => Button::Divide(s[1..].parse::<u32>().unwrap()),
            'o' => Button::Oct,
            'b' => Button::Back,
            _ => {
                let mut nums = s.split("->");
                let from = nums.next().unwrap();
                let to = nums.next().unwrap();
                Button::Map(from.to_string(), to.to_string(), from == "0")
            }
        }
    }
}

fn part_1(data: &str) -> i64 {
    let mut btns: Vec<Button> =  data.split(" ").map(parse_buttons).collect();
    btns.push(Button::None);

    let mut acc: u32 = 0;

    let mut combs: HashSet<Vec<&Button>> = HashSet::new();

    for btn in &btns {
        if !(matches!(btn, Button::Number(_)) || matches!(btn, Button::Map(_, _, true))) {
            continue
        }
        for btn2 in &btns {
            for btn3 in &btns {
                let mut vec = vec![btn, btn2, btn3];
                vec.sort();
                combs.insert(vec);
            }
        }
    }

    for comb in combs {
        let mut base = "0".to_string();
        comb.iter().for_each(|elem| {base = elem.apply_to(&base) });
        acc += base.parse::<u32>().unwrap()
    }

    acc as i64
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
        assert_eq!(part_1(&data[0]), 4268);
    }

    #[test]
    fn test_part_2() {
        let data = HELPER.get_test_data();
        assert_eq!(part_2(&data[1]), 16);
    }
}
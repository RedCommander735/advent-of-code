use std::{env, fs};
use std::fmt::{Display, Formatter};

mod year_2026;

fn main() {
    year_2026::main()
}

enum Part {
    One,
    Two
}

impl Display for Part {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Part::One => write!(f, "1"),
            Part::Two => write!(f, "2"),
        }
    }
}


struct AOCHelper {
    year: u16,
    day: u8
}

impl AOCHelper {
    fn print_result(&self, part: Part, result: i64) {
        println!("{}, Day {}, part {}: {}", self.year, self.day, part, result)
    }

    fn get_data(&self) -> String {
        let mut path = env::current_dir().unwrap();
        path.push(format!("src/year_{}/day_{}/problem", self.year, self.day));

        let output = match path.to_str() {
            None => panic!("path is not a valid UTF-8 sequence"),
            Some(s) => fs::read_to_string(s).unwrap()
        };

        output
    }

    fn get_test_data(&self) -> Vec<String> {
        let mut path = env::current_dir().unwrap();
        path.push(format!("src/year_{}/day_{}/test/", self.year, self.day));

        let mut output = match path.to_str() {
            None => panic!("path is not a valid UTF-8 sequence"),
            // TODO Sort entries by name before access
            Some(s) => fs::read_dir(s).unwrap().map(|entry| {
                let e = entry.unwrap();
                let path = e.path();
                let num = e.file_name().into_string().unwrap().parse::<u32>().unwrap();
                (num, fs::read_to_string(path).unwrap())
            }).collect::<Vec<(u32, String)>>()
        };

        output.sort_by(|(a, _), (b, _)| { a.cmp(b) });

        let output = output.iter().map(|(_, entry)| {entry.clone()}).collect();
        
        output
    }
}

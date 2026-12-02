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

    fn get_data(&self, test: bool) -> String {
        // ureq::get(format!("https://adventofcode.com/{year}/day/{day}/input"))
        //    .call().unwrap()
        //    .body_mut()
        //    .read_to_string().unwrap()

        let mut path = env::current_dir().unwrap();
        if test {
            path.push(format!("src/year_{}/day_{}/test", self.year, self.day));
        } else {
            path.push(format!("src/year_{}/day_{}/problem", self.year, self.day));
        }

        let output = match path.to_str() {
            None => panic!("path is not a valid UTF-8 sequence"),
            Some(s) => fs::read_to_string(s).unwrap()
        };

        output
    }
}

use std::{env, fs};

mod year_2026;

fn main() {
    year_2026::main()
}

fn get_data(year: u16, day: u8) -> String {
     // ureq::get(format!("https://adventofcode.com/{year}/day/{day}/input"))
     //    .call().unwrap()
     //    .body_mut()
     //    .read_to_string().unwrap()

    let mut path = env::current_dir().unwrap();
    path.push(format!("src/year_{year}/day_{day}/problem"));

    let output = match path.to_str() {
        None => panic!("path is not a valid UTF-8 sequence"),
        Some(s) => fs::read_to_string(s).unwrap()
    };

    output
}

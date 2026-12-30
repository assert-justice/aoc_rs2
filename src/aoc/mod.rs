use core::panic;

mod y2020;
mod y2021;
mod y2024;
mod y2026;
pub fn run(year: i32, day: i32, part: i32, input: &str){
    match year {
        2020 => y2020::run(day, part, input),
        2021 => y2021::run(day, part, input),
        2024 => y2024::run(day, part, input),
        2026 => y2026::run(day, part, input),
        _ => panic!("bad year"),
    }
}

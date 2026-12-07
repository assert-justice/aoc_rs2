use core::panic;

mod d10;
mod d11;
mod d12;
mod d14;
mod d15;
mod d16;
mod d17;
mod d18;

pub fn run(day: i32, part: i32, input: &str){
    match day {
        10 => d10::run(part, input),
        11 => d11::run(part, input),
        12 => d12::run(part, input),
        14 => d14::run(part, input),
        15 => d15::run(part, input),
        16 => d16::run(part, input),
        17 => d17::run(part, input),
        18 => d18::run(part, input),
        _ => panic!("bad day"),
    }
}

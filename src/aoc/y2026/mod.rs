use core::panic;

mod d01;
mod d02;
mod d03;
mod d04;
mod d05;
mod d06;
mod d07;
mod d08;
mod d10;
mod d11;
mod d12;

pub fn run(day: i32, part: i32, input: &str){
    match day {
        1 => d01::run(part, input),
        2 => d02::run(part, input),
        3 => d03::run(part, input),
        4 => d04::run(part, input),
        5 => d05::run(part, input),
        6 => d06::run(part, input),
        7 => d07::run(part, input),
        8 => d08::run(part, input),
        10 => d10::run(part, input),
        11 => d11::run(part, input),
        12 => d12::run(part, input),
        _ => panic!("bad day"),
    }
}

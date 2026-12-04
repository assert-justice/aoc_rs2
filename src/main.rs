#![allow(unused, dead_code)]

use std::{env::args, fs, println};
pub mod sd;
pub mod aoc;
pub mod char_grid;

fn main() {
    let mut ag = args();
    let len = ag.len();
    if len == 1{
        println!("advent of code in rust. again.");
        return;
    }
    if len < 3{
        println!("wrong number of arguments, expected year and day");
        return;
    }
    ag.next(); // consume exe path
    let year = ag.next().unwrap().parse::<i32>().unwrap();
    let day = ag.next().unwrap().parse::<i32>().unwrap();
    let mut part = 0;
    if let Some(s) = ag.next() {
        part = s.parse::<i32>().unwrap();
    }
    let input = fs::read_to_string("./input.txt").unwrap();
    aoc::run(year, day, part, &input);
}

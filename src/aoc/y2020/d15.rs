use std::{collections::HashMap, println};

use crate::sd::scanner::{Scanner, str_scanner::StrScanner};

fn pt1(input: &str){
    let mut scanner = StrScanner::new(input);
    let mut mem = HashMap::new();
    let mut next = 0;
    let mut turn = 1;
    while let Some(val) = scanner.match_i64() {
        scanner.match_char(',');
        mem.insert(val, turn);
        turn += 1;
    }
    
    while turn < 2020 {
        let temp = if let Some(last_spoken) = mem.get(&next) {
            turn - last_spoken
        }
        else {0};
        mem.insert(next, turn);
        next = temp;
        turn += 1;
    }
    println!("{next}");
}
fn pt2(input: &str){
    let mut scanner = StrScanner::new(input);
    let mut mem = HashMap::new();
    let mut next = 0;
    let mut turn = 1;
    while let Some(val) = scanner.match_i64() {
        scanner.match_char(',');
        mem.insert(val, turn);
        turn += 1;
    }
    println!("(hold on a minute)");
    while turn < 30_000_000 {
        let temp = if let Some(last_spoken) = mem.get(&next) {
            turn - last_spoken
        }
        else {0};
        mem.insert(next, turn);
        next = temp;
        turn += 1;
    }
    println!("{next}");
}

pub fn run(part: i32, input:&str){
    if part == 1 {pt1(input);}
    else if part == 2 {pt2(input);}
    else{
        pt1(input);
        pt2(input);
    }
}

use std::{collections::VecDeque, iter::Skip, println};

use crate::sd::scanner::{Scanner, str_scanner::StrScanner};

fn pt1(input: &str){
    let mut scanner = StrScanner::new(input);
    let mut prev = scanner.match_i64().unwrap();
    let mut ans = 0;
    loop {
        scanner.skip();
        if let Some(val) = scanner.match_i64() {
            if val > prev {ans += 1;}
            prev = val;
        }
        else {break;}
    }
    println!("ans: {ans}");
}
fn pt2(input: &str){
    let mut scanner = StrScanner::new(input);
    let mut queue = VecDeque::new();
    queue.push_back(scanner.match_i64().unwrap());
    scanner.skip();
    queue.push_back(scanner.match_i64().unwrap());
    scanner.skip();
    queue.push_back(scanner.match_i64().unwrap());
    let mut prev_sum: i64 = queue.iter().sum();
    let mut ans = 0;
    loop {
        scanner.skip();
        if let Some(val) = scanner.match_i64() {
            queue.pop_front();
            queue.push_back(val);
            let sum = queue.iter().sum();
            if sum > prev_sum {ans += 1;}
            prev_sum = sum;
        }
        else {break;}
    }
    println!("ans: {ans}");
}

pub fn run(part: i32, input:&str){
    if part == 1 {pt1(input);}
    else if part == 2 {pt2(input);}
    else{
        pt1(input);
        pt2(input);
    }
}
use std::println;

use crate::sd::scanner::{Scanner, str_scanner::StrScanner};

fn pt1(input: &str){
    let mut scanner = StrScanner::new(input);
    let mut pos = 0;
    let mut depth = 0;
    loop {
        scanner.skip();
        if scanner.match_str("forward"){
            scanner.skip();
            pos += scanner.match_i64().unwrap();
        }
        else if(scanner.match_str("up")){
            scanner.skip();
            depth -= scanner.match_i64().unwrap();
        }
        else if(scanner.match_str("down")){
            scanner.skip();
            depth += scanner.match_i64().unwrap();
        }
        else {break;}
    }
    println!("ans: {}", pos * depth);
}
fn pt2(input: &str){
    let mut scanner = StrScanner::new(input);
    let mut pos = 0;
    let mut depth = 0;
    let mut aim = 0;
    loop {
        scanner.skip();
        if scanner.match_str("forward"){
            scanner.skip();
            let val = scanner.match_i64().unwrap();
            pos += val;
            depth += aim * val;
        }
        else if(scanner.match_str("up")){
            scanner.skip();
            aim -= scanner.match_i64().unwrap();
        }
        else if(scanner.match_str("down")){
            scanner.skip();
            aim += scanner.match_i64().unwrap();
        }
        else {break;}
    }
    println!("ans: {}", pos * depth);
}

pub fn run(part: i32, input:&str){
    if part == 1 {pt1(input);}
    else if part == 2 {pt2(input);}
    else{
        pt1(input);
        pt2(input);
    }
}

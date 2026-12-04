use std::{collections::HashMap, println};

use crate::sd::scanner::{Scanner, str_scanner::StrScanner};

fn pt1(input: &str){
    let mut scanner = StrScanner::new(input);
    let mut count: HashMap<i64, i32> = HashMap::new();
    while let Some(val) = scanner.match_i64() {
        if let Some(f) = count.get(&val) {
            count.insert(val, f + 1);
        }
        else {count.insert(val, 1);}
        scanner.skip();
    }
    let mut freq = Vec::new();
    for (val, c) in &count{
        freq.push((*val, *c));
    }
    freq.sort_by(|a,b| b.1.cmp(&a.1));
    let ans = freq[0].0 * freq[1].0 * freq[2].0;
    println!("pt1 ans: {ans}");
}
fn pt2(input: &str){
    let mut scanner = StrScanner::new(input);
    let mut count: HashMap<i64, i32> = HashMap::new();
    while let Some(val) = scanner.match_i64() {
        if let Some(f) = count.get(&val) {
            count.insert(val, f + 1);
        }
        else {count.insert(val, 1);}
        scanner.skip();
    }
    let mut freq = Vec::new();
    for (val, c) in &count{
        freq.push((*val, *c));
    }
    freq.sort_by(|a,b| a.1.cmp(&b.1));
    let ans = freq[0].0 * freq[1].0 * freq[2].0;
    println!("pt2 ans: {ans}");
}

pub fn run(part: i32, input:&str){
    if part == 1 {pt1(input);}
    else if part == 2 {pt2(input);}
    else{
        pt1(input);
        pt2(input);
    }
}

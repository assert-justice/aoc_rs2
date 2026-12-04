use std::{collections::HashMap, println};

use crate::sd::scanner::{Scanner, str_scanner::StrScanner};

fn pt1(input: &str){
    let mut scanner = StrScanner::new(input);
    let mut xs = Vec::new();
    while let Some(x) = scanner.match_i64() {
        xs.push(x);
        scanner.skip();
    }
    xs.sort();
    xs.push(xs[xs.len()-1] + 3);
    let mut ones = 0;
    let mut threes = 0;
    let mut prev = 0;
    for x in xs{
        let diff = x - prev;
        if diff == 1 {ones += 1;}
        else if diff == 3 {threes += 1;}
        prev = x;
    }
    println!("1s: {}, 3s: {}, ans: {}", ones, threes, ones * threes);
}

fn solve(xs: &Vec<i64>, mem: &mut HashMap<usize,usize>, start_idx: usize) -> usize{
    if start_idx >= xs.len() {return 0;}
    if start_idx == xs.len() - 1 {return 1;}
    if mem.contains_key(&start_idx) {return mem[&start_idx];}
    // println!("{}", xs.len());
    let mut res = 1;
    let start_val = xs[start_idx];
    let mut idx = start_idx + 1;
    while idx < xs.len() {
        let val = xs[idx];
        idx += 1;
        if val - start_val > 3 {break;}
        res += solve(xs, mem, idx);
    }
    mem.insert(start_idx, res);
    res
}

fn pt2(input: &str){
    let mut scanner = StrScanner::new(input);
    let mut xs = Vec::new();
    xs.push(0);
    while let Some(x) = scanner.match_i64() {
        xs.push(x);
        scanner.skip();
    }
    xs.sort();
    xs.push(xs[xs.len()-1] + 3);
    let mut mem: HashMap<usize, usize> = HashMap::new();
    let ans = solve(&xs, &mut mem, 0);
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

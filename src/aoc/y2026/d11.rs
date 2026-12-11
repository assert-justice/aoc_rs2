use std::{panic, println};

use crate::sd::scanner::{Scanner, str_scanner::StrScanner};

enum Op{
    Add(i64),
    Sub(i64),
}

enum Cond{
    None,
    Gt(i64),
    Lt(i64),
}

fn parse(scanner: &mut StrScanner) -> Vec<(Op,Cond)>{
    let mut res = Vec::new();
    loop {
        scanner.skip();
        if !scanner.match_str("acc = ") {break;}
        let op = if scanner.match_str("acc + "){
            let val = scanner.match_i64_neg().unwrap();
            Op::Add(val)
        }
        else{
            let val = scanner.match_i64_neg().unwrap();
            scanner.match_str(" - acc");
            Op::Sub(val)
        };
        scanner.skip_whitespace();
        let cond = if scanner.match_str("if acc "){
            let ch = scanner.match_any("<>").unwrap();
            scanner.skip_whitespace();
            let comp = scanner.match_i64_neg().unwrap();
            match ch {
                '<' => Cond::Lt(comp),
                '>' => Cond::Gt(comp),
                _ => panic!("aaa"),
            }
        } else {Cond::None};
        res.push((op,cond));
    }
    res
}

fn step(scanner: &mut StrScanner, acc: i64) -> Option<i64>{
    scanner.skip();
    if !scanner.match_str("acc = ") {return None;}
    let next = if scanner.match_str("acc + "){
        // add
        let val = scanner.match_i64_neg().unwrap();
        acc + val
    }
    else{
        let val = scanner.match_i64_neg().unwrap();
        scanner.match_str(" - acc");
        val - acc
    };
    scanner.skip_whitespace();
    if scanner.match_str("if acc "){
        let ch = scanner.match_any("<>").unwrap();
        scanner.skip_whitespace();
        let comp = scanner.match_i64_neg().unwrap();
        if ch == '<' && acc < comp {return Some(next);}
        if ch == '>' && acc > comp {return Some(next);}
        return Some(acc);
    }
    Some(next)
}

fn pt1(input: &str){
    let mut scanner = StrScanner::new(input);
    let mut id = 2026;
    while let Some(acc) = step(&mut scanner, id) {
        id = acc;
    }
    println!("id: {id}");
}
fn pt2(input: &str){}

pub fn run(part: i32, input:&str){
    if part == 1 {pt1(input);}
    else if part == 2 {pt2(input);}
    else{
        pt1(input);
        pt2(input);
    }
}

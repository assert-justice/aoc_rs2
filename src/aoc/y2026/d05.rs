use std::{collections::HashSet, println, vec};

use crate::sd::scanner::{Scanner, str_scanner::StrScanner};

enum Op{
    Oct,
    Bksp,
    Push(i64),
    Mul(i64),
    Div(i64),
    Rep(i64, i64),
}

impl Op {
    fn oct(val: i64) -> i64{
        let mut res = 0;
        let mut v = val;
        let mut co = 1;
        loop {
            res += v % 8 * co;
            co *= 10;
            v /= 8;
            if v == 0 {break;}
        }
        res
    }
    fn rep(val: i64, a: i64, b: i64) -> i64{
        let mut res = 0;
        let mut v = val;
        let mut co = 1;
        loop {
            let d = v % 10;
            if d == a {res += b * co;}
            else {res += d * co;}
            co *= 10;
            v /= 10;
            if v == 0 {break;}
        }
        res
    }
    fn apply(&self, val: i64) -> i64{
        match self {
            Op::Oct => Op::oct(val),
            Op::Bksp => val / 10,
            Op::Push(v) => val * 10 + *v,
            Op::Mul(v) => val * *v,
            Op::Div(v) => val / *v,
            Op::Rep(a, b) => Op::rep(val, *a, *b),
        }
    }
}

fn parse_ops(input: &str) -> Vec<Op>{
    let mut scanner = StrScanner::new(input);
    let mut res = Vec::new();
    while scanner.match_char('[') {
        if scanner.match_str("oct") {res.push(Op::Oct);}
        else if scanner.match_str("bksp") {res.push(Op::Bksp);}
        else if scanner.match_char('*') {
            let v = scanner.match_i64().unwrap();
            res.push(Op::Mul(v));
        }
        else if scanner.match_char('/') {
            let v = scanner.match_i64().unwrap();
            res.push(Op::Div(v));
        }
        else{
            let a = scanner.match_i64().unwrap();
            if scanner.match_str("->") {
                let b = scanner.match_i64().unwrap();
                res.push(Op::Rep(a, b));
            }
            else {res.push(Op::Push(a));}
        }
        scanner.advance();
        scanner.skip();
    }
    res
}

fn pt1(input: &str){
    let ops = parse_ops(input);
    let mut mem = HashSet::new();
    for i in 0..ops.len(){
        let a = ops[i].apply(0);
        for j in 0..ops.len(){
            let b = ops[j].apply(a);
            for k in 0..ops.len(){
                let c = ops[k].apply(b);
                mem.insert(c);
            }
        }
    }
    let ans: i64 = mem.iter().sum();
    println!("ans: {ans}");
}

fn pt2(input: &str){
    let ops = parse_ops(input);
    let mut mem = HashSet::new();
    let mut xs = vec![0];
    mem.insert(0);
    while xs.len() > 0 {
        let mut arr = Vec::new();
        for x in &xs{
            for op in &ops{
                let v = op.apply(*x);
                if v > 9999 {continue;}
                if mem.contains(&v) {continue;}
                arr.push(v);
                mem.insert(v);
            }
        }
        xs = arr;
    }
    let ans: i64 = mem.iter().sum();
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

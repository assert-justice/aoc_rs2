use core::panic;
use std::{collections::HashMap, println};

use crate::sd::scanner::{Scanner, str_scanner::StrScanner};

struct Mask{
    data: [u8; 36],
}

impl Mask{
    pub fn new() -> Self{
        Self { data: [2; 36] }
    }
    pub fn parse(scanner: &mut StrScanner) -> Self{
        let mut res = Self{
            data: [0; 36],
        };
        for idx in 0..36{
            let ch = scanner.next().unwrap();
            // println!("{ch}");
            let code = match ch {
                'X' => 2,
                '0' => 0,
                '1' => 1,
                _ => panic!("oof"),
            };
            res.data[idx] = code;
        }
        res
    }
    fn usize_to_bytes(val: usize) -> [u8;36]{
        let mut res = [0; 36];
        let mut v = val;
        let mut idx = 0;
        while v > 0 {
            let b = u8::try_from(v & 1).unwrap();
            // println!("to byte {b}");
            res[35 - idx] = b;
            idx += 1;
            v >>= 1;
        }
        res
    }
    fn bytes_to_usize(data: [u8; 36]) -> usize{
        let mut res = 0;
        for idx in 0..36{
            let b = data[idx];
            res <<= 1;
            res |= usize::from(b);
            // println!("from byte {b}, {res}");
        }
        res
    }
    pub fn apply(&self, val: usize) -> usize{
        let mut b = Mask::usize_to_bytes(val);
        for idx in 0..36{
            if self.data[idx] == 2 {continue;}
            b[idx] = self.data[idx];
        }
        Mask::bytes_to_usize(b)
    }
    pub fn add(floating: &Vec<usize>, data: &mut[u8; 36]) -> bool{
        for idx in floating{
            if data[*idx] == 0{
                data[*idx] = 1;
                return true;
            }
            else {data[*idx] = 0;}
        }
        false
    }
    pub fn apply2(&self, val: usize) -> Vec<usize>{
        let mut b = Mask::usize_to_bytes(val);
        let mut res = Vec::new();
        let mut floating = Vec::new();
        for idx in 0..36{
            if self.data[idx] == 0 {continue;}
            if self.data[idx] == 1 {b[idx] = 1;}
            else {
                floating.push(idx);
                b[idx] = 0;
            }
        }
        loop {
            let done = !Mask::add(&floating, &mut b);
            res.push(Mask::bytes_to_usize(b));
            if done {break;}
        }
        res
    }
}

fn pt1(input: &str){
    // let val = 10;
    // println!("{} {}", val, Mask::bytes_to_usize(Mask::usize_to_bytes(val)));
    let mut scanner = StrScanner::new(input);
    let mut mem = HashMap::new();
    let mut mask = Mask::new();
    loop {
        scanner.skip();
        if scanner.match_str("mask = "){
            // println!("here");
            mask = Mask::parse(&mut scanner);
        }
        else if scanner.match_str("mem["){
            // println!("here 2");
            let addr = scanner.match_usize().unwrap();
            scanner.match_str("] = ");
            let val = scanner.match_usize().unwrap();
            let v = mask.apply(val);
            // println!("{} {}", val, Mask::bytes_to_usize(Mask::usize_to_bytes(val)));
            mem.insert(addr, v);
        }
        else {break;}
    }
    let mut sum = 0;
    for v in mem.values(){sum += v;}
    println!("ans: {sum}");
}
fn pt2(input: &str){
        let mut scanner = StrScanner::new(input);
    let mut mem = HashMap::new();
    let mut mask = Mask::new();
    loop {
        scanner.skip();
        if scanner.match_str("mask = "){
            // println!("here");
            mask = Mask::parse(&mut scanner);
        }
        else if scanner.match_str("mem["){
            // println!("here 2");
            let addr = scanner.match_usize().unwrap();
            scanner.match_str("] = ");
            let val = scanner.match_usize().unwrap();
            for a in mask.apply2(addr){
                mem.insert(a, val);
            }
            // let v = mask.apply(val);
            // println!("{} {}", val, Mask::bytes_to_usize(Mask::usize_to_bytes(val)));
            // mem.insert(addr, v);
        }
        else {break;}
    }
    let mut sum = 0;
    for v in mem.values(){sum += v;}
    println!("ans: {sum}");

}

pub fn run(part: i32, input:&str){
    if part == 1 {pt1(input);}
    else if part == 2 {pt2(input);}
    else{
        pt1(input);
        pt2(input);
    }
}

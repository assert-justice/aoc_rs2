use std::println;

use crate::sd::scanner::{Scanner, str_scanner::StrScanner};

struct Range{
    start: i64,
    end: i64,
}

impl Range {
    fn is_in(&self, val: i64) -> bool{
        val >= self.start && val <= self.end
    }
}

fn parse_ranges(scanner: &mut StrScanner) -> Vec<Range>{
    let mut res = Vec::new();
    while !scanner.match_str("your ticket:") {
        // skip to colon
        while !scanner.match_char(':') {
            scanner.advance();
        }
        scanner.skip();
        let start = scanner.match_i64().unwrap();
        scanner.advance(); // skip minus
        let end = scanner.match_i64().unwrap();
        res.push(Range { start, end });
        scanner.match_str(" or ");
        let start = scanner.match_i64().unwrap();
        scanner.advance(); // skip minus
        let end = scanner.match_i64().unwrap();
        res.push(Range { start, end });
        scanner.skip();
    }
    scanner.skip();
    res
}

fn get_error_rate(ranges: &Vec<Range>, scanner: &mut StrScanner) -> i64{
    let mut er = 0;
    loop {
        let n = scanner.match_i64().unwrap();
        if !ranges.iter().any(|r|r.is_in(n)) {er += n}
        if !scanner.match_char(',') {break;}
    }
    scanner.skip();
    er
}

fn parse_card(scanner: &mut StrScanner) -> Vec<i64>{
    let mut res = Vec::new();
    loop {
        let n = scanner.match_i64().unwrap();
        res.push(n);
        if !scanner.match_char(',') {break;}
    }
    res
}

fn pt1(input: &str){
    let mut scanner = &mut StrScanner::new(input);
    let ranges = parse_ranges(&mut scanner);
    scanner.skip_line(); scanner.skip(); scanner.skip_line(); // skip your ticket and nearby tickets lines
    let mut ans = 0;
    while scanner.peek().is_digit(10) {
        ans += get_error_rate(&ranges, scanner);
    }
    println!("ans: {ans}");
}

fn pt2(input: &str){
    let mut scanner = &mut StrScanner::new(input);
    let ranges = parse_ranges(&mut scanner);
    scanner.skip_line(); scanner.skip(); scanner.skip_line(); // skip your ticket and nearby tickets lines
}

pub fn run(part: i32, input:&str){
    if part == 1 {pt1(input);}
    else if part == 2 {pt2(input);}
    else{
        pt1(input);
        pt2(input);
    }
}

use core::panic;
use std::println;

use crate::sd::scanner::{Scanner, str_scanner::StrScanner};

enum Token{
    None,
    Add,
    Mul,
    Left,
    Right,
    Num(i64),
}

fn match_token(scanner: &mut StrScanner) -> Token{
    scanner.skip_whitespace();
    if scanner.match_char('+') {Token::Add}
    else if scanner.match_char('*') {Token::Mul}
    else if scanner.match_char('(') {Token::Left}
    else if scanner.match_char(')') {Token::Right}
    else if let Some(val) = scanner.match_i64() {Token::Num(val)}
    else {Token::None}
}

// fn eval(scanner: &mut StrScanner, acc: i64) -> Option<i64>{
//     // let mut res = 0;
//     println!("{acc}");
//     // if let Some(val) = primary(scanner) {return eval(scanner, val);}
//     let next = match_token(scanner);
//     let res = match next{
//         Token::Add => eval(scanner, acc).unwrap(),
//         Token::Mul => eval(scanner, acc).unwrap(),
//         _ => {acc}
//     };
//     Some(res)
// }

fn primary(scanner: &mut StrScanner) -> Option<i64>{
    let mut next = match_token(scanner);
    match next {
        Token::Num(n) => Some(n),
        Token::Left => eval(scanner),
        _ => None,
    }
}

fn eval(scanner: &mut StrScanner) -> Option<i64>{
    let mut res = 0; 
    if let Some(v) = primary(scanner){res = v}
    else {return None;}
    loop {
        let token = match_token(scanner);
        match token {
            Token::Add => {res += primary(scanner).unwrap()},
            Token::Mul => {res *= primary(scanner).unwrap()},
            _ => {break;}
        }
    }
    Some(res)
}

fn pt1(input: &str){
    let mut scanner = StrScanner::new(input);
    let mut ans = 0;
    while let Some(v) = eval(&mut scanner) {
        ans += v;
    }
    // ans += eval(&mut scanner).unwrap();
    println!("ans: {ans}");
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

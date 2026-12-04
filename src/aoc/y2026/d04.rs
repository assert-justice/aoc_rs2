use core::panic;
use std::println;

fn can_encode(line: &Vec<char>, len: usize) -> bool{
    let mut pattern = Vec::with_capacity(len);
    for _ in 0..len {pattern.push('?');}
    let mut start = 0;
    while start < line.len() {
        for i in 0..len{
            let idx = start + i;
            if idx >= line.len() {break;}
            if line[idx] == '?' {continue;}
            if pattern[i] != '?' && pattern[i] != line[idx] {return false;}
            pattern[i] = line[idx];
        }
        start += len;
    } 
    true
}

fn best_code_len(line: Vec<char>) -> usize{
    let max_len = line.len() + 1;
    for len in 1..max_len{
        // println!("{len}");
        if can_encode(&line, len) {return len;};
    }
    panic!("oops")
}
fn pt1(input: &str){
    let mut ans = 0;
    for line in input.lines(){
        ans += best_code_len(line.chars().collect());
    }
    println!("ans: {ans}");
}
fn pt2(input: &str){
    let mut line = Vec::new();
    for l in input.lines(){
        for c in l.chars(){line.push(c);}
    }
    // let line = input.chars().filter(|c|*c != '\n').collect();
    let ans = best_code_len(line);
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

// 9:36

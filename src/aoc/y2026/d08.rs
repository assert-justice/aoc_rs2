use crate::sd::scanner::{Scanner, str_scanner::StrScanner};

fn parse(input: &str) -> (Vec<char>, usize, usize){
    let mut scanner = StrScanner::new(input);
    scanner.match_str("Seed: ");
    let seed = scanner.match_ident().unwrap();
    scanner.skip();
    scanner.match_str("Password start: ");
    let start = scanner.match_usize().unwrap();
    scanner.skip();
    scanner.match_str("Password length: ");
    let len = scanner.match_usize().unwrap();
    (seed.chars().collect(), start-1, len)
}

fn step(seed: &mut Vec<char>, step_idx: usize){
    // for characters starting from step -1, append step characters to seed in reverse order
    let mut idx = step_idx * 2 - 2;
    for _ in 0..(step_idx-1){
        seed.push(seed[idx]);
        idx -= 1;
    }
    seed.push(seed[idx]);
}

// fn sim(seed_len: usize, password_len: usize)

fn pt1(input: &str){
    let (mut seed, start, len) = parse(input);
    let seed_len = start + len;
    let mut step_idx = 1;
    while seed.len() < seed_len {
        step(&mut seed, step_idx);
        // println!("step {}: len {}, {:?}", step_idx, seed.len(), seed);
        step_idx += 1;
    }
    let mut ans = String::new();
    for idx in start..seed_len{
        ans.push(seed[idx]);
    }
    println!("password: {ans}");
}

fn diffs(xs: &Vec<i64>) -> Vec<i64>{
    let mut res = Vec::new();
    for idx in 0..(xs.len() - 1){
        res.push(xs[idx+1] - xs[idx]);
    }
    res
}

fn pt2(input: &str){
    let (mut seed, start, len) = parse(input);
    let seed_len = start + len;
    let mut step_idx = 1;
    let mut last_a = 0;
    let mut xs = Vec::new();
    while seed.len() < 1000 {
        step(&mut seed, step_idx);
        // println!("{}", seed.len())
        for idx in 0..seed.len(){
            let i = seed.len() - 1 - idx;
            if seed[i] == 'a' {
                if (i == last_a) {break;}
                xs.push(i64::try_from(i).unwrap());
                // print!("{}, ", i - last_a);
                last_a = i;
                break;
            }
        }
        // println!("step {}: len {}, {:?}", step_idx, seed.len(), seed);
        step_idx += 1;
    }
    println!("{:?}", xs);
    for _ in 0..4{
        xs = diffs(&xs);
        println!("{:?}", xs);
    }
    // let mut ans = String::new();
    // for idx in start..seed_len{
    //     ans.push(seed[idx]);
    // }
    // println!("password: {ans}");
}

pub fn run(part: i32, input:&str){
    if part == 1 {pt1(input);}
    else if part == 2 {pt2(input);}
    else{
        pt1(input);
        pt2(input);
    }
}

use std::{collections::HashMap, println};
const ROYGBV: [char; 6] = ['r','o','y','g','b','v'];

fn get_distance(start: usize, ch: char) -> usize{
    let mut dis = 1;
    loop {
        if ch == ROYGBV[(start + dis) % 6] {break;}
        dis += 1;
    }
    dis
}

fn pt1(input: &str){
    let mut dis = 0;
    for ch in input.chars(){
        if !ch.is_ascii_alphabetic() {break;}
        dis += get_distance(dis, ch);
    }
    println!("dis: {dis}");
}

fn pt2(input: &str){
    let mut count = HashMap::new();
    for ch in input.chars(){
        if(!ch.is_ascii_alphabetic()) {break;}
        if let Some(f) = count.get(&ch) {
            count.insert(ch, *f + 1);
        }
        else {count.insert(ch, 1);}
    }
    let mut dis = 0;
    loop {
        let mut best_ch = '\0';
        let mut best_diff = 0;
        let mut best_f = 0;
        for (ch, f) in &count{
            if *f == 0{continue;}
            let diff = get_distance(dis, *ch);
            if diff > best_diff {
                best_f = *f - 1;
                best_ch = *ch;
                best_diff = diff;
            }
        }
        if best_ch == '\0'{break;}
        dis += best_diff + best_f * 6;
        count.insert(best_ch, 0);
    }
    println!("dis: {dis}");
}

pub fn run(part: i32, input:&str){
    if part == 1 {pt1(input);}
    else if part == 2 {pt2(input);}
    else{
        pt1(input);
        pt2(input);
    }
}

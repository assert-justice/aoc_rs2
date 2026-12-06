use core::panic;
use std::{collections::{HashMap, HashSet}, println};

use crate::sd::scanner::{Scanner, str_scanner::StrScanner};

fn connect(net: &mut HashMap<i64, HashSet<i64>>, a: i64, b: i64){
    if let Some(set) = net.get_mut(&a) {
        set.insert(b);
    }
    else {
        let mut set = HashSet::new();
        set.insert(b);
        net.insert(a, set);
    }
}

fn parse(scanner: &mut StrScanner) -> HashMap<i64, HashSet<i64>>{
    let mut res = HashMap::new();
    while let Some(a) = scanner.match_i64() {
        scanner.advance();
        while let Some(b) = scanner.match_i64() {
            connect(&mut res, a, b);
            connect(&mut res, b, a);
            // println!("link {a} {b}");
            // println!("link {b} {a}");
            scanner.match_char(',');
        }
        scanner.skip();
    }
    res
}

fn pt1(input: &str){
    let mut scanner = StrScanner::new(input);
    let net = parse(&mut scanner);
    // find the corners and edges
    let mut corners = Vec::new();
    let mut edges = Vec::new();
    for (id, links) in &net{
        match links.len(){
            2 => {corners.push(*id);}
            3 => {edges.push(*id);}
            4 => {}
            _ => {panic!("bad count {} at id {}", links.len(), *id);}
        }
    }
    // println!("corners: {:?}", corners);
    // println!("edges: {:?}", edges);
    let mut grid: HashMap<i64, (usize, usize)> = HashMap::new();
    grid.insert(corners[0], (0,0));
    // get top row
    let mut row = Vec::new();
    row.push(corners[0]);
    let mut current = corners[0];
    loop {
        let links = net.get(&current).unwrap();
        for link in links{
            if row.contains(link) {continue;}
            if edges.contains(link) || corners.contains(link) {
                current = *link;
                break;
            }
        }
        grid.insert(current, (row.len(), 0));
        row.push(current);
        if corners.contains(&current) {break;}
    }
    let width = row.len();
    // add remaining rows
    let mut current_row = 1;
    loop {
        let mut temp = Vec::new();
        for i in 0..width{
            for link in net.get(&row[i]).unwrap(){
                if grid.contains_key(link) {continue;}
                temp.push(*link);
                grid.insert(*link, (i, current_row));
            }
        }
        if temp.len() == 0 {break;}
        row = temp;
        current_row += 1;
    }
    println!("w: {}, h: {}", width, current_row);
    let center = (width / 2, current_row / 2);
    for (k,v) in &grid{
        if *v == center {
            println!("ans: {}", k);
            break;
        }
    }
    // just did some math to figure out part 2
    println!("id 1: {:?}", grid.get(&1).unwrap());
    println!("id 2: {:?}", grid.get(&2).unwrap());
    println!("id 3: {:?}", grid.get(&3).unwrap());
    println!("id 2026: {:?}", grid.get(&2026).unwrap());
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

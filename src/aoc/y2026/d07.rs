use core::panic;
use std::{collections::{HashMap, HashSet}, io::SeekFrom::Current, println, process::id, vec};

use crate::{aoc::y2026::d07::LocationMode::Abs, sd::scanner::{Scanner, str_scanner::{self, StrScanner}}};

#[derive(Clone)]
enum LocationMode{
    Abs(i64, i64),
    Rel(i64, i64, usize), // dx, dy, source id
    Between(usize, usize),
    Along(usize, usize),
}

#[derive(Clone)]
struct Location{
    id: usize,
    mode: LocationMode,
}

fn get_id(name_lookup: &mut HashMap<String, usize>, name: String) -> usize{
    if let Some(id) = name_lookup.get(&name){*id}
    else {
        let id = name_lookup.len();
        name_lookup.insert(name, id);
        id
    }
}

fn parse(input: &str, start: &str) -> HashMap<usize, Location>{
    let mut res = HashMap::new();
    let mut scanner = StrScanner::new(input);
    let mut name_lookup = HashMap::new();
    name_lookup.insert(start.to_string(), 0);
    while let Some(s) = scanner.match_ident() {
        let id = get_id(&mut name_lookup, s);
        scanner.match_str(" is ");
        let mode = if scanner.match_str("at "){
            let x = scanner.match_i64().unwrap();
            scanner.advance(); // consume comma
            let y = scanner.match_i64().unwrap();
            LocationMode::Abs(x, y)
        }
        else if scanner.match_str("between "){
            let name_a = scanner.match_ident().unwrap();
            let id_a = get_id(&mut name_lookup, name_a);
            scanner.match_str(" and ");
            let name_b = scanner.match_ident().unwrap();
            let id_b = get_id(&mut name_lookup, name_b);
            LocationMode::Between(id_a, id_b)
        }
        else {
            let dxs = scanner.next().unwrap();
            let mut dx = scanner.match_i64().unwrap();
            if dxs == '-' {dx = -dx;}
            scanner.advance(); // consume comma
            let dys = scanner.next().unwrap();
            let mut dy = scanner.match_i64().unwrap();
            if dys == '-' {dy = -dy;}
            scanner.match_str(" from ");
            let name_src = scanner.match_ident().unwrap();
            let id_src = get_id(&mut name_lookup, name_src);
            LocationMode::Rel(dx, dy, id_src)
        };
        scanner.skip();
        res.insert(id, Location { id, mode });
    }
    res
}

fn add_location(locations: &mut HashMap<usize, Vec<Location>>, id: usize, mode: LocationMode){
    let loc = Location{id, mode};
    if let Some(vec) = locations.get_mut(&id) {
        vec.push(loc);
    } else {
        let vec = vec![loc];
        locations.insert(id, vec);
    };
}

fn parse2(input: &str, start: &str) -> HashMap<usize, Vec<Location>>{
    let mut res = HashMap::new();
    let mut scanner = StrScanner::new(input);
    let mut name_lookup = HashMap::new();
    name_lookup.insert(start.to_string(), 0);
    while let Some(name) = scanner.match_ident() {
        let id = get_id(&mut name_lookup, name);
        scanner.match_str(" is ");
        if scanner.match_str("at "){
            let x = scanner.match_i64().unwrap();
            scanner.advance(); // consume comma
            let y = scanner.match_i64().unwrap();
            add_location(&mut res, id, LocationMode::Abs(x, y));
        }
        else if scanner.match_str("between "){
            let name_a = scanner.match_ident().unwrap();
            let id_a = get_id(&mut name_lookup, name_a);
            scanner.match_str(" and ");
            let name_b = scanner.match_ident().unwrap();
            let id_b = get_id(&mut name_lookup, name_b);
            add_location(&mut res, id, LocationMode::Between(id_a, id_b));
            add_location(&mut res, id_a, LocationMode::Along(id_b, id));
            add_location(&mut res, id_b, LocationMode::Along(id_a, id));
        }
        else {
            let dxs = scanner.next().unwrap();
            let mut dx = scanner.match_i64().unwrap();
            if dxs == '-' {dx = -dx;}
            scanner.advance(); // consume comma
            let dys = scanner.next().unwrap();
            let mut dy = scanner.match_i64().unwrap();
            if dys == '-' {dy = -dy;}
            scanner.match_str(" from ");
            let name_src = scanner.match_ident().unwrap();
            let id_src = get_id(&mut name_lookup, name_src.clone());
            add_location(&mut res, id, LocationMode::Rel(dx, dy, id_src));
            add_location(&mut res, id_src, LocationMode::Rel(-dx, -dy, id));
        };
        scanner.skip();
        // res.insert(id, Location { id, name: s, mode });
    }
    res
}

fn get_pos(locations: &HashMap<usize, Location>, id: usize) -> (i64, i64){
    if !locations.contains_key(&id){
        panic!("id {id} does not exist");
    }
    match locations[&id].mode {
        LocationMode::Abs(x, y) => (x, y),
        LocationMode::Rel(dx, dy, src) => {
            let (x,y) = get_pos(locations, src);
            (x + dx, y + dy)
        },
        LocationMode::Between(a, b) => {
            let (ax, ay) = get_pos(locations, a);
            let (bx, by) = get_pos(locations, b);
            ((ax+bx)/2, (ay+by)/2)
        },
        _ => panic!("bad mode"),
    }
}

fn try_get_line(locations: &HashMap<usize, Vec<Location>>,
    lookup: &HashMap<usize, (i64, i64)>,
    a: usize, center: usize, b: usize) -> Option<((i64,i64),(i64,i64))>{
    let mut candidates = HashMap::new();
    for ls in locations.values(){
        for l in ls{
            match l.mode {
                LocationMode::Between(id0, id1) => {
                    if id0 == a && id1 != b {
                        candidates.insert(id1, l.id);
                    }
                    else if id1 == a && id0 != b {
                        candidates.insert(id0, l.id);
                    }
                }
                _ => {}
            }
        }
    }
    for ls in locations.values(){
        for l in ls{
            match l.mode {
                LocationMode::Between(id0, id1) => {
                    let (alt, mid0) = if id0 == b && id1 != a {
                        (id1, l.id)
                    }
                    else if id1 == b && id0 != a{
                        (id0, l.id)
                    }
                    else {continue;};
                    let mid1 = if let Some(mid1) = candidates.get(&alt){
                        *mid1
                    }
                    else{continue;};
                }
                _ => {}
            }
        }
    }
    None
}

fn get_pos2(locations: &HashMap<usize, Vec<Location>>, id: usize) -> (i64, i64){
    let mut res = HashMap::new();
    let mut loc = Vec::new();
    for ls in locations.values(){
        for l in ls{
            loc.push(l);
        }
    }
    println!("total {}", loc.len());
    while loc.len() > 0 {
        let mut temp = Vec::new();
        let count = loc.len();
        for l in loc{
            if res.contains_key(&l.id) {continue;}
            match l.mode {
                LocationMode::Abs(x, y) => {
                    res.insert(l.id, (x,y));
                },
                LocationMode::Rel(dx, dy, src) => {
                    if let Some(coord) = res.get(&src) {
                        let (x,y) = coord;
                        res.insert(l.id, (x+dx, y+dy));
                    }
                    else {temp.push(l);}
                }
                LocationMode::Between(a, b) => {
                    let coord_a = res.get(&a);
                    let coord_b = res.get(&b);
                    if coord_a.is_none() || coord_b.is_none() {temp.push(l);}
                    else{
                        let (ax, ay) = coord_a.unwrap();
                        let (bx, by) = coord_b.unwrap();
                        res.insert(l.id, ((ax+bx)/2, (ay+by)/2));
                    }
                }
                LocationMode::Along(a, b) => {
                    let coord_a = res.get(&a);
                    let coord_b = res.get(&b);
                    if coord_a.is_none() || coord_b.is_none() {temp.push(l);}
                    else{
                        let (ax, ay) = coord_a.unwrap();
                        let (bx, by) = coord_b.unwrap();
                        res.insert(l.id, (2*bx-ax, 2*by-ay));
                    }
                }
            }
        }
        if let Some(coord) = res.get(&id) {
            return *coord;
        }
        if temp.len() == count{
            panic!("no solutions {count}");
        }
        println!("removed {}", count - temp.len());
        loc = temp;
    };
    (0,0)
}

fn pt1(input: &str){
    let locations = parse(input, "SHOVEL");
    let (x,y) = get_pos(&locations, 0);
    println!("ans: {x},{y}");
}

fn pt2(input: &str){
    let locations = parse2(input, "X");
    let lookup = get_pos2(&locations, 0);
    println!("done");
    // let (x,y) = get_pos2(&locations, 0, &mut Vec::new());
    // println!("ans: {x},{y}");
}

pub fn run(part: i32, input:&str){
    if part == 1 {pt1(input);}
    else if part == 2 {pt2(input);}
    else{
        pt1(input);
        pt2(input);
    }
}

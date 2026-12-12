use std::{collections::HashMap, vec};

use crate::{char_grid::CharGrid, sd::scanner::{Scanner, str_scanner::StrScanner}};

type NavCost = [[usize;4];4];

const BASE_NAV_COST: NavCost = [
    [0,1,1,1],
    [1,0,1,1],
    [1,1,0,1],
    [1,1,1,0],
];

struct Room{
    id: char,
    rec: CharGrid,
    mun: CharGrid,
    nav_cost_lookup: Vec<NavCost>,
}

impl Room {
    fn try_parse(scanner: &mut StrScanner) -> Option<Self>{
        scanner.skip();
        if !scanner.match_str("Room \"") {return None;}
        let id = scanner.next().unwrap();
        scanner.advance(); // consume close quote
        scanner.skip(); // skip to rec block
        let mut rec_str = String::new();
        while !scanner.match_eol(){
            loop {
                if scanner.match_eol() {rec_str.push('\n'); break;}
                rec_str.push(scanner.next().unwrap());
            }
        }
        scanner.skip();
        let mut mun_str = String::new();
        while !scanner.match_eol(){
            loop {
                if scanner.match_eol() {mun_str.push('\n'); break;}
                mun_str.push(scanner.next().unwrap());
            }
        }
        Some(Self { 
            id, 
            rec: CharGrid::parse(&rec_str), 
            mun: CharGrid::parse(&mun_str),
            nav_cost_lookup: vec![BASE_NAV_COST],
        })
    }
    // fn get_nav_cost(&self, start_dir: u8, end_dir: u8, depth: usize) -> Option<usize>{
    //     if depth >= self.nav_cost_lookup.len() {return None;}
    //     if let Some(nc) = self.nav_cost_lookup[depth] {
    //         Some(nc[usize::from(start_dir)][usize::from(end_dir)])
    //     }
    //     else {None}
    // }
    // fn add_nav_cost(&mut self, depth: usize, nc: NavCost){
    //     while self.nav_cost_lookup.len() < depth + 1 {
    //         self.nav_cost_lookup.push(None);
    //     }
    //     self.nav_cost_lookup[depth] = Some(nc);
    // }
}

struct Map{
    room_lookup: HashMap<char, Room>,
    // w: i64,
    // h: i64,
}

impl Map {
    fn _calc_nav_cost_all(&mut self){
        let depth = 0;
        for room in self.room_lookup.values_mut(){
            let mut nc = BASE_NAV_COST;
            //
        }
    }
    fn parse(input: &str) -> Self{
        let mut room_lookup = HashMap::new();
        let mut scanner = StrScanner::new(input);
        while let Some(room) = Room::try_parse(&mut scanner) {
            room_lookup.insert(room.id, room);
        }
        // let rw = room_lookup[&'T'].mun.w;
        // let rh = room_lookup[&'T'].mun.h;
        Self { room_lookup}
    }
}

type Pos = Vec<(i64,i64,char)>;

// struct Pos{
//     room_stack: Vec<char>,
//     x: i64,
//     y: i64,
// }

fn pt1(input: &str){}
fn pt2(input: &str){}

pub fn run(part: i32, input:&str){
    if part == 1 {pt1(input);}
    else if part == 2 {pt2(input);}
    else{
        pt1(input);
        pt2(input);
    }
}

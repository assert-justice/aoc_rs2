use std::collections::HashMap;

use crate::{char_grid::CharGrid, sd::scanner::{Scanner, str_scanner::StrScanner}};

struct Room{
    id: char,
    rec: CharGrid,
    mun: CharGrid,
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
        Some(Self { id, rec: CharGrid::parse(&rec_str), mun: CharGrid::parse(&mun_str) })
    }
}

struct Map{
    room_lookup: HashMap<char, Room>,
    w: i64,
    h: i64,
}

impl Map {
    fn parse(input: &str) -> Self{
        let mut room_lookup = HashMap::new();
        let mut scanner = StrScanner::new(input);
        while let Some(room) = Room::try_parse(&mut scanner) {
            room_lookup.insert(room.id, room);
        }
        let rw = room_lookup[&'T'].mun.w;
        let rh = room_lookup[&'T'].mun.h;
        Self { room_lookup, w: 0, h: 0 }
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

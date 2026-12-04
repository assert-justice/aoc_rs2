use std::println;

use crate::{char_grid::{CARDINALS, DIRS}, sd::scanner::{Scanner, str_scanner::StrScanner}};

struct Ship{
    x: i64,
    y: i64,
    dir: u8,
}

impl Ship {
    pub fn new() -> Self{
        Self { x: 0, y: 0, dir: 0 }
    }
    fn f(&mut self, val: i64){
        let (dx, dy) = CARDINALS[self.dir as usize];
        self.x += dx * val;
        self.y += dy * val;
    }
    fn l(&mut self, val: i64){
        let turns = (val / 90) % 4;
        for _ in 0..turns{
            if self.dir == 3 {self.dir = 0;}
            else {self.dir += 1;}
        }
    }
    fn r(&mut self, val: i64){
        let turns = (val / 90) % 4;
        for _ in 0..turns{
            if self.dir == 0 {self.dir = 3;}
            else {self.dir -= 1;}
        }
    }
    pub fn step(&mut self, scanner: &mut StrScanner) -> bool{
        scanner.skip();
        let ch = if let Some(ch) = scanner.match_alpha() {
            ch
        }
        else {return false;};
        let val = scanner.match_i64().unwrap();
        match ch {
            'N' => {self.y -= val;}
            'E' => {self.x += val;}
            'S' => {self.y += val;}
            'W' => {self.x -= val;}
            'F' => {self.f(val);}
            'L' => {self.l(val);}
            'R' => {self.r(val);}
            _ => {return false;}
        };
        // println!("ch: {ch}, val: {val}");
        // println!("{} {}", self.x, self.y);
        true
    }
    pub fn distance(&self) -> i64{
        return self.x.abs() + self.y.abs();
    }
}

struct Ship2{
    x: i64,
    y: i64,
    // dir: u8,
    wx: i64,
    wy: i64,
}

impl Ship2 {
    pub fn new() -> Self{
        Self { x: 0, y: 0, wx: 10, wy: -1 }
    }
    fn f(&mut self, val: i64){
        // let (dx, dy) = CARDINALS[self.dir as usize];
        self.x += self.wx * val;
        self.y += self.wy * val;
    }
    fn l(&mut self, val: i64){
        let turns = (val / 90) % 4;
        for _ in 0..turns{
            (self.wx, self.wy) = (self.wy, -self.wx);
            // if self.dir == 3 {self.dir = 0;}
            // else {self.dir += 1;}
        }
    }
    fn r(&mut self, val: i64){
        let turns = (val / 90) % 4;
        for _ in 0..turns{
            (self.wx, self.wy) = (-self.wy, self.wx);
            // if self.dir == 0 {self.dir = 3;}
            // else {self.dir -= 1;}
        }
    }
    pub fn step(&mut self, scanner: &mut StrScanner) -> bool{
        scanner.skip();
        let ch = if let Some(ch) = scanner.match_alpha() {
            ch
        }
        else {return false;};
        let val = scanner.match_i64().unwrap();
        match ch {
            'N' => {self.wy -= val;}
            'E' => {self.wx += val;}
            'S' => {self.wy += val;}
            'W' => {self.wx -= val;}
            'F' => {self.f(val);}
            'L' => {self.l(val);}
            'R' => {self.r(val);}
            _ => {return false;}
        };
        // println!("ch: {ch}, val: {val}");
        // println!("{} {}", self.x, self.y);
        true
    }
    pub fn distance(&self) -> i64{
        return self.x.abs() + self.y.abs();
    }
}

fn pt1(input: &str){
    let mut scanner = StrScanner::new(input);
    let mut ship = Ship::new();
    while ship.step(&mut scanner) {
        //
    }
    println!("dis: {}", ship.distance());
}
fn pt2(input: &str){
    let mut scanner = StrScanner::new(input);
    let mut ship = Ship2::new();
    while ship.step(&mut scanner) {
        //
    }
    println!("dis: {}", ship.distance());
}

pub fn run(part: i32, input:&str){
    if part == 1 {pt1(input);}
    else if part == 2 {pt2(input);}
    else{
        pt1(input);
        pt2(input);
    }
}

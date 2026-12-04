use std::print;

pub const DIRS: [(i64, i64); 8] = [(1,0),(1,-1),(0,-1),(-1,-1),(-1,0),(-1,1),(0,1),(1,1)];
pub const CARDINALS: [(i64, i64); 4] = [(1,0),(0,-1),(-1,0),(0,1)];

pub struct CharGrid{
    pub w: i64,
    pub h: i64,
    pub data: Vec<char>,
}

impl CharGrid {
    pub fn parse(src: &str) -> Self{
        let mut data = Vec::new();
        let mut lines = src.lines();
        let first = lines.next().unwrap();
        let w = i64::try_from(first.len()).unwrap();
        let mut h = 1;
        for c in first.chars(){
            data.push(c);
        }
        for line in lines{
            for c in line.chars(){data.push(c);}
            h += 1;
        }
        Self { 
            w: w,
            h: h,
            data,
        }
    }
    pub fn is_on_grid(&self, x: i64, y: i64) -> bool{
        x >= 0 && x < self.w && y >= 0 && y < self.h
    }
    fn get_idx(&self, x: i64, y: i64) -> usize{
        usize::try_from(y * self.w + x).unwrap()
    }
    pub fn try_get(&self, x: i64, y: i64) -> Option<char>{
        if !self.is_on_grid(x, y) {None}
        else {Some(self.data[self.get_idx(x, y)])}
    }
    pub fn is_char(&self, x: i64, y: i64, c: char) -> bool{
        if !self.is_on_grid(x, y){return false;}
        let idx = self.get_idx(x, y);
        self.data[idx] == c
    }
    pub fn try_set(&mut self, x: i64, y: i64, c: char) -> bool{
        if !self.is_on_grid(x, y){return false;}
        let idx = self.get_idx(x, y);
        self.data[idx] = c;
        true
    }
    pub fn print(&self){
        let mut idx = 0;
        while idx < self.data.len() {
            for _ in 0..self.w{
                print!("{}", self.data[idx]);
                idx += 1;
            }
            print!("\n");
        }
    }
}
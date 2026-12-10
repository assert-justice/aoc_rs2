use core::panic;
use std::{collections::HashSet, println};

use crate::{char_grid::{CARDINALS, CharGrid}, sd::scanner::{Scanner, str_scanner::StrScanner}};

struct Map{
    grid: CharGrid,
    robot_starts: Vec<(i64,i64)>,
}

impl Map{
    fn try_match(scanner: &mut StrScanner) -> Option<Self>{
        scanner.skip();
        if scanner.peek() != '#' {return None;}
        let mut src = String::new();
        loop {
            if scanner.match_eol(){
                src.push('\n');
                if scanner.peek() != '#'{break;}
            }
            else if let Some(c) = scanner.next(){
                src.push(c);
            }
            else{
                break;
            }
        }
        let mut grid = CharGrid::parse(&src);
        let mut robot_starts = Vec::new();
        for y in 0..grid.h{
            for x in 0..grid.w{
                if grid.try_get(x, y).unwrap() == '@'{
                    grid.try_set(x, y, '.');
                    robot_starts.push((x,y));
                }
            }
        }
        let res = Self { 
            grid, 
            robot_starts,
        };
        Some(res)
    }
}

fn bfs(grid: &CharGrid, start_x: i64, start_y: i64) -> usize{
    let mut res = 0;
    let mut found = false;
    let mut open = HashSet::new();
    let mut closed = HashSet::new();
    open.insert((start_x,start_y));
    while !found {
        res += 1;
        if open.len() == 0 {panic!("aaaa");}
        let mut temp = HashSet::new();
        for (coord) in &open{
            let (x,y) = *coord;
            if grid.try_get(x, y).unwrap() == 'S'{
                found = true;
                break;
            }
            closed.insert((x,y));
            for (dx, dy) in CARDINALS{
                let (tx,ty) = (x+dx, y+dy);
                if let Some(ch) = grid.try_get(tx, ty) {
                    if ch != '#' {temp.insert((tx, ty));}
                }
            }
        }
        open = temp;
    }
    res
}

fn pt1(input: &str){
    let mut scanner = StrScanner::new(input);
    let mut ans = 1;
    while let Some(map) = Map::try_match(&mut scanner) {
        let mut total = 0;
        for (start_x, start_y) in &map.robot_starts{
            let steps = bfs(&map.grid, *start_x, *start_y) - 1;
            // println!("{start_x},{start_y}: {steps}");
            total += steps;
        }
        // println!("{total}");
        ans *= total;
    }
    // let map = Map::try_match(&mut scanner).unwrap();
    // map.grid.print();
    // let ans = bfs(&map.grid, 13, 1);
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

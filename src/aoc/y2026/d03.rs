use std::{collections::HashSet, println};

use crate::char_grid::CharGrid;

fn find_squares(grid: &mut CharGrid, x: i64, y: i64) -> i64{
    let mut dis = 0;
    let mut ans = 0;
    loop {
        dis += 1;
        let tx = x + dis;
        let ty = y + dis;
        if !grid.is_on_grid(tx, ty) {break;}
        if !grid.is_char(tx, y, '#') {continue;}
        if !grid.is_char(x, ty, '#') {continue;}
        if !grid.is_char(tx, ty, '#') {continue;}
        ans += 1;
    }
    ans
}

fn find_angled_squares(grid: &mut CharGrid, x: i64, y: i64) -> i64{
    let max_angle = x;
    let max_dis = (grid.w - 1 - x).min(grid.h - 1 - y);
    let mut angle = 0;
    let mut ans = 0;
    // println!("{} {}", max_angle, max_dis);
    while angle <= max_angle {
        let mut dis = 1;
        while dis <= max_dis {
            let d = dis;
            dis += 1;
            // println!("{} {}", x, y);
            // println!("{} {}", x + d, y + angle);
            // println!("{} {}", x - angle, y + d);
            // println!("{} {}", x + d - angle, y + d + angle);
            if !grid.is_char(x + d, y + angle, '#') {continue;}
            if !grid.is_char(x - angle, y + d, '#') {continue;}
            if !grid.is_char(x - angle + d, y + angle + d, '#') {continue;}
            ans += 1;
        }
        angle += 1;
    }
    ans
}

fn pt1(input: &str){
    let mut grid = CharGrid::parse(input);
    let mut ans = 0;
    for y in 0..grid.h{
        for x in 0..grid.w{
            let ch = grid.try_get(x, y).unwrap();
            if ch != '#' {continue;}
            // println!("here");
            ans += find_squares(&mut grid, x, y);
        }
    }
    println!("ans: {ans}");
}

fn pt2(input: &str){
    let mut grid = CharGrid::parse(input);
    let mut ans = 0;
    for y in 0..grid.h{
        for x in 0..grid.w{
            let ch = grid.try_get(x, y).unwrap();
            if ch != '#' {continue;}
            // println!("here");
            ans += find_angled_squares(&mut grid, x, y);
        }
    }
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

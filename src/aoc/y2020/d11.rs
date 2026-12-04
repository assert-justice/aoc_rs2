use std::println;

use crate::char_grid::{CharGrid, DIRS};

fn count_neighbors(grid: &CharGrid, x: i64, y: i64) -> i32{
    let mut count = 0;
    for (dx,dy) in DIRS{
        if let Some(ch) = grid.try_get(x + dx, y + dy) {
            if ch == '#' {count += 1;}
        }
    }
    count
}

fn sim(grid: &mut CharGrid) -> bool{
    let mut changed = Vec::new();
    for y in 0..grid.h{
        for x in 0..grid.w{
            let ch = grid.try_get(x, y).unwrap();
            if ch == 'L'{
                if count_neighbors(grid, x, y) == 0 {changed.push((x,y,'#'));}
            }
            else if ch == '#'{
                if count_neighbors(grid, x, y) > 3 {changed.push((x,y,'L'));}
            }
        }
    }
    if changed.len() == 0 {return false;}
    for (x,y,ch) in changed{
        grid.try_set(x, y, ch);
    }
    true
}

fn count_neighbors2(grid: &CharGrid, x: i64, y: i64) -> i32{
    let mut count = 0;
    for (dx,dy) in DIRS{
        let mut tx = x;
        let mut ty = y;
        loop {
            tx += dx;
            ty += dy;
            if !grid.is_on_grid(tx, ty) {break;}
            let ch = grid.try_get(tx,ty).unwrap();
            if ch == '.' {continue;}
            if ch == '#'{count += 1;}
            break;
        }
    }
    count
}

fn sim2(grid: &mut CharGrid) -> bool{
    let mut changed = Vec::new();
    for y in 0..grid.h{
        for x in 0..grid.w{
            let ch = grid.try_get(x, y).unwrap();
            if ch == 'L'{
                if count_neighbors2(grid, x, y) == 0 {changed.push((x,y,'#'));}
            }
            else if ch == '#'{
                if count_neighbors2(grid, x, y) > 4 {changed.push((x,y,'L'));}
            }
        }
    }
    if changed.len() == 0 {return false;}
    for (x,y,ch) in changed{
        grid.try_set(x, y, ch);
    }
    true
}

fn pt1(input: &str){
    let mut grid = CharGrid::parse(input);
    let mut ans = 0;
    let mut steps = 0;
    while sim(&mut grid) {
        steps += 1;
    }
    for ch in grid.data{
        if ch == '#' {ans += 1;}
    }
    println!("ans: {ans} in {steps} steps");
}

fn pt2(input: &str){
    let mut grid = CharGrid::parse(input);
    let mut ans = 0;
    let mut steps = 0;
    while sim2(&mut grid) {
        // println!("steps: {steps}");
        steps += 1;
        // if steps > 3 {break;}
    }
    for ch in &grid.data{
        if *ch == '#' {ans += 1;}
    }
    // grid.print();
    println!("ans: {ans} in {steps} steps");

}

pub fn run(part: i32, input:&str){
    if part == 1 {pt1(input);}
    else if part == 2 {pt2(input);}
    else{
        pt1(input);
        pt2(input);
    }
}

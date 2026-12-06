use std::{collections::HashSet, println};

use crate::char_grid::CharGrid;

fn step3d(grid: HashSet<(i64, i64, i64)>) -> HashSet<(i64, i64, i64)>{
    let mut res = HashSet::new();
    let mut adj = HashSet::new();
    for coord in grid.clone().into_iter(){
        let mut neighbors = 0;
        let (x,y,z) = coord;
        for dx in (-1)..2{
            for dy in (-1)..2{
                for dz in (-1)..2{
                    if dx == 0 && dy == 0 && dz == 0 {continue;}
                    let co = (x+dx,y+dy,z+dz);
                    if grid.contains(&co) {neighbors += 1;}
                    else {adj.insert(co);}
                }
            }
        }
        if neighbors == 2 || neighbors == 3 {res.insert(coord);}
    }
    for coord in adj{
        let mut neighbors = 0;
        let (x,y,z) = coord;
        for dx in (-1)..2{
            for dy in (-1)..2{
                for dz in (-1)..2{
                    if dx == 0 && dy == 0 && dz == 0 {continue;}
                    let co = (x+dx,y+dy,z+dz);
                    if grid.contains(&co) {neighbors += 1;}
                }
            }
        }
        if neighbors == 3 {res.insert(coord);}
    }
    res
}

fn step4d(grid: HashSet<(i64, i64, i64, i64)>) -> HashSet<(i64, i64, i64, i64)>{
    let mut res = HashSet::new();
    let mut adj = HashSet::new();
    for coord in grid.clone().into_iter(){
        let mut neighbors = 0;
        let (x,y,z,w) = coord;
        for dx in (-1)..2{
            for dy in (-1)..2{
                for dz in (-1)..2{
                    for dw in (-1)..2{
                        if dx == 0 && dy == 0 && dz == 0 && dw == 0 {continue;}
                        let co = (x+dx,y+dy,z+dz,w+dw);
                        if grid.contains(&co) {neighbors += 1;}
                        else {adj.insert(co);}
                    }
                }
            }
        }
        if neighbors == 2 || neighbors == 3 {res.insert(coord);}
    }
    for coord in adj{
        let mut neighbors = 0;
        let (x,y,z,w) = coord;
        for dx in (-1)..2{
            for dy in (-1)..2{
                for dz in (-1)..2{
                    for dw in (-1)..2{
                        if dx == 0 && dy == 0 && dz == 0 && dw == 0 {continue;}
                        let co = (x+dx,y+dy,z+dz,w+dw);
                        if grid.contains(&co) {neighbors += 1;}
                    }
                }
            }
        }
        if neighbors == 3 {res.insert(coord);}
    }
    res
}

fn pt1(input: &str){
    let char_grid = CharGrid::parse(input);
    let mut grid: HashSet<(i64, i64, i64)> = HashSet::new();
    for y in 0..char_grid.h{
        for x in 0..char_grid.w{
            if char_grid.try_get(x, y).unwrap() == '#'{
                grid.insert((x,y,0));
            }
        }
    }
    for _ in 0..6{
        grid = step3d(grid);
    }
    println!("ans: {}", grid.len());
}

fn pt2(input: &str){
    let char_grid = CharGrid::parse(input);
    let mut grid: HashSet<(i64, i64, i64, i64)> = HashSet::new();
    for y in 0..char_grid.h{
        for x in 0..char_grid.w{
            if char_grid.try_get(x, y).unwrap() == '#'{
                grid.insert((x,y,0,0));
            }
        }
    }
    for _ in 0..6{
        grid = step4d(grid);
    }
    println!("ans: {}", grid.len());

}

pub fn run(part: i32, input:&str){
    if part == 1 {pt1(input);}
    else if part == 2 {pt2(input);}
    else{
        pt1(input);
        pt2(input);
    }
}

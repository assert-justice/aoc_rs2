use std::{print, println};

use crate::{char_grid::{CARDINALS, CharGrid, Point2}, sd::scanner::{Scanner, str_scanner::StrScanner}};

fn parse(input: &str) -> (CharGrid, Vec<u8>){
    let mut scanner = StrScanner::new(input);
    let mut src = String::new();
    loop {
        if scanner.match_eol(){
            src.push('\n');
            if scanner.match_eol() {break;}
            continue;
        }
        if let Some(ch) = scanner.next() {
            src.push(ch);
        }
        else {panic!("unexpected eof");}

    }
    // loop {
    //     if(!scanner.match_char('#')) {break;}
    //     loop {
    //         if(scanner.match_eol()) {
    //             src.push('\n');
    //             break;
    //         }
    //         if let Some(ch) = scanner.next() {
    //             src.push(ch);
    //         }
    //         else {panic!("unexpected eof");}
    //     }
    // }
    let grid = CharGrid::parse(&src);
    let mut dirs = Vec::new();
    while let Some(ch) = scanner.next() {
        let dir = match ch {
            '>' => 0,
            '^' => 1,
            '<' => 2,
            'v' => 3,
            _ => {continue;}
        };
        dirs.push(dir);
    }
    (grid,dirs)
}

fn push(grid: &mut CharGrid, pos: &mut Point2, dir: u8){
    let (dx,dy) = CARDINALS[dir as usize];
    let (tx, ty) = (pos.x + dx, pos.y + dy);
    let ch = grid.try_get(tx, ty).unwrap();
    if ch == '#' {return;}
    if ch == '.'{
        *pos = Point2 { x: tx, y: ty };
        return;
    }
    // ch is a box
    assert!(ch == 'O');
    let mut x = tx;
    let mut y = ty;
    // println!("push ({}, {}), ({}, {}): {}", pos.x, pos.y, tx, ty, ch);
    loop {
        x += dx;
        y += dy;
        // print!("{x}, {y}");
        let ch = grid.try_get(x, y).unwrap();
        // print!(" '{ch}'\n");
        if ch == '#' {return;}
        if ch == 'O' {continue;}
        assert!(ch == '.');
        grid.try_set(x, y, 'O');
        grid.try_set(tx, ty, '.');
        *pos = Point2 { x: tx, y: ty };
        return;
    }
}

fn get_score(grid: &CharGrid) -> i64{
    let boxes = grid.find_all('O');
    let mut score = 0;
    for b in boxes{
        score += b.x + b.y * 100;
    }
    score
}

fn pt1(input: &str){
    let (mut grid, dirs) = parse(input);
    let mut pos = grid.find('@').unwrap();
    grid.try_set(pos.x, pos.y, '.');
    let mut idx = 0;
    // grid.print();
    // println!("{}", get_score(&grid));
    for dir in dirs{
        // println!("{idx}");
        // idx += 1;
        // if idx == 32 {break;}
        push(&mut grid, &mut pos, dir);
    }
    // grid.print();
    println!("{}", get_score(&grid));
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

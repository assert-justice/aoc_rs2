mod d15;

pub fn run(day: i32, part: i32, input: &str){
    match day {
        15 => d15::run(part, input),
        _ => panic!("bad day"),
    }
}

use crate::sd::scanner::str_scanner::StrScanner;

struct Range{
    start: i64,
    end: i64,
}

impl Range {
    fn is_in(&self, val: i64) -> bool{
        val >= self.start && val <= self.end
    }
}

fn parse_ranges(scanner: &mut StrScanner) -> Vec<Range>{
    let mut res = Vec::new();
    
    res
}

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

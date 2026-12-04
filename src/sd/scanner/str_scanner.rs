use std::str::FromStr;

use crate::sd::scanner::Scanner;

pub struct StrScanner{
    src: Vec<char>,
    head: usize,
}

impl StrScanner {
    pub fn new(src: &str) -> Self{
        Self { 
            src: src.chars().collect(), 
            head: 0 
        }
    }
}

impl Scanner for StrScanner {
    fn advance(&mut self) -> bool {
        if self.head >= self.src.len(){return false;}
        self.head += 1;
        true
    }
    
    fn peek(&self) -> char {
        if self.head >= self.src.len() {'\0'}
        else {self.src[self.head]}
    }
    
    fn reset(&mut self) {
        self.head = 0;
    }
    
    fn get_pos(&self) -> usize {
        self.head
    }
    
    fn set_pos(&mut self, pos: usize) {
        self.head = pos;
    }
}

use std::println;

pub trait Scanner{
    fn advance(&mut self) -> bool;
    fn peek(&self) -> char;
    fn reset(&mut self);
    fn get_pos(&self) -> usize;
    fn set_pos(&mut self, pos: usize);
    fn next(&mut self) -> Option<char>{
        let c = self.peek();
        if !self.advance() {return None;}
        Some(c)
    }
    fn skip(&mut self){
        loop {
            let pos = self.get_pos();
            if let Some(ch) = self.next() {
                if ch.is_whitespace() {continue;}
            }
            self.set_pos(pos);
            break;
        }
    }
    fn skip_whitespace(&mut self){
        loop {
            let pos = self.get_pos();
            if let Some(ch) = self.next() {
                if !self.match_eol() && ch.is_whitespace() {continue;}
            }
            self.set_pos(pos);
            break;
        }
    }
    fn skip_line(&mut self){
        while let Some(c) = self.next() {
            if c == '\n' {break;}
        }
    }
    fn match_char(&mut self, c: char) -> bool{
        let pos = self.get_pos();
        if let Some(ch) = self.next() {
            if c == ch {return true;}
        }
        self.set_pos(pos);
        false
    }
    fn match_any(&mut self, chars: &str) -> Option<char>{
        let pos = self.get_pos();
        if let Some(ch) = self.next(){
            if chars.contains(ch){
                return Some(ch);
            }
        }
        self.set_pos(pos);
        None
    }
    fn match_str(&mut self, pattern: &str) -> bool{
        let pos = self.get_pos();
        let mut broken = false;
        for c in pattern.chars(){
            if let Some(ch) = self.next() {
                if c == ch {continue;}
            }
            self.set_pos(pos);
            return false;
        }
        true
    }
    fn match_alpha(&mut self) -> Option<char>{
        let pos = self.get_pos();
        if let Some(ch) = self.next() {
            if ch.is_alphabetic() {return Some(ch);}
        }
        self.set_pos(pos);
        None
    }
    fn match_digit(&mut self) -> Option<char>{
        let pos = self.get_pos();
        if let Some(ch) = self.next() {
            if ch.is_digit(10) {return Some(ch);}
        }
        self.set_pos(pos);
        None
    }
    fn match_i64(&mut self) -> Option<i64>{
        let mut res = 0i64;
        if let Some(ch) = self.match_digit() {
            res = ch as i64 - 48;
        }
        else {return None;}
        loop {
            if let Some(ch) = self.match_digit() {
                res = res * 10 + ch as i64 - 48;
            }
            else {break;}
        }
        Some(res)
    }
    fn match_i64_neg(&mut self) -> Option<i64>{
        let pos = self.get_pos();
        let neg = if self.match_char('-'){
            self.skip_whitespace();
            true
        }
        else {false};
        if let Some(val) = self.match_i64() {
            if neg {Some(-val)}
            else {Some(val)}
        }
        else{
            self.set_pos(pos);
            None
        }
    }
    fn match_usize(&mut self) -> Option<usize>{
        let mut res = 0;
        if let Some(ch) = self.match_digit() {
            res = ch as usize - 48;
        }
        else {return None;}
        loop {
            if let Some(ch) = self.match_digit() {
                res = res * 10 + ch as usize - 48;
            }
            else {break;}
        }
        Some(res)
    }
    fn match_eol(&mut self) -> bool{
        if self.match_char('\n') {true}
        else if self.match_char('\r'){
            self.match_char('\n');
            true
        }
        else {false}
    }
    fn match_ident(&mut self) -> Option<String>{
        if !self.peek().is_alphabetic() {return None;}
        let mut res = String::new();
        loop {
            if let Some(c) = self.match_alpha() {
                res.push(c);
            }
            else if let Some(c) = self.match_digit() {
                res.push(c);
            }
            else {break;}
        }
        Some(res)
    }
    fn seek_ch(&mut self, c: char) -> bool{
        loop {
            if self.peek() == c {return true;}
            if self.next().is_none() {return  false;}
        }
    }
}

pub mod str_scanner;

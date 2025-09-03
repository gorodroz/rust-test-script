// src/main.rs
use std::env;

#[derive(Debug, Clone, Copy)]
struct Point{
    x: i32,
    y: i32,
}

impl Point{
    fn manhattan(&self) -> i32{
        self.x.abs() + self.y.abs()
    }
}

enum Message{
    Hello(String),
    Move(Point),
    Quit,
}

fn handle(msg: Message){
    match msg{
        Message::Hello(name) => println!("Hello, {name}!"),
        Message::Move(p) => println!("Moving to point {:?} (Manhattan distance = {})", p, p.manhattan()),
        Message::Quit => println!("Quit..."),
    }
}

fn parse_i64(s: &str) -> Result<i64, String>{
    s.parse::<i64>().map_err(|e| format!("Not a number "{s}": {e}"))
}

fn main(){
    handle(Message::Hello("World".into()));
    handle(Message::Move(Point {x:-3, y:4}));

    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        println!("(HINT) Try: cargo run -- 10 20 -5");
    }else{
        let (sum, skipped):(i64, usize)=args
            .iter()
            .map(|s| parse_i64(s))
            .fold((0, 0), |(acc, bad), r| match r{
                Ok(v) => (acc+v, bad),
                Err(e)=>{
                    eprintln!("{e}");
                    (acc, bad+1)
                }
            });

        println!("Sum ={sum}");
        if skipped >0{
            println!("(missing non-numeric arguments: {skipped})");
        }
    }
    let first_even=(1..10).find(|n| n%2==0);
    if let Some(n) = first_even{
        println!("first pair in [1,10): {n}");
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn manhattan_works(){
        let p = Point { x: -3, y: 4 };
        assert_eq!(p.manhattan(), 7);
    }
    #[test]
    fn parse_ok_and_err(){
        assert_eq!(parse_i64("42").unwarp(), 42);
        assert!(parse_i64("Not a number").is_err());
    }
}
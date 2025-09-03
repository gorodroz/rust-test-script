// src/main.rs
use std::env;
use std::fmt::Debug;
use std::ops::Add;
use std::str::FromStr;

#[derive(Debug, Clone, Copy)]
struct Point<T>{
    x: T,
    y: T,
}

impl<T> Point<T>
where
    T:Copy+Add<Output=T>+num_traits::Signed,
{
    fn manhattan(&self) -> T{
        self.x.abs() + self.y.abs()
    }
}

fn parse_value<T>(s:&str) -> Result<T, String>
where
    T:FromStr,
    <T as FromStr>::Err: Debug,
{
    s.parse::<T>().map_err(|e| format!("Not a number \"{s}\": {e:?}"))
}

fn main(){
    let p = Point{x: -3, y: 4};
    println!("Point: {:?}, manhattan: {}", p, p.manhattan());

    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        println!("Example. cargo run -- 10 20 -5");
    }else{
        let mut sum: i64 = 0;
        let mut skipped=0;

        for s in &args{
            match parse_value::<i64>(s) {
                Ok(v)=>sum+=v,
                Err(e)=>{
                    eprintln!("{e}");
                        skipped+=1;
                }
            }
        }
        println!("Sum = {sum}");
        if skipped >0{
             println!("(missing non-numeric arguments: {skipped})");
        }
    }
}


#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn manhattan_generic(){
        let p = Point { x: -3, y: 4 };
        assert_eq!(p.manhattan(), 7);
    }
    #[test]
    fn parse_ok_and_err(){
        assert_eq!(parse_value::<i64>("42").unwrap(), 42);
        assert!(parse_value::<i64>("Not a number").is_err());
    }
}
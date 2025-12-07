use std::io;
use std::cmp::Ordering;

fn main() {
    //As per instructions, dial starts at 50
    let mut dial_value: i32 = 50;
    
    let mut zero_count: i32 = 0;
    
    loop{
        
        //Get the next piece of the combo sequence
        let mut input = String::new();
    
        io::stdin()
            .read_line(&mut input)
            .expect("stdin failed");
        
        //Check for end input (\n is there because string is still unformatted;
        //there's no reason to waste time formatting twice if we KNOW it'll look like this.)
        if input == "end\n" {
            break;
        }
        
        //Replace R or L (with nothing or a minus sign respectively) to match clockwise/counterclockwise turns
        let ticks: i32 = input
            .replace("R","")
            .replace("L","-")
            .trim()
            .parse::<i32>()
            .expect("Input parsing failed!");
        
        
        //do work here AAAAAAAAAA
        
        println!("{dial_value}");
        println!("{zero_count}");
    }
    //Print final count!
    println!("{zero_count}");
}
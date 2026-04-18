use std::io;

use crate::parser::parse_function;
mod parser;

// accept user input and orchestrate other libs

fn main() {
    println!("Enter a function");
    
    let mut function = String::new();
    let mut optn = String::new();

    
    io::stdin()
        .read_line(&mut function)
        .expect("Failed to read function!");


    println!("Choose:");
    println!("1) Evaluate");
    println!("2) Derivative at point");
    println!("3) Find extrema");
    println!("4) Integral");
    println!("5) Folve f(x)=0");

    io::stdin()
        .read_line(&mut optn)
        .expect("Failed to read option!");

    function = function.trim().to_string();
    optn = optn.trim().to_string();

    let function_parsed: meval::Expr = parse_function(function.clone());

    let func = function_parsed.bind("x").unwrap();
    let vs: Vec<_> = (0..10+1).map(|i| func(i as f64)).collect();

    println!("Your function: '{function}', your choice: '{optn}'");
    println!("Parsed function result from 0 to 10, 0 <= x <= 1: {:?}", vs);
}

mod function;

use std::io;
use function::Function;


// accept user input and orchestrate other libs

fn get_x() -> f64 {
    println!("Enter x");
        let mut x = String::new();

        io::stdin()
            .read_line(&mut x)
            .expect("Failed to read x!");

        let x: f64 = x.trim().parse().expect("You must enter a number!");
    
    return x;
}

fn main() {
    println!("Enter a function");
    
    let mut function = String::new();
    let mut optn = String::new();
    let mut result = 0.0;

    
    io::stdin()
        .read_line(&mut function)
        .expect("Failed to read function!");


    println!("Choose:");
    println!("[1] Evaluate");
    println!("[2] Derivative at point");
    println!("[3] Find extrema");
    println!("[4] Integral");
    println!("[5] Folve f(x)=0");

    io::stdin()
        .read_line(&mut optn)
        .expect("Failed to read option!");

    function = function.trim().to_string();

    let func = Function::new(&function);


    optn = optn.trim().to_string();

    let optn_processed: i8 = optn.parse().expect("You must enter a number!");
    let optns: [i8; 5] = [1, 2, 3, 4, 5];

    assert!(optns.contains(&optn_processed), "You must choose one of the options above");

    if optn_processed == 1 {
        let x = get_x();

        result = func.eval(x);
    } else if optn_processed == 2 {
        let x = get_x();
        result = func.derivative(x);
    }



    // let vs: Vec<_> = (0..10+1).map(|i| func(i as f64)).collect();

    println!("Your function: '{function}', your choice: '{optn}'");
    // println!("Parsed function result from 0 to 10, 0 <= x <= 1: {:?}", vs);
    println!("Result: {result:.4}")
}

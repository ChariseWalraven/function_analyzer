use std::io;
extern crate meval;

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

    println!("Your function: '{function}', your choice: '{optn}'");
}

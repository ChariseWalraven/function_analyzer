use std::io;

fn main() {
    println!("Enter a function");
    
    let mut function = String::new();

    io::stdin()
        .read_line(&mut function)
        .expect("Failed to read line!");
    
        println!("Your function: {function}");
}

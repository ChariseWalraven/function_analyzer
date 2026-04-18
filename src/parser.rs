extern crate meval;
// convert user input into something callable

pub fn parse_function(function: String) -> meval::Expr {
    let function_parsed: meval::Expr = function.parse().unwrap();

    return function_parsed;
}
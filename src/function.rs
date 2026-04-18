// wrap the parsed function and provide .evaluate(...)

use meval::Expr;

pub struct Function {
    expr: Expr,
}

impl Function {
    pub fn new(expr_str: &str) -> Self {
        let expr = expr_str.parse::<Expr>().unwrap();
        Self { expr }
    }

    pub fn eval(&self, x: f64) -> f64 {
        let f = self.expr.clone().bind("x").unwrap();
        f(x)
    }

    pub fn derivative(&self, x: f64) -> f64 {
        let h = 1e-6;
        (self.eval(x + h)-self.eval(x))/h
    }
}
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

    pub fn integral(&self, a: f64, b:f64) -> f64 {
        // number of chunks
        let n = (b-a) as i32*50;  // 50 chunks per x
        // change in x per chunk
        let theta_x = (b-a)/n as f64;
        let mut sum = 0.0;

        for i in 0..n {
            // midpoint riemann sum
            sum+=self.eval(a+(i as f64+0.5)*theta_x);
        }

        return sum*theta_x;
    }
}
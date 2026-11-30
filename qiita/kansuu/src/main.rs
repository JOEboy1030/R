const REDUCED_TAX_RATE: f64 = 0.08;
fn main() {
    println!("Hello,Rust!");
    greet_japanese();
    let price: f64 = 1000.0;
    println!("{}",add_tax(price));
}

fn greet_japanese() {
    println!("こんにちは、らすと!");
}

fn add_tax(price: f64) -> f64 {
    price * (1.0 + REDUCED_TAX_RATE)
}

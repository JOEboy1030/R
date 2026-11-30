fn main() {
    let mut a = String::from("Hello,Rust!");
    let b = &mut a;
    b.push_str("こんにちは、らすと！");

    println!("[ {} ]が生成されました。",b);
    println!("もとの値は[ {} ]でした。",a);
}


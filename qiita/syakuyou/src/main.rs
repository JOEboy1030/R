fn main() {
    let a = String::from("Hello,Rust!");
    let length = caluclate_length(&a);

    println!("[ {} ]の文字数は, {} です。", a, length);
}

fn caluclate_length(a1: &String) -> usize {
    a1.len()
}

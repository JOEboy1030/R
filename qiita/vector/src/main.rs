fn main() {
    let mut number: Vec<i32> = Vec::new();
    let number2 = vec![1, 2, 3, 4, 5, 6];

    number.push(5);
    number.push(3);
    println!("{:?}", number);
    println!("{:?}", number2);
    println!("{}", number[1]);

    let number3 = &number2[0..5];
    println!("{:?}",number3);
    match number3.get(3) {
        Some(value) => println!("4つ目の要素は {} です", value),
        None => println!("値が存在しません"),
    }
}

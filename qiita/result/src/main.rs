// fn main() {
//     let number = "123";

//     let result = number.parse::<i32>();

//     match result {
//         Ok(value) => println!("変換成功：{}", value),
//         Err(_) => println!("変換失敗"),
//     }
// }
// 実行結果
// 変換成功：123

fn get_number() -> Result<i32, std::num::ParseIntError> {
    let number = "123".parse::<i32>()?;

    Ok(number)
}

fn main() {
    match get_number() {
        Ok(value) => println!("変換成功：{}", value),
        Err(error) => println!("変換失敗：{}", error),
    }
}

// 実行結果
// 変換成功：123

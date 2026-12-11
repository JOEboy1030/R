struct  User{
    active: bool,
    username:String,
    age: u32,
    email: String,
}

fn main() {
    let user1 = User{
        active: true,
        username: String::from("joeBoy"),
        age: 23,
        email: String::from("xxx@yyy.mmm")
    };

    let user2 = User{
        active: false,
        username: String::from("joeGirl"),
        age: 27,
        email: String::from("uuu@kkk.lll")
    };

    let copy1 = User{
        // active: false,
        username:String::from("kawasakiBoy"),
        ..user1
    } ;

    // println!("user1: {}, {}, {}, {}", user1.active, user1.username, user1.age, user1.email);
    println!("user2: {}, {}, {}, {}", user2.active, user2.username, user2.age, user2.email);
    println!("copy: {}, {}, {}, {}", copy1.active, copy1.username, copy1.age, copy1.email);
}

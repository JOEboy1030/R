struct User {
    name: String,
    age: u32,
}

impl User {
    fn introduce(&self) {
        println!("私の名前は {} です。\n年齢は {} です。", self.name,self.age);
    }
}

fn main() {
    let user = User {
        name: String::from("JOEboy"),
        age: 20,
    };

    user.introduce();
}

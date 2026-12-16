enum TrafficLight {
    Red,
    Yellow,
    Blue,
}

fn main() {
    let light = TrafficLight::Red;

    match light {
        TrafficLight::Red => println!("止まれ"),
        TrafficLight::Yellow => println!("注意"),
        TrafficLight::Blue => println!("進め"),
    }
}
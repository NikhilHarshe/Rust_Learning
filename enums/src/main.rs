// #[derive(Debug)]

// enum IpAddrKind {
//     V4, V6,
// }

// struct IpAddress {
//     address: String,
//     kind: IpAddrKind,
// }

// impl IpAddress {
//     fn new(address: &str) -> Self {
//         Self{
//             address: address.to_string(),
//             kind: IpAddrKind::V4
//         }
//     }
// }

// fn main() {
//     // let google_ip = IpAddress{
//     //     address : String::from("1.2.3.4"),
//     //     kind : IpAddrKind::V4,
//     // };

//     let google_ip = IpAddress::new("1.2.3.4");

//     route(google_ip);
//     println!("Hello, world!");
// }

// fn route(ip: IpAddress) {
//     println!("Ip address is {} of kind {:?}", ip.address, ip.kind);
// }

// #[derive(Debug)]

// enum IpAddrKind {
//     V4(String),
//     V6(String),
// }

// fn main() {
//     let home = IpAddrKind::V4(String::from("127.0.0.1"));

//     route(home);
// }

// fn route(ip: IpAddrKind) {
//     println!("Routing request to {:?}", ip);
// }


#[derive(Debug)]
enum UsState {
    Alaska,
    mesi,
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState)
}

fn main() {
    let new_coin = Coin::Penny;
    let coin_value = value_in_cents(&new_coin);
    println!("Coin value is {coin_value}");

    let new_coin = Coin::Quarter(UsState::Alaska);
    let coin_value = value_in_cents(&new_coin);
    println!("Coin value is {coin_value}");
}

fn value_in_cents(coin: &Coin) -> u8 {
    match coin {
        Coin::Penny => {
            println!("This is Penny");
            1
        }
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(UsState::Alaska) => {
            println!("Got Querter of Alaska");
            30
        }
        Coin::Quarter(state) => {
            println!("Got Quarter of value {:?}", state);
            30
        }
    }
}
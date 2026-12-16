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

#[derive(Debug)]

enum IpAddrKind {
    V4(String),
    V6(String),
}

fn main() {
    let home = IpAddrKind::V4(String::from("127.0.0.1"));

    route(home);
}

fn route(ip: IpAddrKind) {
    println!("Routing request to {:?}", ip);
}

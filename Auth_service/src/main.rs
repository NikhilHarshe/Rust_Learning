use Auth_service::auth_utils::models::Credentials;
use Auth_service::authenticate;

fn main() {
    let cred = Credentials {
        username: String::from("nikhlharshe"),
        password: String::from("Admin@123"),
    };

    authenticate(cred);
    println!("Hello, world!");
}

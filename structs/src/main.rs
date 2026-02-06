fn main() {
    println!("Hello, world!");

    let mut user1 = User {
        active: true,
        username: String::from("gabemgem"),
        sign_in_count: 1,
        email: String::from("gabemgem@example.com"),
    };

    println!("{}", user1.email);

    user1.email = String::from("test@example.com");

    println!("{}", user1.email);

    let user2 = User {
        email: String::from("another@example.com"),
        ..user1
    };

    println!("{}", user2.username);
    
    let subject = AlwaysEqual;
}


struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

struct AlwaysEqual;
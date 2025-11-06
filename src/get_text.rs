use std::io;
pub fn get_text() -> String {
    println!("Enter the text:");
    let mut text_msg = String::new();
    io::stdin().read_line(&mut text_msg).unwrap();
    return text_msg;
}

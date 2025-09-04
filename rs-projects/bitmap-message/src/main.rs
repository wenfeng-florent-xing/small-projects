use std::fs;

fn main() {
    let bitmap = read_bitmap_file();

    let message = get_user_message();

    let lines = bitmap.lines();
    for line in lines {
        for (index, c) in line.chars().into_iter().enumerate() {
            if c == ' ' {
                print!(" ");
            } else {
                print!("{}", message.chars().nth(index % message.len()).unwrap());
            }
        }
        println!();
    }
}

fn read_bitmap_file() -> String {
    fs::read_to_string("bitmap.txt").expect("Failed to read bitmap file")
}

fn get_user_message() -> String {
    let description = r#"
Bitmap Message, by Al Sweigart al@inventwithpython.com
Enter the message to display with the bitmap."#;

    println!("{}", description);

    print!("> ");
    std::io::Write::flush(&mut std::io::stdout()).expect("Failed to flush stdout");

    let mut message = String::new();
    std::io::stdin()
        .read_line(&mut message)
        .expect("Failed to read line");
    message.trim().to_string()
}

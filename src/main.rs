use std::io;

mod cmd;
mod app;

slint::include_modules!();

fn main() {
    
    let mut guess = String::new();

    println!("Yes or no");
    io::stdin()
        .read_line(&mut guess)
        .expect("ok");

    if guess.trim() == String::from("hello") {
        cmd::printperson(&mut guess);
    } else{
        let error = app::start_app();
    }

}
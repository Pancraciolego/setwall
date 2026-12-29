use std::io;
use clap::Parser;

mod cmd;
mod app;

slint::include_modules!();

#[derive(Parser)]
#[command(name = "sayhi", about = "A Simple CLI Hello World")]
struct Args{
    #[arg(short,long)]
    name: String,
}

fn main(){
    
    let argument = Args::parse();
    println!("Hi, {}!", argument.name);

}

fn run() {
    
    
    
    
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
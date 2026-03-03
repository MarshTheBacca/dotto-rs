use crossterm::{
    execute,
    terminal::{Clear, ClearType},
};
use std::io::stdout;

fn main() {
    let mut out = stdout();
    execute!(out, Clear(ClearType::All)).unwrap();

    println!("Welcome to Dotto!");
}

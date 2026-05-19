use std::fs::File;
use std::io::{self, Read};
use std::process::ExitCode;

use deckhidraw::*;

fn main() -> io::Result<ExitCode> {
    println!("Hello world!");

    let deck_hidraw = find_deck_hidraw()?;
    if deck_hidraw.is_none() {
        println!("Could not find Steam Deck hidraw controls!");
        return Ok(ExitCode::FAILURE);
    }
    let deck_hidraw = deck_hidraw.unwrap();
    println!("Opening {:?}", deck_hidraw);

    let mut dev_node = File::open(deck_hidraw)?;
    println!("Opened! {:?}", dev_node);

    loop {
        let mut buf = [0; 64];
        dev_node.read(&mut buf)?;
        let data = InputReport::from(buf);
        println!("\x1b[2J\x1b[1;1H{:#?}", data);
    }
}

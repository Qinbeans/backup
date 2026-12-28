//! What is installed as the game in tests. It asks for two sessions, with the noise of the engine
//! around that, and writes down what it is told and all that others could see. With `--cfg
//! crashes`, it only does that.

use std::fs::{File, write};
use std::io::{Write, stdin, stdout};

fn main() {
    if cfg!(crashes) {
        std::process::exit(3);
    }
    let all: Vec<String> = std::env::vars_os().map(|one| format!("{one:?}\n")).collect();
    write("env", all.concat()).unwrap();
    let flags: Vec<String> = std::env::args().skip(1).collect();
    write("flags", flags.join(" ")).unwrap();
    let mut told = String::new();
    for _ in 0..2 {
        print!("INFO: half a li\n{{\"backup\":\"session\"}}\n");
        stdout().flush().unwrap();
        stdin().read_line(&mut told).unwrap();
    }
    let mut file = File::create("told.new").unwrap();
    file.write_all(told.as_bytes()).unwrap();
    drop(file);
    // All of it is there at once.
    std::fs::rename("told.new", "told").unwrap();
}

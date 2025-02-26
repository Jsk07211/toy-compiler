//! The LIR virtual machine CLI.  It takes an LIR program as its argument and
//! runs it.
//!
//! Note: only the built-in external functions are supported.
//!
//! run with `--help` for more info.

use cflat::middle::lir;
use cflat::vm::*;

use clap::Parser;

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
struct Args {
    /// the LIR program file.  must have the extension .lir for normal LIR
    /// programs, and .lirj for LIR programs in JSON format.
    file: String,
}

fn main() {
    let args = Args::parse();

    let input = String::from_utf8(std::fs::read(&args.file).expect("file should be readable"))
        .expect("input characters should be utf8");

    let lir = if args.file.ends_with(".lir") {
        match input.parse::<lir::Program>() {
            Err(e) => panic!("{e}"),
            Ok(prog) => prog,
        }
    } else if args.file.ends_with(".lirj") {
        match serde_json::from_str::<lir::Program>(&input) {
            Err(e) => panic!("{e}"),
            Ok(prog) => prog,
        }
    } else {
        panic!("The input file must be have a .lir or .lirj extension.")
    };

    match run(&lir) {
        Ok(n) => println!("The program exited with return code {n}."),
        Err(err) => println!("The program encountered an error: {err}."),
    }
}

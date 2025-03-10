//! The LIR virtual machine CLI.  It takes an LIR program as its argument and
//! runs it.
//!
//! Note: only the built-in external functions are supported, and there is no
//! garbage collection.
//!
//! The emulated program does not read numbers from stdin is interactively, and
//! all input numbers should be provided via a file through the CLI.  If the
//! program tries to read more numbers than supplied, it encounters an error.
//! The input file should contain only 64-bit integers separated by spaces or
//! newlines.
//!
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
    program: String,
    /// the input data for the LIR program.
    input_file: Option<String>,
    /// the maximum number of instructions the LIR program is allowed to execute.
    #[arg(short, long, default_value_t = 1_000_000)]
    budget: usize,
}

fn main() {
    let args = Args::parse();

    let text = String::from_utf8(std::fs::read(&args.program).expect("file should be readable"))
        .expect("input characters should be utf8");

    let input = args.input_file.as_ref().map_or(vec![], |file| {
        String::from_utf8(std::fs::read(file).expect("file should be readable"))
            .expect("input characters should be utf8")
            .split_whitespace()
            .filter(|s| !s.is_empty())
            .map(|s| {
                s.parse::<i64>()
                    .expect("the input file should contain only numbers")
            })
            .collect()
    });

    let lir = if args.program.ends_with(".lir") {
        match text.parse::<lir::Program>() {
            Err(e) => panic!("{e}"),
            Ok(prog) => prog,
        }
    } else if args.program.ends_with(".lirj") {
        match serde_json::from_str::<lir::Program>(&text) {
            Err(e) => panic!("{e}"),
            Ok(prog) => prog,
        }
    } else {
        panic!("The input file must be have a .lir or .lirj extension.")
    };

    match run(&lir, input, args.budget) {
        Ok((n, output)) => {
            for n in output {
                println!("{n}");
            }
            println!("The program exited with return code {n}.");
        }
        Err(err) => println!("The program encountered an error: {err}."),
    }
}

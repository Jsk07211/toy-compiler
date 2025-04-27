//! the main compiler binary. takes a file whose format is determined by its
//! extension and an optional output format (a compiled executable by default).
//!
//! input file extensions:
//! - *.cb : cflat source code
//! - *.astj : cflat AST in JSON format
//! - *.lir : lir source code
//! - *.lirj : lir in JSON format
//!
//! run with `--help` for more info.

use cflat::{
    back::riscv,
    front::{ast, lex::lex, lower::lower},
    middle::{
        self,
        lir::{self, dump_cfg_of_whole_program},
    },
    utils::{as_json, Unvalidated},
};

use clap::{Parser, ValueEnum};
use std::io::Write;

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
struct Args {
    /// the input file
    file: String,
    /// the output format
    #[arg(value_enum, short, long, default_value_t = Output::Exec)]
    out: Output,
    /// optimizations to apply
    #[arg(value_enum, short = 'O', long)]
    opt: Vec<Optimization>,
    /// compile without the GC
    #[arg(long = "no-gc", default_value_t = false)]
    no_gc: bool,
}

const GCC: &str = "riscv64-unknown-linux-gnu-gcc";
const RUNTIME_LIB_GC: &str = "runtime/cflat_lib_riscv_gc.c";
const RUNTIME_LIB_NO_GC: &str = "runtime/cflat_lib_riscv.c";
const RUNTIME_DIR: &str = "runtime";

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, ValueEnum)]
enum Output {
    /// List of tokens
    Tokens,
    /// pretty-printed cflat source code
    Source,
    /// the ast data structure.  requires the program to be valid.
    Ast,
    /// the ast in JSON format.  requires the program to be valid.
    AstJson,
    /// lir source code
    Lir,
    /// lir in JSON format
    LirJson,
    /// the resulting assembly code
    Asm,
    /// an executable (as a new file)
    Exec,
    /// control-flow graph for the LIR program
    Dot,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, ValueEnum)]
enum Optimization {
    /// Constant folding and propagation
    ConstProp,
    /// Dead store elimination
    Dse,
}

fn main() {
    let args = Args::parse();

    let input = String::from_utf8(std::fs::read(&args.file).expect("file should be readable"))
        .expect("input characters should be utf8");

    if args.out == Output::Tokens {
        let lexed_string = lex(&input);
        for (token, lexeme) in lexed_string.iter() {
            println!("{token}: {lexeme}");
        }
        return;
    }

    // if the input represents a cflat program yields a parsed and validated ast::Program, otherwise None.
    let cflat = if args.file.ends_with(".cb") {
        match input.parse::<ast::Program<Unvalidated>>() {
            Err(e) => panic!("{e}"),
            Ok(prog) => match prog.validate() {
                Err((_, e)) => panic!("{e}"),
                Ok(prog) => Some(prog),
            },
        }
    } else if args.file.ends_with(".astj") {
        match serde_json::from_str::<ast::Program<Unvalidated>>(&input) {
            Err(e) => panic!("{e}"),
            Ok(prog) => match prog.validate() {
                Err((_, e)) => panic!("{e}"),
                Ok(prog) => Some(prog),
            },
        }
    } else {
        None
    };
    let lir = || {
        let lir = if let Some(prog) = cflat.clone() {
            lower(prog)
        } else if args.file.ends_with(".lir") {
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
            unreachable!()
        };
        args.opt.iter().fold(lir, |lir, pass| match pass {
            Optimization::ConstProp => middle::opt::constant_prop::constant_prop(lir),
            Optimization::Dse => middle::opt::dead_store_elimination::dead_store_elim(lir),
        })
    };

    let prog = || {
        cflat
            .clone()
            .expect("The input program should be a valid cflat program.")
    };

    match args.out {
        Output::Source => println!("{}", prog()),
        Output::Ast => println!("{:?}", prog()),
        Output::AstJson => println!("{}", as_json(&prog())),
        Output::Lir => println!("{}", lir()),
        Output::LirJson => println!("{}", as_json(&lir())),
        Output::Asm => println!("{}", codegen(&lir())),
        Output::Exec => {
            let asm = codegen(&lir());

            // the resulting executable's name.
            let exec_file = args
                .file
                .strip_suffix(".cb")
                .or_else(|| args.file.strip_suffix(".astj"))
                .or_else(|| args.file.strip_suffix(".lir"))
                .or_else(|| args.file.strip_suffix(".lirj"))
                .unwrap()
                .to_string();

            let runtime_lib = if args.no_gc {
                RUNTIME_LIB_NO_GC
            } else {
                RUNTIME_LIB_GC
            };
            compile(asm, exec_file, runtime_lib);
        }
        Output::Tokens => unreachable!("Lexing should have been handled by this point."),
        Output::Dot => {
            println!("{}", dump_cfg_of_whole_program(&lir()));
        }
    }
}

// generates assembly code from the given LIR program using the given backend.
// panics if the backend does not support LIR.
fn codegen(program: &lir::Program) -> String {
    use riscv::*;
    gen_asm(&reg_alloc::spill_all::reg_alloc(gen_code(program).unwrap()))
}

// compiles the given assembly along with the cflat runtime library using gcc.
// the backend is passed to decide which gcc binary to use.
fn compile(asm: String, exec_file: String, runtime_lib: &str) {
    use std::process::*;

    // a temporary file to contain the assembly for compilation.
    let mut asm_file = tempfile::Builder::new()
        .suffix(".s")
        .tempfile()
        .unwrap_or_else(|e| panic!("{e}"));

    asm_file
        .as_file_mut()
        .write_all(asm.as_bytes())
        .unwrap_or_else(|e| panic!("{e}"));

    // use gcc to compile assembly along with runtime library.
    let gcc_output = Command::new(GCC)
        .args([
            "-g",
            "-I",
            RUNTIME_DIR,
            runtime_lib,
            asm_file.path().to_str().unwrap(),
            "-o",
            &exec_file,
        ])
        .output()
        .unwrap_or_else(|e| panic!("{e}"));

    if !gcc_output.status.success() {
        panic!("gcc failure: {gcc_output:?}");
    }
}

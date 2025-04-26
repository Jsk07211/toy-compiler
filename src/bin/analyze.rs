//! the main analysis CLI. it takes a file whose format is determined by its
//! extension and the analysis to run.  then, it converts the input file to LIR
//! if necessary, and runs the given analysis.
//!
//! input file extensions:
//! - *.cb : cflat source code
//! - *.astj : cflat AST in JSON format
//! - *.lir : lir source code
//! - *.lirj : lir in JSON format
//!
//! run with `--help` for more info.

use cflat::{
    front::{ast, lower::lower},
    middle::analysis,
    middle::lir,
    utils::Unvalidated,
};

use clap::{Parser, ValueEnum};
use std::{collections::BTreeSet, sync::LazyLock};

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
struct Args {
    /// the input file
    file: String,
    /// the analysis to run
    #[arg(value_enum)]
    analysis: Analysis,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, ValueEnum)]
enum Analysis {
    /// Constant propagation
    ConstProp,
    /// Reaching definitions
    ReachingDefs,
    /// Liveness
    Liveness,
}

fn main() {
    let args = Args::parse();

    let input = String::from_utf8(std::fs::read(&args.file).expect("file should be readable"))
        .expect("input characters should be utf8");

    // if the input represents a cflat program yields a parsed but unvalidated ast::Program, otherwise None.
    let parsed = if args.file.ends_with(".cb") {
        Some(input.parse::<ast::Program<Unvalidated>>().unwrap())
    } else if args.file.ends_with(".astj") {
        Some(serde_json::from_str::<ast::Program<Unvalidated>>(&input).unwrap())
    } else {
        None
    };

    // get a parsed and valid cflat program from the input.
    let cflat = LazyLock::new(|| {
        parsed.clone().map(|parsed| match parsed.validate() {
            Err((_, e)) => panic!("{e}"),
            Ok(prog) => prog,
        })
    });

    let lir = {
        if let Some(prog) = cflat.clone() {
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
        }
    };

    match args.analysis {
        Analysis::ReachingDefs => {
            for func in lir.functions().keys() {
                let result = analysis::reaching_defs::analyze(&lir, *func);
                println!("fixpoint for {func}:");
                for (bb, pre) in result.0 {
                    println!("{bb}:\n{pre}\n");
                }
            }
        }
        Analysis::Liveness => {
            for func in lir.functions().keys() {
                let result = analysis::liveness::analyze(&lir, *func);
                println!("fixpoint for {func}:");
                for ((bb, i), post) in &result.1 {
                    println!("- {bb}.{i}: {post}\n");
                }

                print!("live_insts = {{");

                for (bb, i) in result
                    .1
                    .values()
                    .flat_map(|env| env.live_defs.iter())
                    .collect::<BTreeSet<_>>()
                {
                    print!("{bb}.{i}, ");
                }
                println!("}}");
            }
        }
        Analysis::ConstProp => {
            for func in lir.functions().keys() {
                let result = analysis::constant_prop::analyze(&lir, *func);
                println!("fixpoint for {func}:");
                for (bb, pre) in result.0 {
                    println!("{bb}:\n{pre}\n");
                }
            }
        }
    }
}

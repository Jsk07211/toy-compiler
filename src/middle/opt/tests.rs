use collapse::*;

use crate::middle::lir::Program;

mod constant_prop;
mod dead_store_elimination;

// Read given test file, run given analysis, and compare its results to the
// expected results from given result file.
//
// This file checks only the pre state for each basic block.
#[allow(dead_code)]
fn run_test(test_name: &str, pass: fn(Program) -> Program, pass_name: &str) {
    let read = |input_file: &str| {
        String::from_utf8(
            std::fs::read(input_file)
                .unwrap_or_else(|_| panic!("Could not read the input file {}", input_file)),
        )
        .expect("The input file does not contain valid utf-8 text")
    };

    let input_program = read(&format!("test-data/{test_name}.lir"))
        .parse::<Program>()
        .unwrap();

    let output_program = pass(input_program);

    let actual = output_program.to_string();

    let expected = read(&format!("test-data/{test_name}.{pass_name}.lir"));

    collapsed_eq!(&actual, &expected);
}

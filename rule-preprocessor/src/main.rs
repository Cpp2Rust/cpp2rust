// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![feature(rustc_private)]

extern crate rustc_driver;
extern crate rustc_hir;
extern crate rustc_infer;
extern crate rustc_interface;
extern crate rustc_middle;
extern crate rustc_span;
extern crate rustc_trait_selection;

// Not used directly, but depending on it makes cargo report the artifacts of
// the rules crate's dependencies, which are needed to type-check rule files.
extern crate rules as _;

mod ir;
mod semantic;
mod standards;
mod syntactic;

use std::path::PathBuf;

use semantic::SemanticAnalysis;
use standards::Signatures;
use syntactic::SyntacticAnalysis;

fn main() {
    let args: Vec<_> = std::env::args().skip(1).map(PathBuf::from).collect();
    let [out, in_dir, index] = args.as_slice() else {
        panic!("usage: rule-preprocessor <out-dir> <rule-dir> <index of the C++ side>");
    };
    SemanticAnalysis::run(
        SyntacticAnalysis::run(&std::fs::canonicalize(in_dir).unwrap()),
        Signatures::read(index),
        out,
    )
    .write_ir(out);
}

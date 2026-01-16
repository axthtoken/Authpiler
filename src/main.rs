use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::exit;

mod compiler;
mod diagnostics;
mod ir;
mod frontend;
mod backend;
mod optimizer;
mod runtime;
mod api;
mod utils;

use compiler::driver::CompilerDriver;
use compiler::config::{CompilerConfig, TargetTriple, OptimizationLevel};
use diagnostics::reporter::Reporter;

fn print_usage() {
    eprintln!(
        "usage: ucc <input> --lang <language> --target <target> [options]

options:
    --lang <language>        source language (c, python, js, lua, rust, etc)
    --target <target>        output target (native, wasm, llvm, jvm, dotnet)
    -O0 | -O1 | -O2 | -O3    optimization level
    -o <file>                output file
    --emit-ir                emit IR instead of binary
    --run                    execute after compile
    --help                   show this message"
    );
}

fn parse_args() -> CompilerConfig {
    let mut args = env::args().skip(1);

    let mut input: Option<PathBuf> = None;
    let mut language: Option<String> = None;
    let mut target: Option<TargetTriple> = None;
    let mut output: Option<PathBuf> = None;
    let mut opt_level = OptimizationLevel::O2;
    let mut emit_ir = false;
    let mut run = false;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--lang" => {
                language = Some(args.next().unwrap_or_else(|| {
                    eprintln!("missing value for --lang");
                    exit(1);
                }));
            }
            "--target" => {
                let t = args.next().unwrap_or_else(|| {
                    eprintln!("missing value for --target");
                    exit(1);
                });
                target = Some(TargetTriple::from_str(&t).unwrap_or_else(|| {
                    eprintln!("unknown target: {}", t);
                    exit(1);
                }));
            }
            "-o" => {
                output = Some(PathBuf::from(args.next().unwrap_or_else(|| {
                    eprintln!("missing value for -o");
                    exit(1);
                })));
            }
            "--emit-ir" => emit_ir = true,
            "--run" => run = true,
            "-O0" => opt_level = OptimizationLevel::O0,
            "-O1" => opt_level = OptimizationLevel::O1,
            "-O2" => opt_level = OptimizationLevel::O2,
            "-O3" => opt_level = OptimizationLevel::O3,
            "--help" => {
                print_usage();
                exit(0);
            }
            _ => {
                if input.is_none() {
                    input = Some(PathBuf::from(arg));
                } else {
                    eprintln!("unknown argument: {}", arg);
                    exit(1);
                }
            }
        }
    }

    let input = input.unwrap_or_else(|| {
        print_usage();
        exit(1);
    });

    let language = language.unwrap_or_else(|| {
        eprintln!("--lang is required");
        exit(1);
    });

    let target = target.unwrap_or_else(|| {
        eprintln!("--target is required");
        exit(1);
    });

    CompilerConfig {
        input,
        language,
        target,
        output,
        optimization: opt_level,
        emit_ir,
        run,
    }
}

fn main() {
    let config = parse_args();
    let reporter = Reporter::new();

    let source = fs::read_to_string(&config.input).unwrap_or_else(|e| {
        reporter.fatal(format!(
            "failed to read input {}: {}",
            config.input.display(),
            e
        ));
    });

    let mut driver = CompilerDriver::new(config, reporter);

    match driver.compile(source) {
        Ok(result) => {
            if result.executed {
                return;
            }
        }
        Err(_) => exit(1),
    }
}
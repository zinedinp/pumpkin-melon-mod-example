//! Pack `hello/` into a zip. Compiles the inner crate for each `--targets`
//! triple, then zips content + `native/<triple>/` + `wasm/`.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut targets: Vec<String> = Vec::new();
    let mut out = PathBuf::from("dist/hello.zip");
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print_help();
                return ExitCode::SUCCESS;
            }
            "--out" => match args.next() {
                Some(path) => out = PathBuf::from(path),
                None => {
                    eprintln!("--out needs a path");
                    return ExitCode::from(2);
                }
            },
            "--targets" => match args.next() {
                Some(list) => {
                    targets.extend(
                        list.split(',')
                            .map(str::trim)
                            .filter(|s| !s.is_empty())
                            .map(str::to_owned),
                    );
                }
                None => {
                    eprintln!("--targets needs a comma-separated list");
                    return ExitCode::from(2);
                }
            },
            other => {
                eprintln!("unknown argument: {other}");
                print_help();
                return ExitCode::from(2);
            }
        }
    }
    if targets.is_empty() {
        targets.extend(["host".to_owned(), "wasm".to_owned()]);
    }

    let mut triples = Vec::new();
    for name in &targets {
        match pumpkin_mod::resolve_target(name) {
            Some(triple) => triples.push(triple),
            None => {
                eprintln!("unknown target '{name}'. known:");
                for t in pumpkin_mod::TARGETS {
                    eprintln!("  {}  {}", t.alias, t.triple);
                }
                return ExitCode::from(2);
            }
        }
    }

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("hello");
    println!("packing {} -> {}", root.display(), out.display());
    println!("targets: {}", triples.join(", "));
    match pumpkin_mod::pack_dir(&root, &out, &triples) {
        Ok(steps) => {
            for step in steps {
                if let Some(note) = &step.note {
                    if step.output.as_os_str().is_empty() {
                        println!("  {}  skipped ({note})", step.triple);
                    } else {
                        println!(
                            "  {}  {}ms  {}  ({note})",
                            step.triple,
                            step.millis,
                            step.output.display()
                        );
                    }
                } else {
                    println!(
                        "  {}  {}ms  {}",
                        step.triple,
                        step.millis,
                        step.output.display()
                    );
                }
            }
            println!("wrote {}", out.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn print_help() {
    eprintln!(
        "\
pack a Melon/Pumpkin zip-mod

  cargo run --release -- --targets host,wasm --out dist/hello.zip

aliases: host, linux-x64, linux-arm64, windows-x64, macos-arm64, macos-x64, wasm
         or a full rustc triple

default targets: host,wasm
default output:  dist/hello.zip

needs rustc 1.99 and `rustup target add` for each rustc triple.
linux-arm64 from x86_64 uses rust-lld (no_std). windows-x64 from Linux uses mingw.
macos needs a Mac."
    );
}

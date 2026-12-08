#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-or-later
//! sigmaos-emoji — emoji font CLI.
//!
//! Usage:
//!   sigmaos-emoji fonts       # emoji-capable fonts
//!   sigmaos-emoji status      # presence verdict
//!   sigmaos-emoji coverage    # probe emoji coverage
//!   sigmaos-emoji audit       # fallback problems
//!   sigmaos-emoji chain       # fontconfig emoji config files

use emoji_font_support as lib;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str).unwrap_or("status") {
        "fonts" => {
            for f in lib::emoji_fonts() {
                println!("{:<30} {}", f.family, f.file);
            }
            ExitCode::SUCCESS
        }
        "status" => {
            let (ok, notes) = lib::status();
            for n in &notes {
                println!("{n}");
            }
            if ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        "coverage" => {
            for (cp, font, ok) in lib::coverage(lib::PROBE_EMOJI) {
                println!("U+{cp:04X} {} {}", if ok { "OK " } else { "FAIL" }, font);
            }
            ExitCode::SUCCESS
        }
        "audit" => {
            let a = lib::audit();
            if a.is_empty() {
                println!("emoji coverage OK");
                ExitCode::SUCCESS
            } else {
                for f in &a {
                    println!("FINDING {f}");
                }
                ExitCode::FAILURE
            }
        }
        "chain" => {
            for p in lib::fallback_chain() {
                println!("{p}");
            }
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("usage: sigmaos-emoji <fonts|status|coverage|audit|chain>");
            ExitCode::from(2)
        }
    }
}

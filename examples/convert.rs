//! Convert a sheet from any format this crate reads to any it writes.
//!
//! ```text
//! cargo run --example convert -- [--strict] in.tnz out.xdts [out.ditis …]
//! ```
//!
//! The input is told apart by its contents, the outputs by their
//! extensions: `.xdts`, `.tdts`, `.sts`, and `.ditis` or `.json`.
//!
//! A TDTS file with 兼用カット holds several cuts, each a sheet of its own.
//! A TDTS output gets them all, as one file; any other output gets one file
//! per cut, numbered: `out.xdts` becomes `out_1.xdts`, `out_2.xdts`, …
//!
//! What an output has no place for is said on standard error before it is
//! written (see `Sheet::losses`). With `--strict`, an output that would lose
//! anything is not written at all, and the run fails.

use std::process::ExitCode;

use xdts::{Format, Sheet};

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let strict = args.first().is_some_and(|a| a == "--strict");
    if strict {
        args.remove(0);
    }
    let [input, outputs @ ..] = args.as_slice() else {
        eprintln!("usage: convert [--strict] IN OUT [OUT …]");
        return ExitCode::FAILURE;
    };
    if outputs.is_empty() {
        eprintln!("usage: convert [--strict] IN OUT [OUT …]");
        return ExitCode::FAILURE;
    }
    match run(input, outputs, strict) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

/// Every cut in the file: one for every format but a TDTS with 兼用カット.
fn read(input: &str) -> Result<Vec<Sheet>, Box<dyn std::error::Error>> {
    let bytes = std::fs::read(input)?;
    match xdts::from_bytes(&bytes) {
        Err(xdts::Error::Cuts(_)) => Ok(xdts::tdts::cuts_from_str(std::str::from_utf8(&bytes)?)?),
        other => Ok(vec![other?]),
    }
}

/// `out.xdts` as the `n`th of several: `out_1.xdts`, counting from 1.
fn numbered(out: &str, n: usize) -> String {
    match out.rsplit_once('.') {
        Some((stem, ext)) => format!("{stem}_{n}.{ext}"),
        None => format!("{out}_{n}"),
    }
}

/// Whether every output was written.
fn run(input: &str, outputs: &[String], strict: bool) -> Result<bool, Box<dyn std::error::Error>> {
    let cuts = read(input)?;
    let opts = xdts::WriteOptions::default();
    let mut all = true;
    for out in outputs {
        let ext = out.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase());
        let format = match ext.as_deref() {
            Some("xdts") => Format::Xdts,
            Some("tdts") => Format::Tdts,
            Some("ditis" | "json") => Format::Ditis,
            Some("sts") => Format::Sts,
            _ => return Err(format!("{out}: no format for this extension").into()),
        };
        // TDTS holds every cut in one file; the others one cut to a file.
        let files: Vec<(String, &[Sheet])> = if format == Format::Tdts || cuts.len() == 1 {
            vec![(out.clone(), &cuts[..])]
        } else {
            (0..cuts.len())
                .map(|i| (numbered(out, i + 1), &cuts[i..=i]))
                .collect()
        };
        for (path, sheets) in files {
            let losses: Vec<_> = sheets.iter().flat_map(|s| s.losses(format)).collect();
            for loss in &losses {
                let what = if loss.refused {
                    "cannot write"
                } else {
                    "loses"
                };
                eprintln!("{path}: {what}: {loss}");
            }
            if losses.iter().any(|l| l.refused) || (strict && !losses.is_empty()) {
                eprintln!("{path}: not written");
                all = false;
                continue;
            }
            let sheet = &sheets[0];
            let bytes = match format {
                Format::Xdts => xdts::xdts::to_string(sheet, &opts).into_bytes(),
                Format::Tdts => xdts::tdts::cuts_to_string(sheets, &opts).into_bytes(),
                Format::Ditis => xdts::ditis::to_string(sheet, &opts)?.into_bytes(),
                _ => xdts::sts::to_bytes(sheet)?,
            };
            std::fs::write(&path, bytes)?;
        }
    }
    Ok(all)
}

//! Convert a sheet from any format this crate reads to any it writes.
//!
//! ```text
//! cargo run --example convert -- [--strict] in.tnz out.xdts [out.ditis …]
//! ```
//!
//! The input is told apart by its contents, the outputs by their
//! extensions: `.xdts`, `.tdts`, `.sts`, and `.ditis` or `.json`.
//!
//! What an output has no place for is said on standard error before it is
//! written (see `Sheet::losses`). With `--strict`, an output that would lose
//! anything is not written at all, and the run fails.

use std::process::ExitCode;

use xdts::Format;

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

/// Whether every output was written.
fn run(input: &str, outputs: &[String], strict: bool) -> Result<bool, Box<dyn std::error::Error>> {
    let sheet = xdts::from_bytes(&std::fs::read(input)?)?;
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
        let losses = sheet.losses(format);
        for loss in &losses {
            let what = if loss.refused {
                "cannot write"
            } else {
                "loses"
            };
            eprintln!("{out}: {what}: {loss}");
        }
        if losses.iter().any(|l| l.refused) || (strict && !losses.is_empty()) {
            eprintln!("{out}: not written");
            all = false;
            continue;
        }
        let bytes = match format {
            Format::Xdts => xdts::xdts::to_string(&sheet, &opts).into_bytes(),
            Format::Tdts => xdts::tdts::to_string(&sheet, &opts).into_bytes(),
            Format::Ditis => xdts::ditis::to_string(&sheet, &opts)?.into_bytes(),
            _ => xdts::sts::to_bytes(&sheet)?,
        };
        std::fs::write(out, bytes)?;
    }
    Ok(all)
}

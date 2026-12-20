// SPDX-License-Identifier: MIT
// Copyright (c) 2026 sol pbc
use smile::compact::{Scene, compile};
use std::io::{Read, Write};
const USAGE: &str = "scene pack INPUT.svg OUTPUT.smile [SEQUENCE]\nscene unpack INPUT.smile OUTPUT.svg\nscene inspect INPUT.smile";

fn run() -> Result<(), String> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if matches!(args.as_slice(),[flag] if flag=="--help" || flag=="-h") {
        println!("{USAGE}");
        return Ok(());
    }
    let [action, input, rest @ ..] = args.as_slice() else {
        return Err(USAGE.into());
    };
    let mut bytes = Vec::new();
    std::fs::File::open(input)
        .and_then(|f| f.take(65537).read_to_end(&mut bytes))
        .map_err(|e| format!("{input}: {e}"))?;
    let write = |p: &str, data: &[u8]| {
        std::fs::File::create_new(p)
            .and_then(|mut f| f.write_all(data))
            .map_err(|e| format!("{p}: {e}"))
    };
    match (action.as_str(), rest) {
        ("pack", [out, ..]) if rest.len() <= 2 => {
            let seq = rest
                .get(1)
                .map_or(Ok(1), |s| s.parse::<u16>())
                .map_err(|_| "expected sequence 1..65535")?;
            let data = compile(
                std::str::from_utf8(&bytes).map_err(|_| "expected UTF-8 SVG")?,
                seq,
            )?;
            write(out, &data)?;
            bytes = data;
        }
        ("unpack", [out]) => write(out, Scene::read(&bytes)?.svg().as_bytes())?,
        ("inspect", []) => {
            Scene::read(&bytes)?;
        }
        _ => return Err(USAGE.into()),
    }
    println!(
        "v{} · sequence {} · {} shapes · {} tracks · {} bytes",
        bytes[2],
        u16::from_le_bytes([bytes[6], bytes[7]]),
        bytes[3],
        bytes[4],
        bytes.len()
    );
    Ok(())
}
fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            std::process::ExitCode::FAILURE
        }
    }
}

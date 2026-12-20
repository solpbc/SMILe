// SPDX-License-Identifier: MIT
// Copyright (c) 2026 sol pbc
fn main() -> Result<(), String> {
    let files = std::env::args().skip(1);
    if files.len() == 0 {
        return Err("usage: check FILE.svg ...".into());
    }
    for file in files {
        let xml = std::fs::read_to_string(&file).map_err(|e| e.to_string())?;
        let scene = smile::Scene::parse(&xml).map_err(|e| format!("{file}: {e}"))?;
        let (nodes, tracks, words) = scene.cost();
        println!("{file}: {nodes} nodes, {tracks} tracks, {words} path words")
    }
    Ok(())
}

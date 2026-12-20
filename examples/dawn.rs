// SPDX-License-Identifier: MIT
// Copyright (c) 2026 sol pbc
use smile::compact::{self, Scene};

fn main() -> Result<(), String> {
    let bytes = compact::compile(include_str!("../art/sunrise.svg"), 7)?;
    let scene = Scene::read(&bytes)?;
    let mut pose = vec![[0.0; 4]; usize::from(bytes[3])];
    let presses = [(100, b'a', Some([72.0, 108.0]))];
    let motion = scene.sample(900, &presses, &mut pose)?;
    assert_eq!(pose[12], [72.0, 108.0, 42.0, 0.0]);
    assert_eq!(motion, compact::Motion::Burst);
    Ok(())
}

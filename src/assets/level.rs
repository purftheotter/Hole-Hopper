use std::fs;

use rapier2d::math::Vec2;
use serde_json::{from_str, to_string};

use crate::{components::platform::RawPlatformComponent, system_utils::asset_path};

use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize,)]
pub struct Level {
    pub player_spawn_point: Vec2,
    pub end_point: Vec2,
    pub platforms: Vec<RawPlatformComponent>
}

pub fn import_level(path: &str) -> Result<Level, String> {
    let path = asset_path(path);
    let json = std::fs::read_to_string(path)
        .map_err(|e| e.to_string())?;

    let level = from_str::<Level>(&json)
        .map_err(|e| e.to_string())?;

    Ok(level)
}

pub fn export_level_to_file(level: &Level, path: &str, ) -> Result<(), String> {
    let path = asset_path(path);
    let level_string = to_string(level).map_err(|e| e.to_string())?;

    fs::write(path, level_string).map_err(|e| e.to_string())?;


    Ok(())
}

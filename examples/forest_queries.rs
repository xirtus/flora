// SPDX-License-Identifier: MPL-2.0

use bevy_math::Vec2;
use foreplay_flora::build_world;
use foreplay_flora::world::WorldConfig;

fn main() {
    let (_, forest) = build_world(WorldConfig {
        seed: 1,
        size: 512.0,
        grid: 129,
        trees: 1_600,
        understory: 800,
    });

    let area_min = Vec2::splat(-64.0);
    let area_max = Vec2::splat(64.0);
    let trunks = forest.trees_in(area_min, area_max);
    let center_height = forest.terrain.height(0.0, 0.0);
    println!("Terrain at origin: {center_height:.2} m");
    println!(
        "Trunk colliders in the central 128 m square: {}",
        trunks.len()
    );
}

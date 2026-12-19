// SPDX-License-Identifier: MPL-2.0

use foreplay_flora::build_world;
use foreplay_flora::env::Env;
use foreplay_flora::render::{FloraRenderer, Quality, Show, View};
use foreplay_flora::views;
use foreplay_flora::world::WorldConfig;
use std::error::Error;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args_os().skip(1);
    let output = args
        .next()
        .map_or_else(|| PathBuf::from("captures"), PathBuf::from);
    let seed = args
        .next()
        .map(|value| value.to_string_lossy().parse::<u64>())
        .transpose()?
        .unwrap_or(1);
    if args.next().is_some() {
        return Err("usage: gallery [OUTPUT_DIR] [SEED]".into());
    }

    let config = WorldConfig {
        seed,
        size: 2048.0,
        grid: 513,
        trees: 72_000,
        understory: 42_000,
    };
    let (models, forest) = build_world(config);
    let (trees, understory, _) = forest.counts();
    eprintln!("Flora seed {seed}: {trees} trees, {understory} understory plants");
    let (device, queue) = FloraRenderer::headless()?;
    let mut renderer = FloraRenderer::new(
        device,
        queue,
        &models,
        &forest,
        wgpu::TextureFormat::Rgba8Unorm,
        Quality::default(),
    );

    let summer = Env {
        hour: 16.0,
        time: 12.0,
        ..Env::default()
    };
    let autumn = Env {
        hour: 15.0,
        season: 0.53,
        ..summer.clone()
    };
    let winter = Env {
        hour: 12.0,
        season: 0.79,
        snow_pack: 0.9,
        ..summer.clone()
    };
    let rain = Env {
        hour: 13.0,
        rain: 0.45,
        wetness: 0.9,
        ..summer.clone()
    };
    let captures = [
        ("vista", "vista", &summer),
        ("summer-glade", "glade", &summer),
        ("autumn-glade", "glade", &autumn),
        ("winter-glade", "glade", &winter),
        ("rainy-floor", "floor", &rain),
        ("canopy-detail", "macro", &autumn),
    ];

    std::fs::create_dir_all(&output)?;
    for (file, spot, env) in captures {
        let camera = views::spot(&forest, spot).ok_or_else(|| format!("no camera for {spot}"))?;
        let ground = forest.terrain.height(camera.pos.x, camera.pos.z);
        let view = View {
            pos: camera.pos,
            forward: camera.forward(),
            fov_y: 53_f32.to_radians(),
            width: 1280,
            height: 720,
            above_ground: camera.pos.y - ground,
        };
        let path = output.join(format!("{file}.png"));
        renderer
            .render_image(&view, &env.light(), Show::default())
            .save(&path)?;
        println!("{}", path.display());
    }
    Ok(())
}

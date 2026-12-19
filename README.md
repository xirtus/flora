# Flora

Flora grows and renders procedural forests in Rust and GPU shaders. One seed
drives tree shapes, terrain, species placement, and understory. Games can query
tree colliders and terrain height while the renderer draws the same forest.

![An aerial view of Flora's seeded woodland with clearings and distant ridges](docs/gallery/vista.webp)

### One glade through the seasons

| Summer | Autumn | Winter |
| --- | --- | --- |
| ![Green canopy and dappled ground](docs/gallery/summer-glade.webp) | ![Gold and red foliage at the same glade](docs/gallery/autumn-glade.webp) | ![Snow and bare broadleaf branches at the same glade](docs/gallery/winter-glade.webp) |

| Rain at forest level | Inside the autumn canopy |
| --- | --- |
| ![Rain streaks among conifers and ferns](docs/gallery/rainy-floor.webp) | ![Backlit autumn leaves viewed from within the crown](docs/gallery/canopy-detail.webp) |

## Render your first forest

`foreplay-flora` requires Rust 1.95 or newer.

```sh
cargo run --release --locked --example gallery -- captures 1
```

The example uses a native `wgpu` adapter and writes PNGs without opening a
window. The arguments are the output directory and seed. It builds a 2 km
square world with 72,000 trees and 42,000 understory plants, then renders six
views at 1280 × 720. Tree growth and impostor baking happen on the first
capture of a run.

## Use Flora in a game

```toml
[dependencies]
foreplay-flora = { git = "https://github.com/xirtus/flora.git", tag = "v0.1.0" }
```

```rust
use foreplay_flora::{build_world, world::WorldConfig};

let (_, forest) = build_world(WorldConfig {
    seed: 1,
    size: 512.0,
    grid: 129,
    trees: 1_600,
    understory: 800,
});
let ground_height = forest.terrain.height(0.0, 0.0);
```

Run the CPU-only [forest queries example](examples/forest_queries.rs) to sample
the terrain and collect trunk colliders for a region.

```sh
cargo run --release --locked --example forest_queries
cargo test --locked
```

## Runtime boundaries

| Module | Responsibility |
| --- | --- |
| `grow`, `species` | Seeded broadleaf, conifer, shrub, and fern archetypes |
| `world` | Planting, terrain queries, collisions, growth, fallen logs, and regrowth |
| `env`, `dynamics` | Daylight, seasons, precipitation, and wind or snow response |
| `render` | GPU culling, leaf level of detail, baked impostors, shadows, and post-processing |
| `omm`, `splat` | Opacity masks and canopy splat data for renderer integration |

The host controls simulation time, authored terrain integration, collision
policy, and graphics budgets. The standalone renderer is available for
previewing forests. Games can integrate the forest and foliage data into
their own frame graph.

Flora is [MPL-2.0](LICENSE). See [source provenance](PROVENANCE.md).

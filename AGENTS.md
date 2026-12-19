# Working on Flora

- Keep the seed, environment inputs, and derived forest data explicit.
- Put procedural growth, population and terrain queries in the Flora runtime.
  Keep project-specific physics, lighting, assets, and frame-graph wiring in
  the consuming game or its adapter.
- Keep GPU buffer layout and WGSL contracts in sync. Run `cargo test --locked`
  after changes to render code or shader layouts.
- Render example scenes with `cargo run --release --locked --example gallery`.
  Check the output before replacing images in the README. Record seed,
  camera, environment, and device for render comparisons.
- Use procedurally generated or redistributable inputs in public examples.
  Add asset and code provenance alongside any new public reference.

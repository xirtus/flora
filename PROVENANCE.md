# Source provenance

The Flora library was extracted from the `crates/foreplay-flora` tree in
Foreplay snapshot `c18325e7634e2b2e29b80c6b9d9a092176c04574`. The Rust and
WGSL source retains its MPL-2.0 license. The standalone manifest and examples
document the same public interfaces with an independent Cargo build. The
standalone renderer indexes leaf opacity micromap quads directly in storage
to preserve leaf coverage on Metal.

The gallery builds a procedural forest from seed 1 using the checked-in
[gallery example](examples/gallery.rs). Flora's native renderer captured the
screenshots on an Apple M5 using Metal. The camera, season, lighting, and
weather settings are in the example. It uses built-in species, terrain,
sky, and weather. README previews are WebP encodings of the example PNGs.

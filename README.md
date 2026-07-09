# image-atlas

[![crates.io](https://img.shields.io/crates/v/image-atlas)](https://crates.io/crates/image-atlas)
[![doc.rs](https://img.shields.io/docsrs/image-atlas)](https://docs.rs/image-atlas)

A fast, flexible, and easy-to-use general-purpose texture atlas generator for Rust. 
`image-atlas` simplifies the process of packing multiple textures into a single larger texture sheet (atlas), with robust support for various padding styles and mipmap generation.
It leverages the popular [`image`](https://crates.io/crates/image) crate for image processing.

**Flexible Padding Options:**
  * No padding between elements.
  * Standard padding between elements.
  * Smart padding tailored for seamless mipmap generation.

**Fast Performance:**
  * **Offline Mode:** Up to 2x faster than `rectangle-pack` with superior packing optimization.
  * **Online Mode:** An online algorithm that runs up to 100x faster than the offline mode.

**Mipmap Support:**
  * proper edge bleeding management.

# Installation

Add `image-atlas` to your `Cargo.toml` dependencies.
Make sure to enable the `image` feature for image loading and processing support:

```bash
cargo add image-atlas --features image
```

Or manually add it to your Cargo.toml:

```toml
[dependencies]
image-atlas = { version = "0.5", features = ["image"] }
```

# Quick Start

Here is a quick example of how to pack textures using the offline algorithm with mipmapping enabled:

```rust
use image_atlas::*;

let descriptor = create_atlas(&AtlasDescriptor {
    max_page_count: 8,
    size: 2048,
    mip: AtlasMipOption::Mip(AtlasPadding::Block(32), AtlasMipFilter::Lanczos3),
    entries: &[AtlasEntry {
        texture: image::RgbImage::new(512, 512),  // Your texture here.
        mip: AtlasEntryMipOption::Clamp,
    }],
    algorithm: AtlasAlgorithm::Offline,
});

let atlas = create_atlas(&descriptor).expect("Failed to generate texture atlas");

let texcoord = &atlas.texcoords[0];
let texture = &atlas.textures[texcoord.page as usize].mip_maps[0];
```

# Algorithms

This library implements bin-packing algorithms based on the research by J. Jylänki in "A Thousand Ways to Pack the Bin - A Practical Approach to Two-Dimensional Rectangle Bin Packing". 

The Offline Algorithm utilizes the `MAXRECTS-BSSF-BBF-DESCSS` method.
It is best suited for production builds, asset baking, and scenarios where maximizing packing density is the highest priority.
By leveraging a MaxRects-based approach, it takes care to calculate the most optimal layout to minimize wasted and maximize coverage.
Even with this thorough optimization, it runs up to 2x faster than the `rectangle-pack` crate.

The Online Algorithm utilizes the `SKYLINE-BL-WM-BNF` method.
This approach is ideal for runtime texture generation, UI frameworks, or games that require dynamic, on-the-fly asset streaming.
By employing a efficient Skyline-based heuristic for immediate rectangle insertion, it sacrifices a minimal amount of packing density to achieve an 100x speedup compared to the offline algorithm.

# License

This library is licensed under the [MIT license](LICENSE-MIT) and [Apache license](LICENSE-APACHE).

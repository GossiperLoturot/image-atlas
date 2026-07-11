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

Add `image-atlas` to your `Cargo.toml` dependencies:

```bash
cargo add image-atlas
```

Or manually add it to your Cargo.toml:

```toml
[dependencies]
image-atlas = "0.5"
```

# Quick Start

Here is a quick example of how to pack textures using the offline algorithm with mipmapping enabled:

```rust
use image_atlas::image::*;

let descriptor = &AtlasDescriptor {
    size: 2048,
    mip: AtlasMipOption::Mip(AtlasPadding::Block(32), image::imageops::FilterType::Lanczos3),
    entries: &[AtlasEntry {
        texture: image::RgbImage::new(512, 512),  // Your texture here.
        mip: AtlasEntryMipOption::Clamp,
    }],
    algorithm: AtlasAlgorithm::Offline,
};

let atlas = create_atlas(&descriptor).expect("Failed to generate texture atlas");

let texcoord = &atlas.texcoords[0];
let texture = &atlas.textures[texcoord.page_id].mip_maps[0];
```

Here is another example of how to pack a set of rectangle requests into one or more bins using the offline solver.
This is not dependent on the `image` feature and can be used for any rectangle packing scenario:

```rust
use image_atlas::{RequestRect, solve_offline, Bin};

let requests = vec![
    RequestRect { id: 0, width: 256, height: 256 },
    RequestRect { id: 1, width: 128, height: 256 },
    RequestRect { id: 2, width: 300, height: 100 },
    RequestRect { id: 3, width: 64,  height: 64  },
];

let bin_width = 512;
let bin_height = 512;
let allow_transpose = true; // Allow 90-degree rotation for better packing

let bins = solve_offline(&requests, bin_width, bin_height, allow_transpose)
    .expect("Failed to pack rectangles: One of the requests is larger than the bin size.");

for (bin_idx, bin) in bins.iter().enumerate() {
    println!("Page {}: {}x{}", bin_idx, bin.width, bin.height);
    
    for occupied in &bin.occupied_rects {
        println!(
            "  - Rectangle #{} placed at ({}, {}) with size {}x{} (Rotated: {})",
            occupied.id,
            occupied.rect.x,
            occupied.rect.y,
            occupied.rect.width,
            occupied.rect.height,
            occupied.transpose
        );
    }
}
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

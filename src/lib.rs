//! # image-atlas
//!
//! This library provides a general-purpose texture atlas generator with a focus on ease of use and simplicity.
//! And it supports both offline and online packing algorithms, as well as integration with the `image` crate for image manipulation.
//!
//! # Example
//!
//! ```rust
//! use image_atlas::{RequestRect, solve_offline};
//!
//! let requests = vec![
//!     RequestRect { id: 0, width: 100, height: 100 },
//!     RequestRect { id: 1, width: 200, height: 150 },
//!     RequestRect { id: 2, width: 50, height: 50 },
//! ];
//!
//! let bin_width = 512;
//! let bin_height = 512;
//! let allow_transpose = true;
//! let bins = solve_offline(&requests, bin_width, bin_height, allow_transpose).unwrap();
//! 
//! for (i, bin) in bins.iter().enumerate() {
//!     println!("Bin {}: {}x{}", i, bin.width, bin.height);
//!     for occupied_rect in &bin.occupied_rects {
//!         println!(
//!             "Rect {}: {}x{} at ({}, {}) transpose: {}",
//!             occupied_rect.id,
//!             occupied_rect.rect.width,
//!             occupied_rect.rect.height,
//!             occupied_rect.rect.x,
//!             occupied_rect.rect.y,
//!             occupied_rect.transpose
//!         );
//!     }
//! }
//! ```

mod packing_offline;
mod packing_online;
#[cfg(feature = "rectangle-pack")]
mod packing_rectpack;
#[cfg(feature = "image")]
pub mod image;

/// A rectangle request to be packed into a bin.
///
/// - `id`: The unique identifier for the rectangle request.
/// - `width`: The width of the rectangle request.
/// - `height`: The height of the rectangle request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RequestRect {
    pub id: usize,
    pub width: u32,
    pub height: u32,
}

/// A rectangle representing a position and size within a bin.
/// 
/// - `x`: The x-coordinate of the rectangle's top-left corner.
/// - `y`: The y-coordinate of the rectangle's top-left corner.
/// - `width`: The width of the rectangle.
/// - `height`: The height of the rectangle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// An occupied rectangle within a bin, representing a rectangle that has been placed.
///
/// - `id`: The unique identifier for the occupied rectangle.
/// - `rect`: The rectangle's position and size within the bin.
/// - `transpose`: A boolean indicating whether the rectangle has been transposed (rotated).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OccupiedRect {
    pub id: usize,
    pub rect: Rect,
    pub transpose: bool,
}

/// A bin that contains occupied rectangles.
///
/// - `width`: The width of the bin.
/// - `height`: The height of the bin.
/// - `occupied_rects`: A vector of occupied rectangles within the bin.
#[derive(Debug, Clone)]
pub struct Bin {
    pub width: u32,
    pub height: u32,
    pub occupied_rects: Vec<OccupiedRect>,
}

pub use packing_offline::solve as solve_offline;
pub use packing_online::solve as solve_online;
#[cfg(feature = "rectangle-pack")]
pub use packing_rectpack::solve as solve_rectpack;

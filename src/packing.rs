mod packing_existing;
mod packing_offline;
mod packing_online;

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

pub use packing_existing::solve as solve_existing;
pub use packing_offline::solve as solve_offline;
pub use packing_online::solve as solve_online;

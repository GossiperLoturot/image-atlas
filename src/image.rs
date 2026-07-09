//! # image-atlas image
//!
//! This library provides a general-purpose texture atlas generator with a focus on ease of use and simplicity.
//!
//! There are multiple generation methods and mip map options.
//!
//! - No padding between elements
//! - With padding between elements
//! - With smart padding between elements for mip map generation.
//!
//! This library uses `image` crate for image processing.
//!
//! # Examples
//!
//! ```rust
//! use image_atlas::image::*;
//!
//! let atlas = create_atlas(&AtlasDescriptor {
//!     size: 2048,
//!     mip: AtlasMipOption::Mip(AtlasPadding::Block(32), image::imageops::FilterType::Lanczos3),
//!     entries: &[AtlasEntry {
//!         texture: image::RgbImage::new(512, 512),
//!         mip: AtlasEntryMipOption::Clamp,
//!     }],
//!     algorithm: AtlasAlgorithm::Offline,
//! })
//! .unwrap();
//!
//! let texcoord = &atlas.texcoords[0];
//! let texture = &atlas.textures[texcoord.page_id].mip_maps[0];
//! ```

use std::{error, fmt};

use crate::{RequestRect, solve_offline, solve_online, Bin};

/// A packing algorithm for texture atlas generation.
///
/// - `Offline`: Offline packing algorithm (default).
/// - `Online`: Online packing algorithm. faster than offline packing algorithm, but may not be optimal.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum AtlasAlgorithm {
    #[default]
    Offline,
    Online,
}

/// A padding type.
///
/// - `None`: no padding (default).
/// - `Padding(padding size)`: padding with width.
/// - `Block(block size)`: padding with block size. block size must be power of two.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum AtlasPadding {
    Padding(u32),
    Block(u32),
}

impl Default for AtlasPadding {
    fn default() -> Self {
        AtlasPadding::Padding(Default::default())
    }
}

/// A mip map method using by texture atlas generation.
///
/// - `NoMip(padding)`: No mip map generation with padding (default).
/// - `Mip(padding, filter)`: Mip map generation with padding.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum AtlasMipOption {
    NoMip(AtlasPadding),
    Mip(AtlasPadding, image::imageops::FilterType),
}

impl Default for AtlasMipOption {
    fn default() -> Self {
        AtlasMipOption::NoMip(Default::default())
    }
}

/// A tiling method using by texture atlas generation.
///
/// - `Clamp`: No tiling (default).
/// - `Repeat`: Repeat tiling.
/// - `Mirror`: Mirror tiling.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum AtlasEntryMipOption {
    #[default]
    Clamp,
    Repeat,
    Mirror,
}

/// A texture atlas generation entry description.
///
/// - `texture`: A input texture.
/// - `mip`: A mip map tiling option.
#[derive(Clone, PartialEq, Eq, Default, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AtlasEntry<I: image::GenericImageView> {
    pub texture: I,
    pub mip: AtlasEntryMipOption,
}

/// A texture atlas generation description.
///
/// - `size`: A texture width and height (same width and height).
/// - `mip`: A mip map method option.
/// - `entries`: A input texture entries.
/// - `algorithm`: A packing algorithm option.
#[derive(Clone, PartialEq, Eq, Default, Debug)]
pub struct AtlasDescriptor<'a, I: image::GenericImageView> {
    pub size: u32,
    pub mip: AtlasMipOption,
    pub entries: &'a [AtlasEntry<I>],
    pub algorithm: AtlasAlgorithm,
}

/// Creates a new texture atlas.
///
/// # Errors
///
/// Returns an error if:
/// - `size` is not power of two.
/// - `block_size` is not power of two.
/// - `entries` is empty.
/// - Packing error occurred.
///
/// See the [AtlasError](AtlasError) for details.
///
/// # Examples
///
/// ```rust
/// use image_atlas::image::*;
///
/// let atlas = create_atlas(&AtlasDescriptor {
///     size: 2048,
///     mip: AtlasMipOption::Mip(AtlasPadding::Block(32), image::imageops::FilterType::Lanczos3),
///     entries: &[AtlasEntry {
///         texture: image::RgbImage::new(512, 512),
///         mip: AtlasEntryMipOption::Clamp,
///     }],
///     algorithm: AtlasAlgorithm::Offline,
/// })
/// .unwrap();
/// ```
#[rustfmt::skip]
pub fn create_atlas<I>(desc: &AtlasDescriptor<'_, I>) -> Result<Atlas<I::Pixel>, AtlasError>
where
    I: image::GenericImage,
    I::Pixel: 'static,
{
    match desc.mip {
        AtlasMipOption::NoMip(AtlasPadding::Padding(_)) => create_atlas_with_padding(desc),
        AtlasMipOption::Mip(AtlasPadding::Padding(_), _) => create_atlas_with_padding(desc),
        AtlasMipOption::NoMip(AtlasPadding::Block(_)) => create_atlas_with_block(desc),
        AtlasMipOption::Mip(AtlasPadding::Block(_), _) => create_atlas_with_block(desc),
    }
}

#[inline]
fn create_atlas_with_padding<I>(desc: &AtlasDescriptor<'_, I>) -> Result<Atlas<I::Pixel>, AtlasError>
where
    I: image::GenericImage,
    I::Pixel: 'static,
{
    // check if size is power of two when mip map is enabled
    if let AtlasMipOption::Mip(_, _) = desc.mip && !desc.size.is_power_of_two() {
        return Err(AtlasError::InvalidSize(desc.size));
    }

    // get padding size from mip option
    let padding = match desc.mip {
        AtlasMipOption::NoMip(AtlasPadding::Padding(padding)) => padding,
        AtlasMipOption::Mip(AtlasPadding::Padding(padding), _) => padding,
        _ => unreachable!(),
    };

    let mut requests = Vec::new();
    for (i, entry) in desc.entries.iter().enumerate() {
        let request = RequestRect {
            id: i,
            width: entry.texture.width() + padding * 2,
            height: entry.texture.height() + padding * 2,
        };
        requests.push(request);
    }
    let pages = solve_packing(desc.algorithm, &requests, desc.size).ok_or(AtlasError::Packing)?;
    let page_count = pages.len();
    let packed_locations = pages.into_iter()
        .enumerate()
        .flat_map(|(page_id, page)| {
            page.occupied_rects.into_iter()
                .map(move |rect| (page_id, rect.id, rect.rect))
        })
        .collect::<Vec<_>>();

    let mut texcoords = vec![Texcoord::default(); requests.len()];
    for (page_id, rect_id, rect) in &packed_locations {
        let texcoord = Texcoord {
            page_id: *page_id,
            min_x: rect.x + padding,
            min_y: rect.y + padding,
            max_x: rect.x + rect.width - padding,
            max_y: rect.y + rect.height - padding,
            size: desc.size,
        };
        texcoords[*rect_id] = texcoord;
    }

    // get mip level count from mip option
    let mip_level_count = if let AtlasMipOption::Mip(_, _) = desc.mip { desc.size.ilog2() + 1 } else { 1 };
    let mut textures = vec![Texture::new(desc.size, mip_level_count); page_count];
    for (page_id, rect_id, rect) in &packed_locations {
        let entry = &desc.entries[*rect_id];
        let src = resample_entry(&entry.texture, entry.mip, padding, padding, rect.width, rect.height);
        let target = &mut textures[*page_id].mip_maps[0];
        image::imageops::replace(target, &src, rect.x as i64, rect.y as i64);
    }

    // generate mip maps if mip option is enabled
    if let AtlasMipOption::Mip(_, filter) = desc.mip {
        for mip_level in 1..mip_level_count {
            let size = desc.size >> mip_level;

            for texture in &mut textures {
                let src = &texture.mip_maps[0];

                let mip_map = image::imageops::resize(src, size, size, filter);

                let target = &mut texture.mip_maps[mip_level as usize];
                image::imageops::replace(target, &mip_map, 0, 0);
            }
        }
    }

    Ok(Atlas {
        page_count,
        size: desc.size,
        mip_level_count,
        textures,
        texcoords,
    })
}

#[inline]
fn create_atlas_with_block<I>(desc: &AtlasDescriptor<'_, I>) -> Result<Atlas<I::Pixel>, AtlasError>
where
    I: image::GenericImage,
    I::Pixel: 'static,
{
    // check if size is power of two when mip map is enabled
    if let AtlasMipOption::Mip(_, _) = desc.mip && !desc.size.is_power_of_two() {
        return Err(AtlasError::InvalidSize(desc.size));
    }

    let block_size = match desc.mip {
        AtlasMipOption::NoMip(AtlasPadding::Block(block_size)) => block_size,
        AtlasMipOption::Mip(AtlasPadding::Block(block_size), _) => block_size,
        _ => unreachable!(),
    };
    if !block_size.is_power_of_two() {
        return Err(AtlasError::InvalidBlockSize(block_size));
    }
    let padding = block_size >> 1;

    let mut requests = Vec::new();
    for (i, entry) in desc.entries.iter().enumerate() {
        let request = RequestRect {
            id: i,
            width: ((entry.texture.width() + block_size) as f32 / block_size as f32).ceil() as u32,
            height: ((entry.texture.height() + block_size) as f32 / block_size as f32).ceil() as u32,
        };
        requests.push(request);
    }
    let pages = solve_packing(desc.algorithm, &requests, desc.size).ok_or(AtlasError::Packing)?;
    let page_count = pages.len();
    let packed_locations = pages.into_iter()
        .enumerate()
        .flat_map(|(page_id, page)| {
            page.occupied_rects.into_iter()
                .map(move |rect| (page_id, rect.id, rect.rect))
        })
        .collect::<Vec<_>>();

    let mut texcoords = vec![Texcoord::default(); requests.len()];
    for (page_id, rect_id, rect) in &packed_locations {
        let texture = &desc.entries[*rect_id].texture;

        let texcoord = Texcoord {
            page_id: *page_id,
            min_x: rect.x * block_size + padding,
            min_y: rect.y * block_size + padding,
            max_x: rect.x * block_size + padding + texture.width(),
            max_y: rect.y * block_size + padding + texture.height(),
            size: desc.size,
        };
        texcoords[*rect_id] = texcoord;
    }

    // get mip level count from mip option
    let mip_level_count = if let AtlasMipOption::Mip(_, _) = desc.mip { block_size.ilog2() + 1 } else { 1 };
    let mut textures = vec![Texture::new(desc.size, mip_level_count); page_count];
    for (page_id, rect_id, rect) in &packed_locations {
        let entry = &desc.entries[*rect_id];
        let src = resample_entry(&entry.texture, entry.mip, padding, padding, rect.width * block_size, rect.height * block_size);
        let target = &mut textures[*page_id].mip_maps[0];
        image::imageops::replace(target, &src, (rect.x * block_size) as i64, (rect.y * block_size) as i64);
    }

    // generate mip maps if mip option is enabled
    if let AtlasMipOption::Mip(_, filter) = desc.mip {
        for (page_id, rect_id, rect) in &packed_locations {
            let entry = &desc.entries[*rect_id];
            let src = resample_entry(&entry.texture, entry.mip, padding, padding, rect.width * block_size, rect.height * block_size);

            for mip_level in 1..mip_level_count {
                let width = src.width() >> mip_level;
                let height = src.height() >> mip_level;
                let mip_map = image::imageops::resize(&src, width, height, filter);

                let target = &mut textures[*page_id].mip_maps[mip_level as usize];
                let x = rect.x as i64 * (block_size >> mip_level) as i64;
                let y = rect.y as i64 * (block_size >> mip_level) as i64;
                image::imageops::replace(target, &mip_map, x, y);
            }
        }
    }

    Ok(Atlas {
        page_count,
        size: desc.size,
        mip_level_count,
        textures,
        texcoords,
    })
}

#[inline]
fn solve_packing(
    algorithm: AtlasAlgorithm,
    requests: &[RequestRect],
    size: u32
) -> Option<Vec<Bin>> {
    match algorithm {
        AtlasAlgorithm::Offline => solve_offline(requests, size, size, false),
        AtlasAlgorithm::Online => solve_online(requests, size, size, false),
    }
}

#[inline]
#[rustfmt::skip]
fn resample_entry<I>(
    src: &I,
    mip: AtlasEntryMipOption,
    shift_x: u32,
    shift_y: u32,
    width: u32,
    height: u32,
) -> image::ImageBuffer<I::Pixel, Vec<<I::Pixel as image::Pixel>::Subpixel>>
where
    I: image::GenericImage,
{
    let mut target = image::ImageBuffer::new(width, height);
    match mip {
        AtlasEntryMipOption::Clamp => {
            for x in 0..width {
                for y in 0..height {
                    let sx = u32::min(x.saturating_sub(shift_x), src.width() - 1);
                    let sy = u32::min(y.saturating_sub(shift_y), src.height() - 1);
                    *target.get_pixel_mut(x, y) = src.get_pixel(sx, sy);
                }
            }
        }
        AtlasEntryMipOption::Repeat => {
            for x in 0..width {
                for y in 0..height {
                    let sx = x.saturating_sub(shift_x).rem_euclid(src.width());
                    let sy = y.saturating_sub(shift_y).rem_euclid(src.height());
                    *target.get_pixel_mut(x, y) = src.get_pixel(sx, sy);
                }
            }
        }
        AtlasEntryMipOption::Mirror => {
            for x in 0..width {
                for y in 0..height {
                    let mut sx = x.saturating_sub(shift_x).rem_euclid(src.width());
                    let mut sy = y.saturating_sub(shift_y).rem_euclid(src.height());
                    let xx = x.saturating_sub(shift_x).div_euclid(src.width());
                    let yy = y.saturating_sub(shift_y).div_euclid(src.height());
                    if xx & 1 == 0 { sx = src.width() - 1 - sx; }
                    if yy & 1 == 0 { sy = src.height() - 1 - sy; }
                    *target.get_pixel_mut(x, y) = src.get_pixel(sx, sy);
                }
            }
        }
    }
    target
}

/// A result of texture atlas generation.
///
/// - `page_count`: A output texture count.
/// - `size`: A output texture width and height (same width and height).
/// - `mip_level_count`: A mip map count of output texture (1 is no mip map).
/// - `textures`: A vec of output texture.
/// - `texcoord`: A vec of texcoord in output texture (same order as `entries`).
#[derive(Clone, Default)]
pub struct Atlas<P: image::Pixel> {
    pub page_count: usize,
    pub size: u32,
    pub mip_level_count: u32,
    pub textures: Vec<Texture<P>>,
    pub texcoords: Vec<Texcoord>,
}

impl<P> fmt::Debug for Atlas<P>
where
    P: image::Pixel + fmt::Debug,
    P::Subpixel: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Atlas")
            .field("page_count", &self.page_count)
            .field("size", &self.size)
            .field("mip_level_count", &self.mip_level_count)
            .field("textures", &self.textures)
            .field("texcoords", &self.texcoords)
            .finish()
    }
}

/// A output texture entry of texture atlas.
///
/// - `size`: A output texture width and height (same width and height).
/// - `mip_level_count`: A mip map count of output texture (1 is no mip map).
/// - `mip_maps`: A vec of mip map.
#[derive(Clone, Default)]
pub struct Texture<P: image::Pixel> {
    pub size: u32,
    pub mip_level_count: u32,
    pub mip_maps: Vec<image::ImageBuffer<P, Vec<P::Subpixel>>>,
}

impl<P: image::Pixel> Texture<P> {
    #[inline]
    pub fn new(size: u32, mip_level_count: u32) -> Self {
        let mip_maps = (0..mip_level_count)
            .map(|mip_level| size >> mip_level)
            .map(|size| image::ImageBuffer::new(size, size))
            .collect::<Vec<_>>();
        Self {
            size,
            mip_level_count,
            mip_maps,
        }
    }
}

impl<P> fmt::Debug for Texture<P>
where
    P: image::Pixel + fmt::Debug,
    P::Subpixel: fmt::Debug,
{
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Texture")
            .field("size", &self.size)
            .field("mip_level_count", &self.mip_level_count)
            .field("mip_maps", &self.mip_maps)
            .finish()
    }
}

/// An element coordinate representing `u32` position.
///
/// - `page_id`: A page index of texture.
/// - `min_x`: A minimum x position.
/// - `min_y`: A minimum y position.
/// - `max_x`: A maximum x position.
/// - `max_y`: A maximum y position.
///
/// `to_f32` and `to_f64` methods are provided for normalized texcoord.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Texcoord {
    pub page_id: usize,
    pub min_x: u32,
    pub min_y: u32,
    pub max_x: u32,
    pub max_y: u32,
    pub size: u32,
}

impl Texcoord {
    /// Returns a normalized texcoord using f32.
    #[inline]
    pub fn to_f32(self) -> Texcoord32 {
        Texcoord32 {
            page_id: self.page_id,
            min_x: self.min_x as f32 / self.size as f32,
            min_y: self.min_y as f32 / self.size as f32,
            max_x: self.max_x as f32 / self.size as f32,
            max_y: self.max_y as f32 / self.size as f32,
        }
    }

    /// Returns a normalized texcoord using f64.
    #[inline]
    pub fn to_f64(self) -> Texcoord64 {
        Texcoord64 {
            page_id: self.page_id,
            min_x: self.min_x as f64 / self.size as f64,
            min_y: self.min_y as f64 / self.size as f64,
            max_x: self.max_x as f64 / self.size as f64,
            max_y: self.max_y as f64 / self.size as f64,
        }
    }
}

/// An element coordinate representing `f32` position.
///
/// - `page_id`: A page index of texture.
/// - `min_x`: A minimum x position (normalized).
/// - `min_y`: A minimum y position (normalized).
/// - `max_x`: A maximum x position (normalized).
/// - `max_y`: A maximum y position (normalized).
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Default, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Texcoord32 {
    pub page_id: usize,
    pub min_x: f32,
    pub min_y: f32,
    pub max_x: f32,
    pub max_y: f32,
}

impl From<Texcoord> for Texcoord32 {
    #[inline]
    fn from(value: Texcoord) -> Self {
        value.to_f32()
    }
}

/// An element coordinate representing `f64` position.
///
/// - `page_id`: A page index of texture.
/// - `min_x`: A minimum x position (normalized).
/// - `min_y`: A minimum y position (normalized).
/// - `max_x`: A maximum x position (normalized).
/// - `max_y`: A maximum y position (normalized).
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Default, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Texcoord64 {
    pub page_id: usize,
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

impl From<Texcoord> for Texcoord64 {
    #[inline]
    fn from(value: Texcoord) -> Self {
        value.to_f64()
    }
}

/// An error type for texture atlas generation.
///
/// - `InvalidSize(size)`: `size` is not power of two.
/// - `InvalidBlockSize(block_size)`: `block_size` is not power of two.
/// - `Packing`: Packing error occurred.
#[derive(Debug)]
pub enum AtlasError {
    InvalidSize(u32),
    InvalidBlockSize(u32),
    Packing,
}

impl fmt::Display for AtlasError {
    #[rustfmt::skip]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AtlasError::InvalidSize(size) => write!(f, "size is not power of two: {}.", size),
            AtlasError::InvalidBlockSize(block_size) => write!(f, "block size is not power of two: {}.", block_size),
            AtlasError::Packing => write!(f, "packing error occurred. entry width and/or height is too large."),
        }
    }
}

impl error::Error for AtlasError {}

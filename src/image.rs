use std::{error, fmt};

use crate::{RequestRect, solve_offline, solve_online, Bin};

/// The packing algorithm used for texture atlas generation.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum AtlasAlgorithm {
    /// Offline packing algorithm (default). produces a more optimal layout.
    #[default]
    Offline,
    /// Online packing algorithm. Faster than the offline algorithm, but the resulting layout may not be optimal.
    Online,
}

/// The padding strategy applied between texture entries.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum AtlasPadding {
    /// No padding or a fixed pixel padding width.
    Padding(u32),
    /// Grid/block-based padding. The block size must be a power of two.
    Block(u32),
}

impl Default for AtlasPadding {
    fn default() -> Self {
        AtlasPadding::Padding(Default::default())
    }
}

/// The mipmap generation option for the texture atlas.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum AtlasMipOption {
    /// Do not generate mipmaps. Uses the specified padding strategy.
    NoMip(AtlasPadding),
    /// Generate mipmaps using the specified padding strategy and sampling filter.
    Mip(AtlasPadding, image::imageops::FilterType),
}

impl Default for AtlasMipOption {
    fn default() -> Self {
        AtlasMipOption::NoMip(Default::default())
    }
}

/// The texture wrapping/tiling behavior used during padding resampling.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum AtlasEntryMipOption {
    // Clamp to edge. Pixels outside the texture boundaries take the color of the edge pixels.
    #[default]
    Clamp,
    /// Repeat the texture horizontally and vertically.
    Repeat,
    /// Repeat the texture, but flip it horizontally and vertically at every integer boundary.
    Mirror,
}

/// An individual texture entry configuration to be packed into the atlas.
#[derive(Clone, PartialEq, Eq, Default, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AtlasEntry<I: image::GenericImageView> {
    /// The source image.
    pub texture: I,
    /// The tiling/wrapping behavior used when bleeding into the padding space.
    pub mip: AtlasEntryMipOption,
}

/// Configuration descriptor for generating a texture atlas.
#[derive(Clone, PartialEq, Eq, Default, Debug)]
pub struct AtlasDescriptor<'a, I: image::GenericImageView> {
    /// The width and height of the generated atlas page (pages are always square).
    pub size: u32,
    /// The mipmap configuration and sampling settings.
    pub mip: AtlasMipOption,
    /// A slice of image entries to pack into the atlas.
    pub entries: &'a [AtlasEntry<I>],
    /// The bin-packing algorithm to use.
    pub algorithm: AtlasAlgorithm,
}

/// Creates a new texture atlas from the provided descriptor.
///
/// # Errors
///
/// Returns an [`AtlasError`] if:
/// - Mipmapping is enabled but `size` is not a power of two ([`AtlasError::InvalidSize`]).
/// - [`AtlasPadding::Block`] is used but the block size is not a power of two ([`AtlasError::InvalidBlockSize`]).
/// - The packing algorithm fails to fit the textures into the specified size constraints ([`AtlasError::Packing`]).
///
/// # Examples
///
/// ```rust
/// use image_atlas::image::*;
/// 
/// let descriptor = &AtlasDescriptor {
///     size: 2048,
///     mip: AtlasMipOption::Mip(AtlasPadding::Block(32), image::imageops::FilterType::Lanczos3),
///     entries: &[AtlasEntry {
///         texture: image::RgbImage::new(512, 512),  // Your texture here.
///         mip: AtlasEntryMipOption::Clamp,
///     }],
///     algorithm: AtlasAlgorithm::Offline,
/// };
/// 
/// let atlas = create_atlas(&descriptor).expect("Failed to generate texture atlas");
/// 
/// let texcoord = &atlas.texcoords[0];
/// let texture = &atlas.textures[texcoord.page_id].mip_maps[0];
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

/// The generated texture atlas result.
#[derive(Clone, Default)]
pub struct Atlas<P: image::Pixel> {
    /// The number of total texture pages generated.
    pub page_count: usize,
    /// The width and height of each atlas page.
    pub size: u32,
    /// The number of mipmap levels per texture (1 means no mipmaps).
    pub mip_level_count: u32,
    /// The generated target textures container.
    pub textures: Vec<Texture<P>>,
    /// The calculated texture coordinates mapped to the input entries in the same order.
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

/// A container representing an individual output texture layer within the atlas.
#[derive(Clone, Default)]
pub struct Texture<P: image::Pixel> {
    /// The width and height of the base texture level.
    pub size: u32,
    /// The total number of generated mipmap levels.
    pub mip_level_count: u32,
    /// A collection of buffers representing each mipmap level.
    pub mip_maps: Vec<image::ImageBuffer<P, Vec<P::Subpixel>>>,
}

impl<P: image::Pixel> Texture<P> {
    #[inline]
    fn new(size: u32, mip_level_count: u32) -> Self {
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

/// Pixel-space texture coordinates representing the bounding box of a packed entry.
///
/// Use [`Texcoord::to_f32`] or [`Texcoord::to_f64`] to convert these to normalized UV coordinates.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Texcoord {
    /// The page index inside the [`Atlas::textures`] array.
    pub page_id: usize,
    /// The minimum X boundary in pixel units.
    pub min_x: u32,
    /// The minimum Y boundary in pixel units.
    pub min_y: u32,
    /// The maximum X boundary in pixel units.
    pub max_x: u32,
    /// The maximum Y boundary in pixel units.
    pub max_y: u32,
    /// The total width/height size of the page (used for normalization).
    pub size: u32,
}

impl Texcoord {
    /// Converts pixel-space coordinates into normalized `f32` UV coordinates.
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

    /// Converts pixel-space coordinates into normalized `f64` UV coordinates.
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

/// Normalized 0.0 to 1.0 texture coordinates using `f32`.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Default, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Texcoord32 {
    /// The page index inside the [`Atlas::textures`] array.
    pub page_id: usize,
    /// The minimum U/X position (normalized).
    pub min_x: f32,
    /// The minimum V/Y position (normalized).
    pub min_y: f32,
    /// The maximum U/X position (normalized).
    pub max_x: f32,
    /// The maximum V/Y position (normalized).
    pub max_y: f32,
}

impl From<Texcoord> for Texcoord32 {
    #[inline]
    fn from(value: Texcoord) -> Self {
        value.to_f32()
    }
}

/// Normalized 0.0 to 1.0 texture coordinates using `f64`.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Default, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Texcoord64 {
    /// The page index inside the [`Atlas::textures`] array.
    pub page_id: usize,
    /// The minimum U/X position (normalized).
    pub min_x: f64,
    /// The minimum V/Y position (normalized).
    pub min_y: f64,
    /// The maximum U/X position (normalized).
    pub max_x: f64,
    /// The maximum V/Y position (normalized).
    pub max_y: f64,
}

impl From<Texcoord> for Texcoord64 {
    #[inline]
    fn from(value: Texcoord) -> Self {
        value.to_f64()
    }
}

/// Errors that can occur during the texture atlas generation process.
#[derive(Debug)]
pub enum AtlasError {
    /// The requested atlas size is not a power of two. Contains the invalid size value.
    InvalidSize(u32),
    /// The requested padding block size is not a power of two. Contains the invalid block size value.
    InvalidBlockSize(u32),
    /// The packing solver failed. This usually means an entry's dimension is too large to fit into the specified atlas size.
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

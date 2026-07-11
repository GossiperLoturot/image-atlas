use super::{RequestRect, Rect, OccupiedRect, Bin};

#[derive(Debug, Clone)]
struct InternalBin {
    width: u32,
    height: u32,
    occupied_rects: Vec<OccupiedRect>,
}

impl InternalBin {
    fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            occupied_rects: vec![],
        }
    }
}

/// Solves the rectangle packing problem using the specialized `rectangle-pack` crate backend.
/// This method acts as a bridge to the advanced multi-bin packing features provided by the `rectangle-pack` crate.
/// It leverages its internal heuristics to distribute elements efficiently across multiple target surfaces.
///
/// # Arguments
/// * `requests` - A slice of target rectangle sizes to pack.
/// * `bin_width` - The fixed width of the generated atlas bins/pages.
/// * `bin_height` - The fixed height of the generated atlas bins/pages.
/// * `allow_transpose` - If `true`, the solver can rotate rectangles by 90 degrees if it results in a more optimal fit.
///
/// # Returns
/// Returns `Some(Vec<Bin>)` containing the packed layout distributed into one or more bins.
/// Returns `None` if any individual rectangle is too large to fit into the specified bin dimensions.
pub fn solve(requests: &[RequestRect], bin_width: u32, bin_height: u32, max_bin_len: usize) -> Option<Vec<Bin>> {
    let mut rects = rectangle_pack::GroupedRectsToPlace::<_, ()>::new();
    for (i, entry) in requests.iter().enumerate() {
        let rect = rectangle_pack::RectToInsert::new(entry.width, entry.height, 1);
        rects.push_rect(i, None, rect);
    }

    let mut bins = Vec::new();
    let mut target_bins = std::collections::BTreeMap::new();
    for i in 0..max_bin_len {
        bins.push(InternalBin::new(bin_width, bin_height));
        target_bins.insert(i, rectangle_pack::TargetBin::new(bin_width, bin_height, 1));
    }

    let locations = rectangle_pack::pack_rects(
        &rects,
        &mut target_bins,
        &rectangle_pack::volume_heuristic,
        &rectangle_pack::contains_smallest_box,
    ).ok()?;

    let mut bin_len = 0;
    for (&i, &(page, location)) in locations.packed_locations() {
        bin_len = usize::max(bin_len, page + 1);
        let rect = Rect {
            x: location.x(),
            y: location.y(),
            width: location.width(),
            height: location.height(),
        };
        bins[page].occupied_rects.push(OccupiedRect { id: i, rect, transpose: false });
    }

    let bins = bins.into_iter()
        .take(bin_len)
        .map(|bin| Bin { width: bin.width, height: bin.height, occupied_rects: bin.occupied_rects })
        .collect::<Vec<_>>();
    Some(bins)
}

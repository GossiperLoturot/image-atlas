// Offline packing algorithm
// existing crate (rectangle-pack)

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RequestRect {
    pub id: usize,
    pub width: i32,
    pub height: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OccupiedRect {
    pub id: usize,
    pub rect: Rect,
    pub transpose: bool,
}

#[derive(Debug, Clone)]
pub struct Bin {
    pub width: i32,
    pub height: i32,
    pub occupied_rects: Vec<OccupiedRect>,
}

impl Bin {
    fn new(width: i32, height: i32) -> Self {
        Bin {
            width,
            height,
            occupied_rects: vec![],
        }
    }
}

pub fn solve(requests: &[RequestRect], bin_width: i32, bin_height: i32, max_bin_len: i32) -> Option<Vec<Bin>> {
    let mut rects = rectangle_pack::GroupedRectsToPlace::<_, ()>::new();
    for (i, entry) in requests.iter().enumerate() {
        let rect = rectangle_pack::RectToInsert::new(entry.width as u32, entry.height as u32, 1);
        rects.push_rect(i, None, rect);
    }

    let mut bins = Vec::new();
    let mut target_bins = std::collections::BTreeMap::new();
    for i in 0..max_bin_len {
        bins.push(Bin::new(bin_width, bin_height));
        target_bins.insert(i, rectangle_pack::TargetBin::new(bin_width as u32, bin_height as u32, 1));
    }

    let locations = rectangle_pack::pack_rects(
        &rects,
        &mut target_bins,
        &rectangle_pack::volume_heuristic,
        &rectangle_pack::contains_smallest_box,
    ).ok()?;

    for (&i, &(page, location)) in locations.packed_locations() {
        let rect = Rect {
            x: location.x() as i32,
            y: location.y() as i32,
            width: location.width() as i32,
            height: location.height() as i32,
        };
        bins[page as usize].occupied_rects.push(OccupiedRect { id: i, rect, transpose: false });
    }

    Some(bins)
}

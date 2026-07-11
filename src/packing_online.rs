use super::{RequestRect, Rect, OccupiedRect, Bin};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Skyline {
    x: u32,
    y: u32,
    width: u32,
}

#[derive(Debug, Clone)]
struct InternalBin {
    width: u32,
    height: u32,
    skylines: Vec<Skyline>,
    waste_map: Vec<Rect>,
    occupied_rects: Vec<OccupiedRect>,
}

impl InternalBin {
    fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            skylines: vec![Skyline { x: 0, y: 0, width }],
            waste_map: vec![],
            occupied_rects: vec![],
        }
    }

    // find the best position to place a rectangle of size (request_width, request_height) in the skyline
    fn find_skyline_position(&self, request_width: u32, request_height: u32) -> Option<(usize, u32, u32)> {
        (0..self.skylines.len())
            .filter_map(|i| {
                let skyline = self.skylines[i];
                if skyline.x + request_width > self.width { return None; }

                // find the maximum y value of the skyline that can accommodate the request width
                let mut current_max_y = skyline.y;
                let mut width_left = request_width as i32 - skyline.width as i32;
                let mut j = i;
                while width_left > 0 && j + 1 < self.skylines.len() {
                    j += 1;
                    current_max_y = u32::max(current_max_y, self.skylines[j].y);
                    width_left -= self.skylines[j].width as i32;
                }

                if width_left <= 0 && current_max_y + request_height <= self.height {
                    Some((i, skyline.x, current_max_y))
                } else {
                    None
                }
            })
            .max_by(|(_, x, y), (_, u, v)| cmp_by_bl((*x, *y), (*u, *v)))
    }

    // commit the placement of a rectangle at the given skyline index and update the skyline and waste map accordingly
    fn commit_skyline(&mut self, skyline_idx: usize, rect: Rect) {
        // add the waste area above the new rectangle to the waste map
        let mut i = skyline_idx;
        while i < self.skylines.len() && self.skylines[i].x < rect.x + rect.width {
            let skyline = self.skylines[i];
            if rect.y > skyline.y {
                let waste_width = u32::min(skyline.x + skyline.width, rect.x + rect.width) - skyline.x;
                self.add_to_waste_map(Rect { x: skyline.x, y: skyline.y, width: waste_width, height: rect.y - skyline.y });
            }
            i += 1;
        }

        // remove the skylines that are covered by the new rectangle
        // and adjust the width of the skyline that is partially covered
        let mut j = skyline_idx;
        let mut width_to_cover = rect.width;
        let mut remove_count = 0;
        while j < self.skylines.len() && width_to_cover > 0 {
            if self.skylines[j].width <= width_to_cover {
                width_to_cover -= self.skylines[j].width;
                remove_count += 1;
                j += 1;
            } else {
                self.skylines[j].x += width_to_cover;
                self.skylines[j].width -= width_to_cover;
                break;
            }
        }

        let new_skyline = Skyline { x: rect.x, y: rect.y + rect.height, width: rect.width };
        self.skylines.splice(skyline_idx..(skyline_idx + remove_count), vec![new_skyline]);

        // merge adjacent skylines with the same height
        let mut k = 0;
        while k + 1 < self.skylines.len() {
            if self.skylines[k].y == self.skylines[k + 1].y {
                self.skylines[k].width += self.skylines[k + 1].width;
                self.skylines.remove(k + 1);
            } else {
                k += 1;
            }
        }
    }

    #[inline]
    fn add_to_waste_map(&mut self, new_rect: Rect) {
        if new_rect.width > 0 && new_rect.height > 0 && !self.waste_map.iter().any(|w| new_rect.x >= w.x && new_rect.y >= w.y && new_rect.x + new_rect.width <= w.x + w.width && new_rect.y + new_rect.height <= w.y + w.height) {
            self.waste_map.push(new_rect);
        }
    }

    // try to place a rectangle of size (request_width, request_height) in the waste map
    fn try_place_in_waste_map(&mut self, request_width: u32, request_height: u32, id: usize, transpose: bool) -> bool {
        // find by BSSF (Best Short Side Fit) in the waste map
        let best = self.waste_map.iter().enumerate()
            .filter(|(_, w)| w.width >= request_width && w.height >= request_height)
            .max_by(|(_, a), (_, b)| cmp_by_bssf((request_width, request_height), (a.width, a.height), (b.width, b.height)));

        if let Some((idx, _)) = best {
            let target_rect = self.waste_map.remove(idx);
            let rect = Rect { x: target_rect.x, y: target_rect.y, width: request_width, height: request_height };
            self.occupied_rects.push(OccupiedRect { id, rect, transpose });

            // Guilotin cut (Shorter Axis Split)
            let leftover_w = target_rect.width - request_width;
            let leftover_h = target_rect.height - request_height;
            if leftover_w > leftover_h {
                self.add_to_waste_map(Rect { x: target_rect.x + request_width, y: target_rect.y, width: leftover_w, height: target_rect.height });
                self.add_to_waste_map(Rect { x: target_rect.x, y: target_rect.y + request_height, width: request_width, height: leftover_h });
            } else {
                self.add_to_waste_map(Rect { x: target_rect.x, y: target_rect.y + request_height, width: target_rect.width, height: leftover_h });
                self.add_to_waste_map(Rect { x: target_rect.x + request_width, y: target_rect.y, width: leftover_w, height: request_height });
            }
            return true;
        }
        false
    }
}

// BL (Bottom-Left)
// greater is better, lesser is worse.
fn cmp_by_bl(a: (u32, u32), b: (u32, u32)) -> std::cmp::Ordering {
    if  a.1 == b.1 {
        u32::cmp(&b.0, &a.0)
    } else {
        u32::cmp(&b.1, &a.1)
    }
}

// BSSF (Best Short Side Fit)
// greater is better, lesser is worse.
fn cmp_by_bssf(x: (u32, u32), a: (u32, u32), b: (u32, u32)) -> std::cmp::Ordering {
    let short_a = u32::min(a.0 - x.0, a.1 - x.1);
    let short_b = u32::min(b.0 - x.0, b.1 - x.1);
    u32::cmp(&short_b, &short_a)
}

/// Solves the rectangle packing problem using an online algorithm.
/// Unlike the offline variant, this solver does not pre-sort or evaluate the entire request batch as a whole.
/// Instead, it processes each rectangle sequentially in the exact order they are provided in the `requests` slice.
///
/// This solver implements the SKYLINE-BL-WM-BNF heuristics.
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
pub fn solve(requests: &[RequestRect], bin_width: u32, bin_height: u32, allow_transpose: bool) -> Option<Vec<Bin>> {
    let mut bins: Vec<InternalBin> = vec![InternalBin::new(bin_width, bin_height)];

    for request in requests {
        let current_bin_idx = bins.len() - 1;

        let score_n = bins[current_bin_idx].find_skyline_position(request.width, request.height);
        let score_t = bins[current_bin_idx].find_skyline_position(request.height, request.width);

        let transpose = allow_transpose && match (score_t, score_n) {
            (Some((_, x, y)), Some((_, u, v))) => cmp_by_bl((x, y), (u, v)),
            (Some(_), None) => std::cmp::Ordering::Greater,
            (None, Some(_)) => std::cmp::Ordering::Less,
            (None, None) => std::cmp::Ordering::Equal,
        }.is_gt();

        let request_width = if transpose { request.height } else { request.width };
        let request_height = if transpose { request.width } else { request.height };

        // try to place the request in the waste map of the current bin
        if bins[current_bin_idx].try_place_in_waste_map(request_width, request_height, request.id, transpose) {
            continue;
        }

        // try to place the request in the current bin using the skyline algorithm
        if let Some((skyline_idx, x, y)) = bins[current_bin_idx].find_skyline_position(request_width, request_height) {
            let rect = Rect { x, y, width: request_width, height: request_height };
            bins[current_bin_idx].occupied_rects.push(OccupiedRect { id: request.id, rect, transpose });
            bins[current_bin_idx].commit_skyline(skyline_idx, rect);
            continue;
        }

        // create a new bin if the current one cannot accommodate the request
        let mut new_bin = InternalBin::new(bin_width, bin_height);
        let transpose = allow_transpose && (request.width > bin_width || request.height > bin_height);
        let request_width = if transpose { request.height } else { request.width };
        let request_height = if transpose { request.width } else { request.height };

        let (skyline_idx, x, y) = new_bin.find_skyline_position(request_width, request_height)?;
        let rect = Rect { x, y, width: request_width, height: request_height };
        new_bin.occupied_rects.push(OccupiedRect { id: request.id, rect, transpose });
        new_bin.commit_skyline(skyline_idx, rect);
        
        bins.push(new_bin);
    }

    let bins = bins.into_iter()
        .map(|bin| Bin { width: bin.width, height: bin.height, occupied_rects: bin.occupied_rects })
        .collect::<Vec<_>>();
    Some(bins)
}

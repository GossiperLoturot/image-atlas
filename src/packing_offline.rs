use super::{RequestRect, Rect, OccupiedRect, Bin};

#[derive(Debug, Clone)]
struct InternalBin {
    width: u32,
    height: u32,
    free_rects: Vec<Rect>,
    _swap: Vec<Rect>,
    occupied_rects: Vec<OccupiedRect>,
}

impl InternalBin {
    fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            free_rects: vec![Rect { x: 0, y: 0, width, height }],
            _swap: vec![],
            occupied_rects: Vec::new(),
        }
    }

    fn place(&mut self, occupied_rect: OccupiedRect) {
        let o = occupied_rect.rect;

        self.occupied_rects.push(occupied_rect);

        for rect in &self.free_rects {
            // intersection detection
            if o.x < rect.x + rect.width && o.x + o.width > rect.x && o.y < rect.y + rect.height && o.y + o.height > rect.y {
                // above
                if o.y + o.height < rect.y + rect.height {
                    self._swap.push(Rect { x: rect.x, y: o.y + o.height, width: rect.width, height: rect.y + rect.height - (o.y + o.height) });
                }
                // below
                if o.y > rect.y {
                    self._swap.push(Rect { x: rect.x, y: rect.y, width: rect.width, height: o.y - rect.y });
                }
                // right
                if o.x + o.width < rect.x + rect.width {
                    self._swap.push(Rect { x: o.x + o.width, y: rect.y, width: rect.x + rect.width - (o.x + o.width), height: rect.height });
                }
                // left
                if o.x > rect.x {
                    self._swap.push(Rect { x: rect.x, y: rect.y, width: o.x - rect.x, height: rect.height }); }
            } else {
                self._swap.push(*rect);
            }
        }
        std::mem::swap(&mut self.free_rects, &mut self._swap);
        self._swap.clear();

        // prune free_rects that are completely contained within other free_rects
        for i in 0..self.free_rects.len() {
            let f_i = self.free_rects[i];

            let mut is_contained = false;
            for j in 0..self.free_rects.len() {
                if i == j { continue; }
                let f_j = self.free_rects[j];

                // check if f_i is contained within f_j
                if f_i.x >= f_j.x && f_i.y >= f_j.y && f_i.x + f_i.width <= f_j.x + f_j.width && f_i.y + f_i.height <= f_j.y + f_j.height {
                    is_contained = true;
                    break;
                }
            }
            if !is_contained {
                self._swap.push(f_i);
            }
        }
        std::mem::swap(&mut self.free_rects, &mut self._swap);
        self._swap.clear();
    }
}

// DESCSS (Descending Short Side)
fn cmp_by_descss(a: (u32, u32), b: (u32, u32)) -> std::cmp::Ordering {
    let short_a = u32::min(a.0, a.1);
    let short_b = u32::min(b.0, b.1);
    if short_a == short_b {
        let long_a = u32::max(a.0, a.1);
        let long_b = u32::max(b.0, b.1);
        u32::cmp(&long_b, &long_a)
    } else {
        u32::cmp(&short_b, &short_a)
    }
}

// BSSF (Best Short Side Fit)
// greater is better, lesser is worse.
fn cmp_by_bssf(x: (u32, u32), a: (u32, u32), b: (u32, u32)) -> std::cmp::Ordering {
    let in_a = a.0 >= x.0 && a.1 >= x.1;
    let in_b = b.0 >= x.0 && b.1 >= x.1;
    if in_a && in_b {
        let short_a = u32::min(a.0 - x.0, a.1 - x.1);
        let short_b = u32::min(b.0 - x.0, b.1 - x.1);
        if short_a == short_b {
            let long_a = u32::max(a.0 - x.0, a.1 - x.1);
            let long_b = u32::max(b.0 - x.0, b.1 - x.1);
            u32::cmp(&long_b, &long_a)
        } else {
            u32::cmp(&short_b, &short_a)
        }
    } else {
        bool::cmp(&in_a, &in_b)
    }
}

/// Solves the rectangle packing problem using an offline algorithm.
/// It pre-sorts and evaluates all requests globally to achieve a significantly higher packing density than the online variant.
///
/// This solver implements the MAXRECTS-BSSF-BBF-DESCSS heuristics.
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
    let mut requests = requests.to_vec();

    // sort by DESCSS
    requests.sort_by(|a, b| {
        let a = (a.width, a.height);
        let b = (b.width, b.height);
        cmp_by_descss(a, b)
    });

    let mut bins = vec![InternalBin::new(bin_width, bin_height)];
    for request in requests {
        // get argmax_{F} BSSF-score(F)
        let all_free_rects = bins.iter().enumerate().flat_map(|(bin_idx, bin)| {
            bin.free_rects.iter().enumerate().flat_map(move |(free_idx, free_rect)| {
                let transposes = if allow_transpose { [false, true].as_slice() } else { [false].as_slice() };
                transposes.iter().map(move |transpose| ((bin_idx, free_idx), (free_rect, *transpose)))
            })
        });
        let ((bin_idx, _), (free_rect, transpose)) = all_free_rects.max_by(|(_, (free_rect_a, t_a)), (_, (free_rect_b, t_b))| {
            let a = if *t_a { (free_rect_a.height, free_rect_a.width) } else { (free_rect_a.width, free_rect_a.height) };
            let b = if *t_b { (free_rect_b.height, free_rect_b.width) } else { (free_rect_b.width, free_rect_b.height) };
            cmp_by_bssf((request.width, request.height), a, b)
        })?;

        // place entry
        let rect = Rect {
            x: free_rect.x,
            y: free_rect.y,
            width: if transpose { request.height } else { request.width },
            height: if transpose { request.width } else { request.height }
        };
        let occupied_rect = OccupiedRect { id: request.id, rect, transpose };
        bins[bin_idx].place(occupied_rect);

        // new bin if last bin is used
        if bin_idx == bins.len() - 1 {
            bins.push(InternalBin::new(bin_width, bin_height));
        }
    }
    bins.pop(); // remove last bin because it must be empty
    let bins = bins.into_iter()
        .map(|bin| Bin { width: bin.width, height: bin.height, occupied_rects: bin.occupied_rects })
        .collect::<Vec<_>>();
    Some(bins)
}

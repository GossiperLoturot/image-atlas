// Offline packing algorithm
// MAXRECTS-BSSF-BBF-DESCSS (by J. Jylänki, “A Thousand Ways to Pack the Bin - A Practical Approach to Two-Dimensional Rectangle Bin Packing”.)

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
    free_rects: Vec<Rect>,
    _swap: Vec<Rect>,
    pub occupied_rects: Vec<OccupiedRect>,
}

impl Bin {
    fn new(width: i32, height: i32) -> Self {
        Bin {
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
fn cmp_by_descss(a: (i32, i32), b: (i32, i32)) -> std::cmp::Ordering {
    let short_a = i32::min(a.0, a.1);
    let short_b = i32::min(b.0, b.1);
    if short_a == short_b {
        let long_a = i32::max(a.0, a.1);
        let long_b = i32::max(b.0, b.1);
        i32::cmp(&long_b, &long_a)
    } else {
        i32::cmp(&short_b, &short_a)
    }
}

// BSSF (Best Short Side Fit)
// greater is better, lesser is worse.
fn cmp_by_bssf(x: (i32, i32), a: (i32, i32), b: (i32, i32)) -> std::cmp::Ordering {
    let in_a = a.0 >= x.0 && a.1 >= x.1;
    let in_b = b.0 >= x.0 && b.1 >= x.1;
    if in_a && in_b {
        let short_a = i32::min(a.0 - x.0, a.1 - x.1);
        let short_b = i32::min(b.0 - x.0, b.1 - x.1);
        if short_a == short_b {
            let long_a = i32::max(a.0 - x.0, a.1 - x.1);
            let long_b = i32::max(b.0 - x.0, b.1 - x.1);
            i32::cmp(&long_b, &long_a)
        } else {
            i32::cmp(&short_b, &short_a)
        }
    } else {
        bool::cmp(&in_a, &in_b)
    }
}

pub fn solve(requests: &[RequestRect], bin_width: i32, bin_height: i32) -> Option<Vec<Bin>> {
    let mut requests = requests.to_vec();

    // sort by DESCSS
    requests.sort_by(|a, b| {
        let a = (a.width, a.height);
        let b = (b.width, b.height);
        cmp_by_descss(a, b)
    });

    let mut bins: Vec<Bin> = vec![Bin::new(bin_width, bin_height)];
    for request in requests {
        // get argmax_{F} BSSF-score(F)
        let all_free_rects = bins.iter().enumerate().flat_map(|(bin_idx, bin)| {
            bin.free_rects.iter().enumerate().flat_map(move |(free_idx, free_rect)| {
                [false, true].iter().map(move |transpose| ((bin_idx, free_idx), (free_rect, *transpose)))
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
            bins.push(Bin::new(bin_width, bin_height));
        }
    }
    bins.pop(); // remove last bin because it must be empty
    Some(bins)
}

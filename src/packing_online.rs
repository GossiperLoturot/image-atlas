// Online packing algorithm
// SKYLINE-BL-WM-BNF (by J. Jylänki, “A Thousand Ways to Pack the Bin - A Practical Approach to Two-Dimensional Rectangle Bin Packing”.)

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Skyline {
    x: i32,
    y: i32,
    width: i32,
}

#[derive(Debug, Clone)]
pub struct Bin {
    pub width: i32,
    pub height: i32,
    skylines: Vec<Skyline>,
    waste_map: Vec<Rect>,
    pub occupied_rects: Vec<OccupiedRect>,
}

impl Bin {
    pub fn new(width: i32, height: i32) -> Self {
        Bin {
            width,
            height,
            skylines: vec![Skyline { x: 0, y: 0, width }],
            waste_map: vec![],
            occupied_rects: vec![],
        }
    }

    fn find_skyline_position(&self, request_width: i32, request_height: i32) -> Option<(usize, i32, i32)> {
        let mut best_y = i32::MAX;
        let mut best_x = i32::MAX;
        let mut best_idx = None;

        for i in 0..self.skylines.len() {
            let skyline = self.skylines[i];
            
            if skyline.x + request_width > self.width {
                continue;
            }

            let mut current_max_y = skyline.y;
            let mut width_left = request_width - skyline.width;
            let mut j = i;
            while width_left > 0 && j + 1 < self.skylines.len() {
                j += 1;
                let next_skyline = self.skylines[j];
                current_max_y = i32::max(current_max_y, next_skyline.y);
                width_left -= next_skyline.width;
            }
            if width_left > 0 {
                continue;
            }

            if current_max_y + request_height > self.height {
                continue;
            }

            if current_max_y < best_y || (current_max_y == best_y && skyline.x < best_x) {
                best_y = current_max_y;
                best_x = skyline.x;
                best_idx = Some(i);
            }
        }

        best_idx.map(|idx| (idx, best_x, best_y))
    }

    fn commit_skyline(&mut self, skyline_idx: usize, rect: Rect) {
        let mut i = skyline_idx;
        while i < self.skylines.len() {
            let skyline = self.skylines[i];
            if skyline.x >= rect.x + rect.width {
                break;
            }

            if rect.y > skyline.y {
                let waste_width = i32::max(skyline.x + skyline.width, rect.x + rect.width) - skyline.x;
                self.add_to_waste_map(Rect { x: skyline.x, y: skyline.y, width: waste_width, height: rect.y - skyline.y });
            }
            i += 1;
        }

        let new_skyline = Skyline { x: rect.x, y: rect.y + rect.height, width: rect.width };

        let mut j = skyline_idx;
        let mut width_to_cover = rect.width;
        let mut remove_count = 0;
        while j < self.skylines.len() && width_to_cover > 0 {
            let skyline = self.skylines[j];
            if skyline.width <= width_to_cover {
                width_to_cover -= skyline.width;
                remove_count += 1;
                j += 1;
            } else {
                self.skylines[j].x += width_to_cover;
                self.skylines[j].width -= width_to_cover;
                break;
            }
        }

        self.skylines.splice(skyline_idx..(skyline_idx + remove_count), vec![new_skyline]);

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

    fn add_to_waste_map(&mut self, new_rect: Rect) {
        if new_rect.width <= 0 || new_rect.height <= 0 { return; }

        for w in &self.waste_map {
            if new_rect.x >= w.x && new_rect.y >= w.y && new_rect.x + new_rect.width <= w.x + w.width && new_rect.y + new_rect.height <= w.y + w.height {
                return;
            }
        }
        self.waste_map.push(new_rect);
    }

    fn try_place_in_waste_map(&mut self, request_width: i32, request_height: i32, id: usize, transpose: bool) -> bool {
        let mut best_idx = None;
        let mut best_short_side = i32::MAX;

        for (i, w) in self.waste_map.iter().enumerate() {
            if w.width >= request_width && w.height >= request_height {
                let short_side = (w.width - request_width).min(w.height - request_height);
                if short_side < best_short_side {
                    best_short_side = short_side;
                    best_idx = Some(i);
                }
            }
        }

        if let Some(idx) = best_idx {
            let target_rect = self.waste_map.remove(idx);
            
            let rect = Rect { x: target_rect.x, y: target_rect.y, width: request_width, height: request_height };
            self.occupied_rects.push(OccupiedRect { id, rect, transpose });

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

pub fn solve(requests: &[RequestRect], bin_width: i32, bin_height: i32) -> Option<Vec<Bin>> {
    let mut bins: Vec<Bin> = vec![Bin::new(bin_width, bin_height)];

    for request in requests {
        let current_bin_idx = bins.len() - 1;

        let score_n = bins[current_bin_idx].find_skyline_position(request.width, request.height);
        let score_t = bins[current_bin_idx].find_skyline_position(request.height, request.width);

        let transpose = match (score_n, score_t) {
            (Some((_, nx, ny)), Some((_, tx, ty))) => { ty < ny || (ty == ny && tx < nx) }
            (Some(_), None) => false,
            (None, Some(_)) => true,
            (None, None) => false,
        };

        let request_width = if transpose { request.height } else { request.width };
        let request_height = if transpose { request.width } else { request.height };

        if bins[current_bin_idx].try_place_in_waste_map(request_width, request_height, request.id, transpose) {
            continue;
        }

        if let Some((seg_idx, x, y)) = bins[current_bin_idx].find_skyline_position(request_width, request_height) {
            let rect = Rect { x, y, width: request_width, height: request_height };
            bins[current_bin_idx].occupied_rects.push(OccupiedRect { id: request.id, rect, transpose });
            bins[current_bin_idx].commit_skyline(seg_idx, rect);
            continue;
        }

        let mut new_bin = Bin::new(bin_width, bin_height);
        let transpose = request.width > bin_width || request.height > bin_height;
        let request_width = if transpose { request.height } else { request.width };
        let request_height = if transpose { request.width } else { request.height };

        let (skyline_idx, x, y) = new_bin.find_skyline_position(request_width, request_height)?;
        
        let rect = Rect { x, y, width: request_width, height: request_height };
        new_bin.occupied_rects.push(OccupiedRect { id: request.id, rect, transpose });
        new_bin.commit_skyline(skyline_idx, rect);
        
        bins.push(new_bin);
    }

    Some(bins)
}

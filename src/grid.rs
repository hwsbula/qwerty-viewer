use egui::{vec2, Rect, Vec2};

const VIDEO_ASPECT: f32 = 16.0 / 9.0;
const GAP: f32 = 2.0;

pub fn camera_tiles(bounds: Rect, count: usize, columns: usize) -> Vec<Rect> {
    if columns == 0 {
        return fullscreen_tiles(bounds, count);
    }
    if count == 0 || !bounds.is_positive() {
        return Vec::new();
    }
    let columns = columns.min(count);
    let rows = count.div_ceil(columns);
    let width = (bounds.width() - GAP * (columns - 1) as f32) / columns as f32;
    let height = (bounds.height() - GAP * (rows - 1) as f32) / rows as f32;
    let width = width.min(height * VIDEO_ASPECT).max(0.);
    let size = vec2(width, width / VIDEO_ASPECT);
    let total_height = rows as f32 * size.y + GAP * (rows - 1) as f32;
    (0..count)
        .map(|index| {
            let row = index / columns;
            let row_count = columns.min(count - row * columns);
            let total_width = row_count as f32 * size.x + GAP * (row_count - 1) as f32;
            Rect::from_min_size(
                egui::pos2(
                    bounds.center().x - total_width / 2.
                        + (index % columns) as f32 * (size.x + GAP),
                    bounds.center().y - total_height / 2. + row as f32 * (size.y + GAP),
                ),
                size,
            )
        })
        .collect()
}

/// Fit every camera on screen, choosing the uniform layout with the largest video area.
/// Videos retain their aspect ratio; an incomplete final row is centered.
pub fn fullscreen_tiles(bounds: Rect, count: usize) -> Vec<Rect> {
    if count == 0 || !bounds.is_positive() {
        return Vec::new();
    }
    let mut best_columns = 1;
    let mut best_size = Vec2::ZERO;
    let mut best_area = 0.0;
    for columns in 1..=count {
        let rows = count.div_ceil(columns);
        let width = (bounds.width() - GAP * (columns - 1) as f32) / columns as f32;
        let height = (bounds.height() - GAP * (rows - 1) as f32) / rows as f32;
        let video_width = width.min(height * VIDEO_ASPECT).max(0.0);
        let size = vec2(video_width, video_width / VIDEO_ASPECT);
        let area = size.x * size.y;
        if area > best_area {
            best_columns = columns;
            best_size = size;
            best_area = area;
        }
    }
    let rows = count.div_ceil(best_columns);
    let total_height = rows as f32 * best_size.y + (rows - 1) as f32 * GAP;
    let top = bounds.center().y - total_height / 2.0;
    (0..count)
        .map(|index| {
            let row = index / best_columns;
            let column = index % best_columns;
            let row_count = best_columns.min(count - row * best_columns);
            let row_width = row_count as f32 * best_size.x + (row_count - 1) as f32 * GAP;
            let left = bounds.center().x - row_width / 2.0;
            Rect::from_min_size(
                egui::pos2(
                    left + column as f32 * (best_size.x + GAP),
                    top + row as f32 * (best_size.y + GAP),
                ),
                best_size,
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cameras_fit_without_overlap_or_cropping_on_different_screens() {
        for size in [
            vec2(1920., 1080.),
            vec2(1440., 900.),
            vec2(3440., 1440.),
            vec2(1080., 1920.),
        ] {
            let bounds = Rect::from_min_size(egui::pos2(17., 31.), size);
            for count in 1..=24 {
                let tiles = fullscreen_tiles(bounds, count);
                assert_eq!(tiles.len(), count);
                for (i, tile) in tiles.iter().enumerate() {
                    assert!(bounds.expand(0.01).contains_rect(*tile));
                    assert!((tile.aspect_ratio() - VIDEO_ASPECT).abs() < 0.001);
                    for other in &tiles[i + 1..] {
                        assert!(!tile.intersects(*other));
                    }
                }
                // No other uniform column count can produce larger video tiles.
                let actual_area = tiles[0].area();
                for columns in 1..=count {
                    let rows = count.div_ceil(columns);
                    let w = (size.x - GAP * (columns - 1) as f32) / columns as f32;
                    let h = (size.y - GAP * (rows - 1) as f32) / rows as f32;
                    let possible_width = w.min(h * VIDEO_ASPECT);
                    assert!(actual_area + 1.0 >= possible_width * possible_width / VIDEO_ASPECT);
                }
            }
        }
    }
    #[test]
    fn one_camera_fills_screen_and_four_fill_a_two_by_two_grid() {
        let bounds = Rect::from_min_size(egui::Pos2::ZERO, vec2(1920., 1080.));
        assert_eq!(fullscreen_tiles(bounds, 1), vec![bounds]);
        assert!(fullscreen_tiles(bounds, 0).is_empty());
        let four = fullscreen_tiles(bounds, 4);
        assert!(four.iter().map(|r| r.area()).sum::<f32>() / bounds.area() > 0.99);
        assert!(four[0].center().x < four[1].center().x);
        assert!(four[2].center().y > four[0].center().y);
    }
}

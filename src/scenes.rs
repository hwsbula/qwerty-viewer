//! Original geometric sample scenes. These illustrations are never presented as live video.
use egui::*;
fn color(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}
struct Scene<'a> {
    p: Painter,
    rect: Rect,
    _marker: std::marker::PhantomData<&'a ()>,
}
impl Scene<'_> {
    fn pos(&self, x: f32, y: f32) -> Pos2 {
        self.rect.min + vec2(x * self.rect.width(), y * self.rect.height())
    }
    fn rect(&self, x: f32, y: f32, w: f32, h: f32, c: Color32) {
        self.p.rect_filled(
            Rect::from_min_max(self.pos(x, y), self.pos(x + w, y + h)),
            0.,
            c,
        );
    }
    fn poly(&self, pts: &[(f32, f32)], c: Color32) {
        self.p.add(Shape::convex_polygon(
            pts.iter().map(|(x, y)| self.pos(*x, *y)).collect(),
            c,
            Stroke::NONE,
        ));
    }
    fn line(&self, a: (f32, f32), b: (f32, f32), width: f32, c: Color32) {
        self.p.line_segment(
            [self.pos(a.0, a.1), self.pos(b.0, b.1)],
            Stroke::new(width, c),
        );
    }
    fn ellipse(&self, x: f32, y: f32, rx: f32, ry: f32, c: Color32) {
        self.p.add(Shape::ellipse_filled(
            self.pos(x, y),
            vec2(rx * self.rect.width(), ry * self.rect.height()),
            c,
        ));
    }
    fn tree(&self, x: f32, y: f32, s: f32) {
        self.rect(x - 0.008 * s, y, 0.016 * s, 0.26 * s, color(58, 68, 60));
        for (dx, dy, r) in [
            (-0.035, -0.02, 0.065),
            (0.018, -0.08, 0.07),
            (0.065, 0.01, 0.063),
            (-0.01, 0.055, 0.075),
        ] {
            self.ellipse(
                x + dx * s,
                y + dy * s,
                r * s,
                r * 1.45 * s,
                color((45. + dx * 100.) as u8, (72. + dy * 90.) as u8, 63),
            );
        }
    }
}
pub fn draw(p: &Painter, rect: Rect, index: usize) {
    let s = Scene {
        p: p.with_clip_rect(rect),
        rect,
        _marker: std::marker::PhantomData,
    };
    // A soft sky gradient gives the illustrations depth without using stock footage.
    let (top, bottom) = match index {
        0 => (color(127, 145, 143), color(87, 109, 106)),
        1 => (color(120, 145, 150), color(167, 177, 160)),
        2 => (color(130, 147, 153), color(169, 176, 166)),
        _ => (color(132, 144, 143), color(98, 118, 116)),
    };
    let mut mesh = Mesh::default();
    let points = [
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
    ];
    for (i, pos) in points.into_iter().enumerate() {
        mesh.colored_vertex(pos, if i < 2 { top } else { bottom });
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    s.p.add(Shape::mesh(mesh));
    match index {
        0 => {
            s.rect(0., 0.43, 1., 0.57, color(83, 99, 88));
            s.poly(
                &[(0., 0.), (0.58, 0.), (0.57, 0.57), (0., 0.91)],
                color(149, 155, 141),
            );
            s.poly(
                &[(0., 0.), (0.58, 0.), (0.57, 0.09), (0., 0.18)],
                color(73, 90, 85),
            );
            for i in 0..12 {
                let y = i as f32 * 0.058;
                s.line(
                    (0., y + 0.16),
                    (0.57, y * 0.56 + 0.08),
                    1.,
                    color(120, 131, 119),
                );
            }
            s.poly(
                &[(0.1, 0.13), (0.34, 0.07), (0.34, 0.66), (0.1, 0.81)],
                color(61, 79, 77),
            );
            s.poly(
                &[(0.12, 0.16), (0.32, 0.11), (0.32, 0.64), (0.12, 0.76)],
                color(38, 57, 57),
            );
            for i in 0..4 {
                s.poly(
                    &[
                        (0.145, 0.21 + i as f32 * 0.11),
                        (0.294, 0.18 + i as f32 * 0.1),
                        (0.294, 0.25 + i as f32 * 0.1),
                        (0.145, 0.29 + i as f32 * 0.11),
                    ],
                    color(63, 85, 82),
                );
            }
            s.ellipse(0.287, 0.453, 0.006, 0.013, color(174, 181, 164));
            s.poly(
                &[(0., 0.9), (0.57, 0.57), (0.83, 0.57), (1., 1.), (0., 1.)],
                color(139, 147, 131),
            );
            for i in 0..6 {
                let y = 0.59 + i as f32 * 0.076;
                s.line((0., y + 0.2), (0.86, y), 1., color(111, 124, 110));
            }
            s.poly(
                &[(0.35, 0.77), (0.51, 0.684), (0.59, 0.81), (0.40, 0.94)],
                color(76, 91, 82),
            );
            s.rect(0.39, 0.18, 0.09, 0.21, color(177, 181, 159));
            s.rect(0.405, 0.198, 0.06, 0.17, color(78, 102, 100));
            s.rect(0.49, 0.305, 0.025, 0.055, color(62, 80, 76));
            s.poly(
                &[(0.65, 0.59), (0.73, 0.59), (0.715, 0.77), (0.665, 0.77)],
                color(58, 76, 68),
            );
            s.tree(0.69, 0.48, 0.44);
            s.tree(0.95, 0.29, 0.92);
            s.tree(0.84, 0.38, 0.6);
            s.poly(
                &[(0.83, 0.56), (1., 0.57), (1., 1.), (0.95, 1.)],
                color(59, 87, 69),
            );
            for i in 0..14 {
                let x = 0.82 + (i as f32 * 0.017);
                s.line((x, 0.55), (x + 0.04, 0.85), 1., color(90, 113, 88));
            }
        }
        1 => {
            s.rect(0., 0.46, 1., 0.54, color(82, 112, 85));
            s.poly(
                &[
                    (0., 0.68),
                    (0.43, 0.49),
                    (0.68, 0.5),
                    (1., 0.85),
                    (1., 1.),
                    (0., 1.),
                ],
                color(95, 124, 89),
            );
            s.rect(0., 0.37, 1., 0.11, color(95, 115, 101));
            for i in 0..26 {
                let x = i as f32 * 0.041;
                s.rect(x, 0.34, 0.006, 0.22, color(116, 132, 111));
            }
            s.line((0., 0.39), (1., 0.39), 3., color(115, 130, 112));
            s.tree(0.07, 0.34, 0.9);
            s.tree(0.26, 0.32, 0.6);
            s.tree(0.91, 0.27, 1.2);
            s.tree(0.77, 0.33, 0.7);
            s.poly(
                &[(0.45, 0.48), (0.52, 0.48), (0.43, 1.), (0.20, 1.)],
                color(154, 162, 141),
            );
            for i in 0..6 {
                let y = 0.53 + i as f32 * 0.09;
                s.line(
                    (0.37 - (y - 0.5) * 0.34, y),
                    (0.52 - (y - 0.5) * 0.17, y),
                    2.,
                    color(110, 128, 105),
                );
            }
            s.poly(
                &[(0.64, 0.58), (0.8, 0.58), (0.88, 0.7), (0.67, 0.7)],
                color(137, 145, 118),
            );
            s.line((0.68, 0.68), (0.68, 0.82), 3., color(65, 85, 69));
            s.line((0.84, 0.68), (0.85, 0.79), 3., color(65, 85, 69));
            s.poly(
                &[(0.65, 0.55), (0.8, 0.55), (0.83, 0.59), (0.64, 0.59)],
                color(163, 167, 132),
            );
            s.rect(0.665, 0.51, 0.006, 0.09, color(68, 90, 72));
            s.poly(
                &[(0.53, 0.51), (0.75, 0.3), (0.94, 0.52)],
                color(114, 144, 129),
            );
            s.line((0.75, 0.3), (0.75, 0.68), 2., color(74, 96, 77));
            s.poly(
                &[(0., 0.82), (0.21, 0.73), (0.22, 1.), (0., 1.)],
                color(67, 91, 73),
            );
            for i in 0..7 {
                s.ellipse(i as f32 * 0.034, 0.85, 0.03, 0.045, color(82, 113, 81));
            }
        }
        2 => {
            s.rect(0., 0.4, 1., 0.6, color(95, 113, 100));
            s.poly(
                &[(0.34, 0.38), (0.71, 0.38), (1., 1.), (0., 1.)],
                color(133, 144, 137),
            );
            s.poly(
                &[(0., 0.), (0.5, 0.), (0.41, 0.51), (0., 0.69)],
                color(147, 156, 143),
            );
            s.poly(
                &[(0., 0.15), (0.42, 0.13), (0.36, 0.49), (0., 0.62)],
                color(89, 105, 98),
            );
            for i in 0..6 {
                let y = 0.2 + i as f32 * 0.065;
                s.line(
                    (0., y + 0.02),
                    (0.4 - (y - 0.2) * 0.13, y),
                    2.,
                    color(114, 127, 114),
                );
            }
            s.poly(
                &[(0.48, 0.43), (0.67, 0.43), (0.76, 0.69), (0.46, 0.7)],
                color(66, 88, 89),
            );
            s.poly(
                &[(0.48, 0.45), (0.53, 0.36), (0.65, 0.36), (0.68, 0.45)],
                color(79, 105, 104),
            );
            s.poly(
                &[(0.52, 0.38), (0.64, 0.38), (0.665, 0.45), (0.49, 0.45)],
                color(143, 160, 150),
            );
            s.poly(
                &[(0.47, 0.53), (0.70, 0.53), (0.74, 0.65), (0.46, 0.66)],
                color(92, 116, 111),
            );
            s.ellipse(0.49, 0.7, 0.025, 0.025, color(39, 52, 52));
            s.ellipse(0.71, 0.7, 0.025, 0.025, color(39, 52, 52));
            s.poly(
                &[(0.48, 0.58), (0.53, 0.58), (0.53, 0.6), (0.48, 0.6)],
                color(198, 204, 175),
            );
            s.poly(
                &[(0.68, 0.58), (0.72, 0.58), (0.73, 0.6), (0.68, 0.6)],
                color(198, 204, 175),
            );
            s.rect(0.565, 0.632, 0.08, 0.023, color(164, 174, 154));
            s.tree(0.86, 0.23, 1.15);
            s.tree(0.96, 0.38, 0.6);
            s.poly(&[(0.8, 0.43), (1., 0.45), (1., 1.)], color(67, 96, 75));
            s.line((0.78, 0.42), (1., 0.96), 2., color(168, 177, 154));
            s.poly(
                &[(0., 0.84), (0.27, 0.73), (0.35, 1.), (0., 1.)],
                color(98, 117, 94),
            );
        }
        _ => {
            s.poly(
                &[(0., 0.), (1., 0.), (0.79, 0.6), (0.15, 0.6)],
                color(157, 162, 146),
            );
            s.poly(
                &[(0., 0.), (0.15, 0.11), (0.15, 0.6), (0., 1.)],
                color(126, 142, 129),
            );
            s.poly(
                &[(1., 0.), (0.79, 0.12), (0.79, 0.6), (1., 1.)],
                color(108, 128, 118),
            );
            s.poly(
                &[(0.15, 0.6), (0.79, 0.6), (1., 1.), (0., 1.)],
                color(137, 143, 117),
            );
            for i in 0..9 {
                let x = i as f32 * 0.14;
                s.line((0.2 + x * 0.6, 0.6), (x, 1.), 1., color(115, 126, 103));
            }
            s.rect(0.23, 0.14, 0.26, 0.34, color(197, 205, 179));
            s.rect(0.245, 0.155, 0.23, 0.3, color(112, 148, 140));
            s.rect(0.353, 0.155, 0.012, 0.3, color(184, 194, 168));
            s.rect(0.245, 0.3, 0.23, 0.012, color(184, 194, 168));
            s.rect(0.21, 0.10, 0.025, 0.44, color(107, 129, 117));
            s.rect(0.485, 0.1, 0.035, 0.44, color(107, 129, 117));
            s.poly(
                &[(0.17, 0.68), (0.62, 0.64), (0.84, 0.94), (0.12, 0.98)],
                color(110, 133, 116),
            );
            s.poly(
                &[(0.64, 0.40), (0.8, 0.42), (0.91, 0.74), (0.66, 0.69)],
                color(62, 88, 85),
            );
            s.poly(
                &[(0.61, 0.55), (0.78, 0.56), (0.86, 0.77), (0.63, 0.78)],
                color(81, 109, 101),
            );
            s.poly(
                &[(0.63, 0.77), (0.86, 0.77), (0.85, 0.86), (0.62, 0.86)],
                color(55, 80, 76),
            );
            s.poly(
                &[(0.6, 0.52), (0.64, 0.52), (0.65, 0.78), (0.60, 0.78)],
                color(71, 98, 92),
            );
            s.poly(
                &[(0.78, 0.5), (0.83, 0.52), (0.9, 0.8), (0.85, 0.79)],
                color(71, 98, 92),
            );
            s.poly(
                &[(0.26, 0.68), (0.48, 0.66), (0.56, 0.79), (0.27, 0.82)],
                color(155, 165, 135),
            );
            s.line((0.29, 0.8), (0.29, 0.9), 3., color(69, 91, 74));
            s.line((0.53, 0.78), (0.53, 0.86), 3., color(69, 91, 74));
            s.ellipse(0.40, 0.73, 0.035, 0.015, color(102, 126, 107));
            s.tree(0.10, 0.49, 0.55);
            s.poly(
                &[(0.07, 0.65), (0.14, 0.65), (0.13, 0.79), (0.085, 0.79)],
                color(91, 111, 95),
            );
            s.rect(0.65, 0.17, 0.105, 0.16, color(92, 111, 101));
            s.rect(0.663, 0.185, 0.08, 0.13, color(166, 176, 145));
            s.poly(
                &[(0.67, 0.29), (0.7, 0.23), (0.73, 0.28)],
                color(106, 139, 117),
            );
        }
    }
    // Subtle scan lines are part of the sample illustration, not a simulated recording indicator.
    for y in (0..rect.height() as usize).step_by(4) {
        let yy = rect.top() + y as f32;
        s.p.line_segment(
            [pos2(rect.left(), yy), pos2(rect.right(), yy)],
            Stroke::new(0.5_f32, Color32::from_black_alpha(12)),
        );
    }
}

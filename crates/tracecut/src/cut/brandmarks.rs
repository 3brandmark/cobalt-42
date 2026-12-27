//! Brand-specific registration marks for print and cut: Summa OPOS and
//! Graphtec. Lengths in millimetres, like the rest of the crate.
//!
//! Summa OPOS, per the real Summa GoSign plugin (verified from the
//! installer's Inkscape scripts): OPOS-XY lays a column of 3 mm black
//! squares down the LEFT and RIGHT borders (spacing never over 400 mm,
//! halved to fit) plus a 3 mm XY sensor bar below the bottom border
//! (10 mm side margins); the XY2 variant adds a second bar above the
//! top. OPOS-CAM instead lays 5 mm black CIRCLES centred on all four
//! borders (same halving spacing) plus an origin triangle and reference
//! line below the bottom-left. Margins: XY 4x the marker side left and
//! right, 1x top and bottom; CAM 2x the marker size on every side.
//!
//! Graphtec (CM5 Registration Marks dialog): L-shaped brackets at the
//! page corners, arm `length` long and `thickness` wide, `margin` in
//! from the page edge. Style picks how many corners carry a mark:
//! 2 points = bottom two, 3 points = bottom two plus top left, 4
//! points = all four (the manual's recommendation for high accuracy).
//! `x_step` adds intermediate brackets along the bottom and top edges
//! for long prints (the segment-area styles); 0 disables them.
//!
//! The marks are drawn as filled shapes so a cutter's optical sensor
//! finds them, the same contract as [`super::marks`].

use super::{fin, finite_rect, polygon_path, rect_path};
use tracedraw_core::geometry::{BezPath, Circle, Point, Rect, Shape as _};

/// Which Graphtec mark style: how many corners carry a bracket.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum GraphtecPoints {
    /// Bottom-left and bottom-right.
    Two,
    /// Bottom two plus top-left.
    Three,
    /// All four corners (highest accuracy per the CM5 manual).
    #[default]
    Four,
}

/// Settings of [`graphtec_marks`], in millimetres.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct GraphtecSpec {
    /// How many corners carry a bracket.
    pub points: GraphtecPoints,
    /// Arm length of each L bracket.
    pub length: f64,
    /// Arm width (line thickness) of each bracket.
    pub thickness: f64,
    /// Distance from the page edge to the bracket.
    pub margin: f64,
    /// Extra brackets along the bottom and top edges every this far;
    /// 0: none.
    pub x_step: f64,
}

impl Default for GraphtecSpec {
    fn default() -> Self {
        GraphtecSpec {
            points: GraphtecPoints::Four,
            length: 5.0,
            thickness: 1.0,
            margin: 25.0,
            x_step: 0.0,
        }
    }
}

/// The most intermediate brackets along one edge.
pub const MAX_GRAPHTEC_EXTRA: usize = 100;

/// One L bracket: outer corner at `outer`, arms of `len` towards `ax,ay`
/// and `bx,by` (unit directions along the edges), width `w`.
fn bracket(outer: Point, ax: f64, ay: f64, bx: f64, by: f64, len: f64, w: f64) -> BezPath {
    let at = |u: f64, v: f64| Point::new(outer.x + u * ax + v * bx, outer.y + u * ay + v * by);
    let w = w.min(len);
    polygon_path(&[
        at(0.0, 0.0),
        at(len, 0.0),
        at(len, w),
        at(w, w),
        at(w, len),
        at(0.0, len),
    ])
}

/// Graphtec registration marks for the page box `area`.
pub fn graphtec_marks(area: Rect, spec: &GraphtecSpec) -> Vec<BezPath> {
    let mut out = Vec::new();
    if !finite_rect(area) {
        return out;
    }
    let r = area.abs();
    let len = fin(spec.length, 0.0);
    let w = fin(spec.thickness, 0.0);
    let m = fin(spec.margin, 0.0).max(0.0);
    if len <= 0.0 || w <= 0.0 {
        return out;
    }
    // The four corners with the two arm directions running along the
    // edges into the page.
    let corners = [
        (Point::new(r.x0 + m, r.y0 + m), 1.0, 0.0, 0.0, 1.0, true),
        (Point::new(r.x1 - m, r.y0 + m), -1.0, 0.0, 0.0, 1.0, true),
        (Point::new(r.x0 + m, r.y1 - m), 1.0, 0.0, 0.0, -1.0, false),
        (Point::new(r.x1 - m, r.y1 - m), -1.0, 0.0, 0.0, -1.0, false),
    ];
    let count = match spec.points {
        GraphtecPoints::Two => 2,
        GraphtecPoints::Three => 3,
        GraphtecPoints::Four => 4,
    };
    for (outer, ax, ay, bx, by, _bottom) in corners.iter().take(count) {
        out.push(bracket(*outer, *ax, *ay, *bx, *by, len, w));
    }
    let step = fin(spec.x_step, 0.0);
    if step > 0.0 {
        let span = (r.x1 - r.x0 - 2.0 * m).abs();
        if span > step {
            let n = ((span / step).ceil() as usize).min(MAX_GRAPHTEC_EXTRA + 1);
            for i in 1..n {
                let x = r.x0 + m + (r.x1 - r.x0 - 2.0 * m) * i as f64 / n as f64;
                // Intermediate brackets open into the page: along the
                // edge (+x) and across it (+y on the bottom, -y on top).
                out.push(bracket(
                    Point::new(x, r.y0 + m),
                    1.0,
                    0.0,
                    0.0,
                    1.0,
                    len,
                    w,
                ));
                out.push(bracket(
                    Point::new(x, r.y1 - m),
                    1.0,
                    0.0,
                    0.0,
                    -1.0,
                    len,
                    w,
                ));
            }
        }
    }
    out
}

/// Settings of [`summa_opos_marks`], in millimetres.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SummaOposSpec {
    /// Side of each black square marker (3 mm standard).
    pub marker: f64,
    /// Maximum spacing between markers along a border column (400 mm).
    pub x_distance: f64,
    /// Distance along the left row, corner to corner.
    pub y_distance: f64,
    /// Clear margin from the page edge to the origin marker.
    pub margin: f64,
    /// Extra markers between the first and last of a row (long jobs).
    pub segments: bool,
    /// Distance of the extra markers.
    pub segment_step: f64,
    /// The OPOS-XY2 variant: also lay an XY bar along the TOP border.
    pub xy2: bool,
}

impl Default for SummaOposSpec {
    fn default() -> Self {
        SummaOposSpec {
            marker: 3.0,
            x_distance: 400.0,
            y_distance: 400.0,
            margin: 10.0,
            segments: false,
            segment_step: 250.0,
            xy2: false,
        }
    }
}

impl SummaOposSpec {
    /// The OPOS-XY2 variant: bars along the bottom AND top borders.
    pub fn xy2() -> Self {
        SummaOposSpec {
            xy2: true,
            ..SummaOposSpec::default()
        }
    }
}

/// The most markers on one OPOS border column (the cutter's limit).
pub const MAX_OPOS_PER_ROW: usize = 54;

/// Summa OPOS registration marks for the page box `area`, matching the
/// real Summa GoSign plugin: a column of black squares down the LEFT and
/// RIGHT borders (spacing never over `spec.x_distance`), plus a
/// horizontal XY sensor bar just below the bottom border — and, for the
/// XY2 variant, a second bar just above the top border. Margins follow
/// the plugin: 4x the marker side left/right, 1x top/bottom.
pub fn summa_opos_marks(area: Rect, spec: &SummaOposSpec) -> Vec<BezPath> {
    let mut out = Vec::new();
    if !finite_rect(area) {
        return out;
    }
    let r = area.abs();
    let size = fin(spec.marker, 0.0);
    if size <= 0.0 {
        return out;
    }
    let dist = fin(spec.x_distance, 0.0).max(1.0);
    let margin_lr = size * 4.0;
    let margin_tb = size;
    // Border lines the marks sit on (just outside the page box). The
    // plugin anchors each square's INNER edge to its border line: the
    // left column grows leftwards from `left`, the right column right-
    // wards from `right` (a square spans [border, border + size]).
    let left = r.x0 - margin_lr - size;
    let right = r.x1 + margin_lr;
    let bottom = r.y0 - margin_tb;
    let top = r.y1 + 2.0 * margin_tb;
    let square = |cx: f64, cy: f64| rect_path(Rect::new(cx, cy, cx + size, cy + size));
    // Spacing: halve the span until it fits under `dist` (the plugin's
    // own loop), then walk the two border columns.
    let span = (top - bottom).abs();
    let mut spacing = span;
    let mut rows = 0usize;
    while spacing > dist {
        spacing /= 2.0;
        rows = rows * 2 + 1;
    }
    rows += 2;
    rows = rows.min(MAX_OPOS_PER_ROW);
    for i in 0..rows {
        let y = bottom + spacing * i as f64;
        if y > top + 0.5 {
            break;
        }
        out.push(square(left, y));
        out.push(square(right, y));
    }
    // The XY sensor bar: inset 10 mm + a marker from each border column,
    // 3 mm tall, sitting just below the bottom border (above the top for
    // the XY2 variant).
    let bar_x0 = left + 10.0 + size;
    let bar_x1 = right - 10.0 - size;
    if bar_x1 > bar_x0 {
        let bar_h = 3.0;
        out.push(rect_path(Rect::new(bar_x0, bottom - bar_h, bar_x1, bottom)));
        if spec.xy2 {
            out.push(rect_path(Rect::new(bar_x0, top, bar_x1, top + bar_h)));
        }
    }
    out
}

/// Summa OPOS-CAM registration marks for the page box `area`, per the
/// real plugin: 5 mm black circles CENTRED on all four borders (spacing
/// never over 400 mm, halved to fit; corners come from the vertical
/// columns, the horizontal rows fill in between), plus an origin
/// triangle and a 1 mm reference line below the bottom-left. The margin
/// from the job box to each border line is 2x the marker size.
pub fn summa_cam_marks(area: Rect) -> Vec<BezPath> {
    let mut out = Vec::new();
    if !finite_rect(area) {
        return out;
    }
    let r = area.abs();
    const SIZE: f64 = 5.0;
    const MARGIN: f64 = 2.0 * SIZE;
    const DIST: f64 = 400.0;
    let off = MARGIN + SIZE / 2.0;
    let left = r.x0 - off;
    let right = r.x1 + off;
    let bot = r.y0 - off;
    let top = r.y1 + off;
    let disc = |cx: f64, cy: f64| Circle::new(Point::new(cx, cy), SIZE / 2.0).to_path(0.01);
    // Vertical columns down the left and right borders.
    let mut spacing = (top - bot).abs();
    let mut rows = 0usize;
    while spacing > DIST {
        spacing /= 2.0;
        rows = rows * 2 + 1;
    }
    rows += 2;
    rows = rows.min(MAX_OPOS_PER_ROW);
    for i in 0..rows {
        let y = bot + spacing * i as f64;
        if y > top + 0.5 {
            break;
        }
        out.push(disc(left, y));
        out.push(disc(right, y));
    }
    // Horizontal rows along the bottom and top, between the corners.
    let mut hspacing = (right - left).abs();
    let mut cols = 0usize;
    while hspacing > DIST {
        hspacing /= 2.0;
        cols = cols * 2 + 1;
    }
    cols += 1;
    for i in 1..cols {
        let x = left + hspacing * i as f64;
        out.push(disc(x, bot));
        out.push(disc(x, top));
    }
    // Origin triangle (apex left) and reference line below the job.
    let lm = left + MARGIN + SIZE;
    let bm = r.y0 - (2.0 * SIZE + 2.0);
    out.push(polygon_path(&[
        Point::new(lm - 2.0, bm),
        Point::new(lm + 2.0, bm - 2.0),
        Point::new(lm + 2.0, bm + 2.0),
    ]));
    let lx0 = (lm + 1.0).min(left + hspacing / 2.0);
    let lx1 = (lm + 1.0).max(left + hspacing / 2.0);
    out.push(rect_path(Rect::new(lx0, bm - 0.5, lx1, bm + 0.5)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracedraw_core::geometry::Rect;

    fn page() -> Rect {
        Rect::new(0.0, 0.0, 297.0, 210.0)
    }

    #[test]
    fn opos_border_columns_and_bottom_bar() {
        let spec = SummaOposSpec::default();
        // A4 (297x210): border span 219 mm < 400, so one row of squares
        // at the top and bottom of each side = 4 squares + the XY bar.
        let marks = summa_opos_marks(page(), &spec);
        assert_eq!(marks.len(), 5);
        // The XY2 variant adds the top bar.
        let marks2 = summa_opos_marks(page(), &SummaOposSpec::xy2());
        assert_eq!(marks2.len(), 6);
    }

    #[test]
    fn opos_respects_the_cutter_row_limit() {
        let spec = SummaOposSpec {
            x_distance: 30.0,
            ..SummaOposSpec::default()
        };
        let marks = summa_opos_marks(page(), &spec);
        // Two border columns capped at MAX_OPOS_PER_ROW, plus the bar.
        assert!(marks.len() <= 2 * MAX_OPOS_PER_ROW + 1);
    }

    #[test]
    fn opos_xy2_variant_adds_a_bar() {
        let base = summa_opos_marks(page(), &SummaOposSpec::default());
        let xy2 = summa_opos_marks(page(), &SummaOposSpec::xy2());
        assert_eq!(xy2.len(), base.len() + 1);
    }

    #[test]
    fn cam_circles_on_all_four_borders_plus_origin() {
        let marks = summa_cam_marks(page());
        // A4: border span 235 mm < 400, so 2 rows x 2 columns = 4
        // circles; the horizontal span 322 mm adds no in-between ones;
        // plus the origin triangle and the reference line = 6.
        assert_eq!(marks.len(), 6);
    }

    #[test]
    fn cam_fills_a_large_table() {
        let big = Rect::new(0.0, 0.0, 1600.0, 1200.0);
        let marks = summa_cam_marks(big);
        // Vertical 1225 -> 306.25 spacing, 5 rows x 2 = 10 circles.
        // Horizontal 1625 -> 203.125 spacing, 7 inner x 2 edges = 14.
        // Plus triangle and line = 26.
        assert_eq!(marks.len(), 26);
    }

    #[test]
    fn cam_rejects_garbage() {
        let bad = Rect::new(f64::NAN, 0.0, 1.0, 1.0);
        assert!(summa_cam_marks(bad).is_empty());
    }

    #[test]
    fn graphtec_four_points_give_four_brackets() {
        let marks = graphtec_marks(page(), &GraphtecSpec::default());
        assert_eq!(marks.len(), 4);
    }

    #[test]
    fn graphtec_two_and_three_points() {
        let two = graphtec_marks(
            page(),
            &GraphtecSpec {
                points: GraphtecPoints::Two,
                ..GraphtecSpec::default()
            },
        );
        let three = graphtec_marks(
            page(),
            &GraphtecSpec {
                points: GraphtecPoints::Three,
                ..GraphtecSpec::default()
            },
        );
        assert_eq!(two.len(), 2);
        assert_eq!(three.len(), 3);
    }

    #[test]
    fn graphtec_x_step_adds_intermediates() {
        let spec = GraphtecSpec {
            x_step: 50.0,
            ..GraphtecSpec::default()
        };
        let marks = graphtec_marks(page(), &spec);
        // 277-50=227 mm span / 50 -> 5 divisions -> 4 inner * 2 edges.
        assert_eq!(marks.len(), 4 + 8);
    }

    #[test]
    fn brand_marks_reject_garbage() {
        let bad = Rect::new(f64::NAN, 0.0, 1.0, 1.0);
        assert!(summa_opos_marks(bad, &SummaOposSpec::default()).is_empty());
        assert!(graphtec_marks(bad, &GraphtecSpec::default()).is_empty());
        let tiny = SummaOposSpec {
            marker: 0.0,
            ..SummaOposSpec::default()
        };
        assert!(summa_opos_marks(page(), &tiny).is_empty());
    }
}
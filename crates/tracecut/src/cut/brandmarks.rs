//! Brand-specific registration marks for print and cut: Summa OPOS and
//! Graphtec. Lengths in millimetres, like the rest of the crate.
//!
//! Summa OPOS (official OPOS manual): black filled squares, no outline.
//! One Origin marker below and to the left of all contours; a row of
//! markers along the bottom edge at `x_distance` (lower-left corner to
//! lower-left corner, 30 to 1300 mm, 400 mm recommended) and a row along
//! the left edge at `y_distance` (30 to 1600 mm). Marker side 1.2 to
//! 10 mm (3 mm standard, 2 mm for the OPOS-CAM table, 5 mm marks on the
//! F-series tables with a 10 mm offset). 2 to 54 markers per row. A
//! white margin of 3 to 4 times the marker size must stay clear around
//! every marker. Long jobs can carry extra segment marks between the
//! first and last marker of a row.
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
use tracedraw_core::geometry::{BezPath, Point, Rect};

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
    /// Side of each black square marker.
    pub marker: f64,
    /// Distance along the bottom row, corner to corner.
    pub x_distance: f64,
    /// Distance along the left row, corner to corner.
    pub y_distance: f64,
    /// Clear margin from the page edge to the origin marker.
    pub margin: f64,
    /// Extra markers between the first and last of a row (long jobs).
    pub segments: bool,
    /// Distance of the extra markers.
    pub segment_step: f64,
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
        }
    }
}

impl SummaOposSpec {
    /// The OPOS-CAM table variant: 2 mm markers.
    pub fn cam() -> Self {
        SummaOposSpec {
            marker: 2.0,
            ..SummaOposSpec::default()
        }
    }
    /// The F-series table variant: 5 mm markers, 10 mm offset.
    pub fn table() -> Self {
        SummaOposSpec {
            marker: 5.0,
            margin: 10.0,
            ..SummaOposSpec::default()
        }
    }
}

/// The most markers on one OPOS row (the cutter's limit).
pub const MAX_OPOS_PER_ROW: usize = 54;

/// Summa OPOS registration marks for the page box `area`: the origin
/// marker at the bottom left, a row along the bottom edge and a row
/// along the left edge, all filled squares.
pub fn summa_opos_marks(area: Rect, spec: &SummaOposSpec) -> Vec<BezPath> {
    let mut out = Vec::new();
    if !finite_rect(area) {
        return out;
    }
    let r = area.abs();
    let size = fin(spec.marker, 0.0);
    let dx = fin(spec.x_distance, 0.0);
    let dy = fin(spec.y_distance, 0.0);
    let m = fin(spec.margin, 0.0).max(0.0);
    if size <= 0.0 || (dx <= 0.0 && dy <= 0.0) {
        return out;
    }
    let square = |c: Point| rect_path(Rect::new(c.x, c.y, c.x + size, c.y + size));
    // Origin marker: its lower-left corner sits at the margin point.
    let origin = Point::new(r.x0 + m, r.y0 + m);
    out.push(square(origin));
    // Bottom row along the X axis (the origin already sits at i = 0).
    let span_x = (r.x1 - r.x0 - 2.0 * m).max(0.0);
    if dx > 0.0 {
        let n = ((span_x / dx).floor() as usize).min(MAX_OPOS_PER_ROW - 1);
        for i in 1..=n {
            out.push(square(Point::new(origin.x + i as f64 * dx, origin.y)));
        }
        if spec.segments && spec.segment_step > 0.0 && span_x > 600.0 {
            let extra = ((span_x / fin(spec.segment_step, 0.0)).floor() as usize)
                .min(MAX_OPOS_PER_ROW - 1);
            for i in 1..extra {
                let x = origin.x + span_x * i as f64 / (extra + 1) as f64;
                out.push(square(Point::new(x, origin.y)));
            }
        }
    }
    // Left row along the Y axis (the origin already sits at i = 0).
    let span_y = (r.y1 - r.y0 - 2.0 * m).max(0.0);
    if dy > 0.0 {
        let n = ((span_y / dy).floor() as usize).min(MAX_OPOS_PER_ROW - 1);
        for i in 1..=n {
            out.push(square(Point::new(origin.x, origin.y + i as f64 * dy)));
        }
        if spec.segments && spec.segment_step > 0.0 && span_y > 600.0 {
            let extra = ((span_y / fin(spec.segment_step, 0.0)).floor() as usize)
                .min(MAX_OPOS_PER_ROW - 1);
            for i in 1..extra {
                let y = origin.y + span_y * i as f64 / (extra + 1) as f64;
                out.push(square(Point::new(origin.x, y)));
            }
        }
    }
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
    fn opos_origin_bottom_row_and_left_row() {
        let spec = SummaOposSpec::default();
        // A4 at 400 mm spacing: only the origin fits (rows need 400 mm).
        let marks = summa_opos_marks(page(), &spec);
        assert_eq!(marks.len(), 1);
        // A 1000 x 800 page: origin + 2 along the bottom (980/400) +
        // 1 along the left (780/400).
        let big = Rect::new(0.0, 0.0, 1000.0, 800.0);
        let marks = summa_opos_marks(big, &spec);
        assert_eq!(marks.len(), 4);
    }

    #[test]
    fn opos_respects_the_cutter_row_limit() {
        let spec = SummaOposSpec {
            x_distance: 30.0,
            y_distance: 30.0,
            ..SummaOposSpec::default()
        };
        let marks = summa_opos_marks(page(), &spec);
        // Each row capped at MAX_OPOS_PER_ROW including the origin.
        assert!(marks.len() <= 2 * MAX_OPOS_PER_ROW);
    }

    #[test]
    fn opos_segments_only_on_long_jobs() {
        let base = SummaOposSpec::default();
        let short = summa_opos_marks(page(), &base);
        let long_spec = SummaOposSpec {
            segments: true,
            ..base
        };
        let short_segs = summa_opos_marks(page(), &long_spec);
        assert_eq!(short.len(), short_segs.len());
        let big = Rect::new(0.0, 0.0, 2000.0, 2000.0);
        let plain = summa_opos_marks(big, &base);
        let segs = summa_opos_marks(big, &long_spec);
        assert!(segs.len() > plain.len());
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
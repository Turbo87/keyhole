//! Forward crossings of start and finish lines, and visits of a track to a
//! buffer around them.

use std::collections::HashSet;
use std::ops::RangeInclusive;

use jiff::Timestamp;

use super::flat_estimate::FlatEstimate;
use super::{Fix, Record};
use crate::flat::Point;
use crate::geodesy::{EarthModel, LngLat};

/// A crossing of a start or finish line from behind to in front by the line
/// between two consecutive valid fixes.
#[derive(Debug)]
pub struct LineCrossing<'a> {
    /// The unrounded instant, interpolated linearly in the distance across
    /// the line.
    pub time: Timestamp,
    /// The valid fix behind the line.
    pub fix_before: &'a Record,
    /// The next valid fix, in front of or on the line.
    pub fix_after: &'a Record,
    /// The distance from the reference point along the line at the crossing,
    /// in km, whatever the line's length.
    pub along: f64,
}

/// The forward crossings of the line through `reference_point` perpendicular
/// to `bearing`, in time order. A forward crossing flies over the line in the
/// direction of `bearing`, in degrees.
pub fn line_crossings<'a>(
    records: &'a [Record],
    earth_model: EarthModel,
    reference_point: LngLat,
    bearing: f64,
) -> Vec<LineCrossing<'a>> {
    let line = FlatLine::new(earth_model, reference_point, bearing);
    let valid_fixes = records.iter().filter_map(|record| {
        let fix = record.fix().filter(|fix| fix.valid)?;
        let position = fix.position();
        Some((record, position, line.across(position)))
    });
    let valid_fixes: Vec<_> = valid_fixes.collect();
    let pairs = valid_fixes.array_windows();
    let candidates =
        pairs.filter(|[(_, _, from), (_, _, to)]| *from.start() < 0. && *to.end() >= 0.);
    let offsets = candidates.map(|&[(fix_before, from, _), (fix_after, to, _)]| {
        let from = earth_model.line_offset(reference_point, bearing, from);
        let to = earth_model.line_offset(reference_point, bearing, to);
        (fix_before, from, fix_after, to)
    });
    let crossings = offsets.filter(|(_, from, _, to)| from.across < 0. && to.across >= 0.);
    let crossings = crossings.map(|(fix_before, from, fix_after, to)| {
        let fraction = from.across / (from.across - to.across);
        let gap = fix_after.time.duration_since(fix_before.time);
        let along = from.along + (to.along - from.along) * fraction;
        LineCrossing {
            time: fix_before.time + gap.mul_f64(fraction),
            fix_before,
            fix_after,
            along: along.abs(),
        }
    });
    crossings.collect()
}

/// A stretch of the track within a buffer around a start or finish line: a
/// run of consecutive valid fixes within a distance of the line, without a
/// forward crossing of the line within its half width.
#[derive(Debug)]
pub struct BufferVisit<'a> {
    pub first_fix: &'a Record,
    pub last_fix: &'a Record,
    /// The distance from `last_fix` to the line, in km.
    pub last_fix_distance: f64,
}

/// The visits of a track to the buffer within `distance` of the line through
/// `reference_point` perpendicular to `bearing`, in degrees, that reaches
/// `half_width` to either side, in time order. Distances are in km and only
/// valid fixes count.
///
/// A run of fixes within the distance is no visit when a forward crossing
/// within the half width lies on a track segment from or to one of its fixes,
/// since that crossing is a better start than the run's last fix.
pub fn buffer_visits<'a>(
    records: &'a [Record],
    earth_model: EarthModel,
    reference_point: LngLat,
    bearing: f64,
    half_width: f64,
    distance: f64,
) -> Vec<BufferVisit<'a>> {
    let line = FlatLine::new(earth_model, reference_point, bearing);
    // The distance from a position to the line, or `None` beyond `distance`.
    let distance_within = |position: LngLat| {
        if line.minimum_distance(position, half_width) > distance {
            return None;
        }
        let offset = earth_model.line_offset(reference_point, bearing, position);
        let beyond_end = (offset.along.abs() - half_width).max(0.);
        let line_distance = offset.across.hypot(beyond_end);
        (line_distance <= distance).then_some(line_distance)
    };
    let crossings = line_crossings(records, earth_model, reference_point, bearing);
    let crossings = crossings.iter().filter(|c| c.along <= half_width);
    let crossed: HashSet<usize> = crossings.map(|c| c.fix_before.line).collect();

    let fixes = records.iter().filter_map(|record| {
        let fix = record.fix().filter(|fix| fix.valid)?;
        Some((record, distance_within(fix.position())))
    });
    let fixes: Vec<_> = fixes.collect();
    let mut visits = Vec::new();
    let mut start = 0;
    for run in fixes.chunk_by(|(_, a), (_, b)| a.is_some() == b.is_some()) {
        let end = start + run.len();
        // The segments from and to the run's fixes start at the fix before the
        // run and at each of its fixes.
        let segment_starts = &fixes[start.saturating_sub(1)..end];
        let mut segment_starts = segment_starts.iter().map(|(record, _)| record.line);
        let crossing = segment_starts.any(|line_number| crossed.contains(&line_number));
        let (first_fix, _) = run[0];
        let (last_fix, last_fix_distance) = run[run.len() - 1];
        if let Some(last_fix_distance) = last_fix_distance
            && !crossing
        {
            visits.push(BufferVisit {
                first_fix,
                last_fix,
                last_fix_distance,
            });
        }
        start = end;
    }
    visits
}

/// The start or finish line drawn on a flat map around its reference point.
/// It quickly tells which side of the line a position is on, or that it is
/// too close to the line to tell without the exact geodesic calculation.
struct FlatLine {
    estimate: FlatEstimate,
    /// The unit direction of the bearing, across the line.
    bearing: Point,
}

impl FlatLine {
    fn new(earth_model: EarthModel, reference_point: LngLat, bearing: f64) -> Self {
        let (sin, cos) = bearing.to_radians().sin_cos();
        Self {
            estimate: FlatEstimate::new(earth_model, reference_point),
            bearing: Point::new(sin, cos),
        }
    }

    /// The least that the distance from `position` to the part of the line
    /// within `half_width` of the reference point can be, in km.
    fn minimum_distance(&self, position: LngLat, half_width: f64) -> f64 {
        let position = self.estimate.project(position);
        let across = position.point.dot(self.bearing);
        let along = position.point.cross(self.bearing);
        let beyond_end = (along.abs() - half_width).max(0.);
        across.hypot(beyond_end) - position.margin
    }

    /// The range that the exact `LineOffset::across` of `position` lies in,
    /// in km: negative behind the line, otherwise in front of it.
    fn across(&self, position: LngLat) -> RangeInclusive<f64> {
        let position = self.estimate.project(position);
        let across = position.point.dot(self.bearing);
        across - position.margin..=across + position.margin
    }
}

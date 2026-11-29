//! The racing task stage of flight analysis, from the start line to the
//! finish, built on line crossings and zone visits.

use jiff::Timestamp;

use super::Record;
use super::line_crossings::{BufferVisit, LineCrossing, buffer_visits, line_crossings};
use super::zone_visits::{PlacedZone, ZoneCrossing, ZoneEvent, zone_visits};
use crate::geodesy::{EarthModel, normalize_bearing};
use crate::task::{ObservationZone, Task, TaskKind, TaskPoint};

/// How the racing task stage treats a track that misses the start line or a
/// turnpoint by a little.
#[derive(Debug, Clone, PartialEq)]
pub struct TaskOptions {
    pub start_line_tolerance: StartLineTolerance,
    pub turnpoint_tolerance: TurnpointTolerance,
}

/// How far from the start line a start still counts.
#[derive(Debug, Clone, PartialEq)]
pub struct StartLineTolerance {
    /// In km.
    pub distance: f64,
    pub rule: StartLineToleranceRule,
}

/// Which starts the start line tolerance accepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartLineToleranceRule {
    /// A forward crossing of the line extended by the distance beyond either
    /// end, timed at the crossing (SWO 7.5).
    Lateral,
    /// The last fix of a visit to the buffer within the distance of the line,
    /// timed at that fix (Annex A 7.4.3.3).
    Buffer,
}

/// How far from a turnpoint's zone the track can stay and still reach it.
#[derive(Debug, Clone, PartialEq)]
pub struct TurnpointTolerance {
    /// In km.
    pub distance: f64,
    pub reference: TurnpointToleranceReference,
}

/// What the turnpoint tolerance is measured from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnpointToleranceReference {
    /// The nearest valid fix (Annex A 8.7).
    NearestFix,
    /// The nearest valid fix or track segment between two valid fixes (SWO
    /// 10.5.8).
    NearestFixOrSegment,
}

/// What happened between a track and each task point of a racing task.
#[derive(Debug)]
pub struct TaskEvents<'a> {
    /// The start events in time order.
    pub starts: Vec<StartEvent<'a>>,
    /// The zone visits and the tolerance visits within the turnpoint
    /// tolerance of each turnpoint, in task order and each in time order.
    pub turnpoints: Vec<Vec<ZoneEvent<'a>>>,
    /// The finish events in time order.
    pub finishes: Vec<FinishEvent<'a>>,
}

/// Where a track can start a racing task.
#[derive(Debug)]
pub enum StartEvent<'a> {
    /// A forward crossing of the start line within its half width, or, under
    /// `StartLineToleranceRule::Lateral`, within the tolerance beyond it.
    Crossing(LineCrossing<'a>),
    /// Under `StartLineToleranceRule::Buffer`, a visit to the buffer within
    /// the tolerance of the start line without a crossing.
    BufferVisit(BufferVisit<'a>),
}

impl StartEvent<'_> {
    /// The unrounded instant of the start.
    pub fn time(&self) -> Timestamp {
        match self {
            Self::Crossing(crossing) => crossing.time,
            Self::BufferVisit(visit) => visit.last_fix.time,
        }
    }
}

/// Where a track can finish a racing task.
#[derive(Debug)]
pub enum FinishEvent<'a> {
    /// A forward crossing of the finish line within its half width.
    Crossing(LineCrossing<'a>),
    /// An entry into a finish cylinder or other two-arc zone.
    Entry(ZoneCrossing<'a>),
}

/// Finds the start events, the zone visits and tolerance visits of every
/// turnpoint and the finish events of `records`, which are the scored
/// flight's records up to the flight end.
///
/// # Panics
///
/// If `task` is not a racing task, its start is not a line or a turnpoint is
/// a line.
pub fn task_events<'a>(
    records: &'a [Record],
    task: &Task<f64>,
    options: &TaskOptions,
) -> TaskEvents<'a> {
    let is_racing = matches!(task.kind, TaskKind::Racing);
    assert!(is_racing, "the task must be a racing task");
    let TaskOptions {
        start_line_tolerance,
        turnpoint_tolerance,
    } = options;
    let earth_model = task.earth_model;
    let events_at = |point| turnpoint_events(records, earth_model, point, turnpoint_tolerance);
    TaskEvents {
        starts: start_events(records, earth_model, &task.start, start_line_tolerance),
        turnpoints: task.turnpoints.iter().map(events_at).collect(),
        finishes: finish_events(records, earth_model, &task.finish),
    }
}

fn start_events<'a>(
    records: &'a [Record],
    earth_model: EarthModel,
    start: &TaskPoint<f64>,
    tolerance: &StartLineTolerance,
) -> Vec<StartEvent<'a>> {
    let ObservationZone::Line { length } = start.zone else {
        panic!("the start of a racing task must be a line");
    };
    let (reference_point, bearing) = (start.reference_point, start.direction);
    let half_width = length / 2.;
    let reach = match tolerance.rule {
        StartLineToleranceRule::Lateral => half_width + tolerance.distance,
        StartLineToleranceRule::Buffer => half_width,
    };
    let mut crossings = line_crossings(records, earth_model, reference_point, bearing);
    crossings.retain(|crossing| crossing.along <= reach);
    let mut starts: Vec<_> = crossings.into_iter().map(StartEvent::Crossing).collect();
    if tolerance.rule == StartLineToleranceRule::Buffer {
        let (point, distance) = (reference_point, tolerance.distance);
        let visits = buffer_visits(records, earth_model, point, bearing, half_width, distance);
        starts.extend(visits.into_iter().map(StartEvent::BufferVisit));
        starts.sort_by_key(StartEvent::time);
    }
    starts
}

fn turnpoint_events<'a>(
    records: &'a [Record],
    earth_model: EarthModel,
    turnpoint: &TaskPoint<f64>,
    tolerance: &TurnpointTolerance,
) -> Vec<ZoneEvent<'a>> {
    let ObservationZone::TwoArc { shape, .. } = turnpoint.zone else {
        panic!("a turnpoint of a racing task must not be a line");
    };
    let (reference_point, bearing) = (turnpoint.reference_point, turnpoint.direction);
    let zone = PlacedZone::new(earth_model, reference_point, bearing, shape);
    let mut events = zone_visits(records, &zone, Some(tolerance.distance));
    events.retain(|event| match (event, tolerance.reference) {
        (ZoneEvent::ToleranceVisit(visit), TurnpointToleranceReference::NearestFix) => {
            visit.nearest_fix_distance <= tolerance.distance
        }
        _ => true,
    });
    events
}

fn finish_events<'a>(
    records: &'a [Record],
    earth_model: EarthModel,
    finish: &TaskPoint<f64>,
) -> Vec<FinishEvent<'a>> {
    let (reference_point, bearing) = (finish.reference_point, finish.direction);
    match finish.zone {
        ObservationZone::Line { length } => {
            // The finish points back toward the previous point, so a forward
            // crossing flies the other way.
            let bearing = normalize_bearing(bearing + 180.);
            let mut crossings = line_crossings(records, earth_model, reference_point, bearing);
            crossings.retain(|crossing| crossing.along <= length / 2.);
            crossings.into_iter().map(FinishEvent::Crossing).collect()
        }
        ObservationZone::TwoArc { shape, .. } => {
            let zone = PlacedZone::new(earth_model, reference_point, bearing, shape);
            let events = zone_visits(records, &zone, None);
            let visits = events.iter().filter_map(ZoneEvent::visit);
            let entries = visits.filter_map(|visit| visit.entry);
            entries.map(FinishEvent::Entry).collect()
        }
    }
}

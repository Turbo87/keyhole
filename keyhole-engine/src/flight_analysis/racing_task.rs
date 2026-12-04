//! The racing task stage of flight analysis, from the start line to the
//! finish, built on line crossings and zone visits.

use std::cmp::Reverse;
use std::iter;

use jiff::{Timestamp, Unit};

use super::line_crossings::{BufferVisit, LineCrossing, buffer_visits, line_crossings};
use super::zone_visits::{PlacedZone, ZoneCrossing, ZoneEvent, zone_visits};
use super::{Fix, Record};
use crate::day_scoring::Achievement;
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
    /// The penalty points of a start within the tolerance.
    pub penalty: u32,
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
    /// The penalty points of a turnpoint credited within the tolerance.
    pub penalty: u32,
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

impl FinishEvent<'_> {
    /// The unrounded instant of the finish.
    pub fn time(&self) -> Timestamp {
        match self {
            Self::Crossing(crossing) => crossing.time,
            Self::Entry(entry) => entry.time,
        }
    }
}

/// One way of flying a racing task, from one start event.
#[derive(Debug, Clone, PartialEq)]
pub struct TaskSolution {
    pub start: StartCredit,
    /// The credited turnpoints in task order, up to the first one that is not
    /// credited.
    pub turnpoints: Vec<TurnpointCredit>,
    /// The unrounded instant of the finish, or `None` without a finish.
    pub finish: Option<Timestamp>,
    pub achievement: Achievement,
}

impl TaskSolution {
    /// The penalty points of the start and turnpoints credited within their
    /// tolerances.
    pub fn penalty(&self) -> u32 {
        let start = self.start.breach.iter();
        let reaches = self.turnpoints.iter().map(|turnpoint| &turnpoint.reach);
        let turnpoints = reaches.filter_map(|reach| match reach {
            TurnpointReach::Tolerance(breach) => Some(breach),
            TurnpointReach::Fix | TurnpointReach::SegmentOnly => None,
        });
        start.chain(turnpoints).map(|breach| breach.penalty).sum()
    }

    /// The task distance over the time in km/s, or 0 without a finish.
    fn speed(&self) -> f64 {
        let Achievement { distance, time } = self.achievement;
        time.map_or(0., |time| distance / time.as_secs_f64())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct StartCredit {
    /// The unrounded instant of the start.
    pub time: Timestamp,
    /// How far the start lies outside the start line, or `None` for a
    /// crossing within its half width.
    pub breach: Option<ToleranceBreach>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TurnpointCredit {
    /// The unrounded instant at which the turnpoint is credited.
    pub time: Timestamp,
    pub reach: TurnpointReach,
}

/// How the track reaches a credited turnpoint.
#[derive(Debug, Clone, PartialEq)]
pub enum TurnpointReach {
    /// A valid fix lies in the zone.
    Fix,
    /// Only the track segment between two valid fixes outside the zone
    /// reaches it.
    SegmentOnly,
    /// The track comes within the turnpoint tolerance without reaching it.
    Tolerance(ToleranceBreach),
}

/// A start or turnpoint credited within its tolerance.
#[derive(Debug, Clone, PartialEq)]
pub struct ToleranceBreach {
    /// How far the credited point lies from the start line or the zone, in
    /// km.
    pub distance: f64,
    pub penalty: u32,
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
    assert_racing(task);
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
    let (reference_point, bearing) = (start.reference_point, start.direction);
    let half_width = start_half_width(start);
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
    let zone = placed_turnpoint(earth_model, turnpoint);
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

/// Flies `task` forward from `start`, one of `events.starts`, crediting each
/// turnpoint in order and then the finish.
///
/// A turnpoint is credited at the first zone entry after the previous credit,
/// or at the previous credit when the track is already inside. Without such
/// a visit, it is credited with a penalty at the nearest point of the first
/// tolerance visit after the previous credit. The finish is the first finish
/// event at or after the last turnpoint credit.
///
/// # Panics
///
/// Like `task_events()`.
pub fn task_solution(
    events: &TaskEvents,
    start: &StartEvent,
    task: &Task<f64>,
    options: &TaskOptions,
) -> TaskSolution {
    assert_racing(task);
    let start = start_credit(start, &task.start, &options.start_line_tolerance);
    let mut previous = start.time;
    let mut turnpoints = Vec::new();
    for (turnpoint, turnpoint_events) in iter::zip(&task.turnpoints, &events.turnpoints) {
        let zone = placed_turnpoint(task.earth_model, turnpoint);
        let tolerance = &options.turnpoint_tolerance;
        let Some(credit) = turnpoint_credit(turnpoint_events, &zone, previous, tolerance) else {
            break;
        };
        previous = credit.time;
        turnpoints.push(credit);
    }

    let all_credited = turnpoints.len() == task.turnpoints.len();
    let mut finishes = events.finishes.iter().map(FinishEvent::time);
    let finish = finishes.find(|&time| time >= previous);
    let finish = finish.filter(|_| all_credited);
    let achievement = match finish {
        Some(finish) => {
            let time = round_to_second(finish).duration_since(round_to_second(start.time));
            Achievement {
                distance: task.distance(),
                time: Some(time),
            }
        }
        None => Achievement {
            distance: 0.,
            time: None,
        },
    };
    TaskSolution {
        start,
        turnpoints,
        finish,
        achievement,
    }
}

fn start_credit(
    start: &StartEvent,
    start_point: &TaskPoint<f64>,
    tolerance: &StartLineTolerance,
) -> StartCredit {
    let breach_distance = match start {
        StartEvent::Crossing(crossing) => {
            let beyond_end = crossing.along - start_half_width(start_point);
            Some(beyond_end).filter(|&distance| distance > 0.)
        }
        StartEvent::BufferVisit(visit) => Some(visit.last_fix_distance),
    };
    let breach = breach_distance.map(|distance| ToleranceBreach {
        distance,
        penalty: tolerance.penalty,
    });
    StartCredit {
        time: start.time(),
        breach,
    }
}

fn turnpoint_credit(
    events: &[ZoneEvent],
    zone: &PlacedZone,
    previous: Timestamp,
    tolerance: &TurnpointTolerance,
) -> Option<TurnpointCredit> {
    let visits = events.iter().filter_map(ZoneEvent::visit);
    let mut visits =
        visits.filter(|visit| visit.exit.as_ref().is_none_or(|exit| exit.time >= previous));
    if let Some(visit) = visits.next() {
        let entry = visit.entry.as_ref();
        let time = entry.map_or(previous, |entry| entry.time.max(previous));
        let fix_inside = |record: &Record| {
            let fix = record.fix().expect("an entry ends at a valid fix");
            zone.contains(fix.position())
        };
        let reach = match entry {
            Some(entry) if !fix_inside(entry.fix_after) => TurnpointReach::SegmentOnly,
            _ => TurnpointReach::Fix,
        };
        return Some(TurnpointCredit { time, reach });
    }

    let tolerance_visits = events.iter().filter_map(ZoneEvent::tolerance_visit);
    let mut nearest = tolerance_visits.map(|visit| match tolerance.reference {
        TurnpointToleranceReference::NearestFix => {
            (visit.nearest_fix.time, visit.nearest_fix_distance)
        }
        TurnpointToleranceReference::NearestFixOrSegment => {
            (visit.nearest_segment_time, visit.nearest_segment_distance)
        }
    });
    let (time, distance) = nearest.find(|&(time, _)| time >= previous)?;
    let breach = ToleranceBreach {
        distance,
        penalty: tolerance.penalty,
    };
    Some(TurnpointCredit {
        time,
        reach: TurnpointReach::Tolerance(breach),
    })
}

fn assert_racing(task: &Task<f64>) {
    let is_racing = matches!(task.kind, TaskKind::Racing);
    assert!(is_racing, "the task must be a racing task");
}

fn start_half_width(start: &TaskPoint<f64>) -> f64 {
    let ObservationZone::Line { length } = start.zone else {
        panic!("the start of a racing task must be a line");
    };
    length / 2.
}

fn placed_turnpoint(earth_model: EarthModel, turnpoint: &TaskPoint<f64>) -> PlacedZone {
    let ObservationZone::TwoArc { shape, .. } = turnpoint.zone else {
        panic!("a turnpoint of a racing task must not be a line");
    };
    let (reference_point, bearing) = (turnpoint.reference_point, turnpoint.direction);
    PlacedZone::new(earth_model, reference_point, bearing, shape)
}

/// Rounds an instant to the nearest second, as start and finish times are.
fn round_to_second(time: Timestamp) -> Timestamp {
    time.round(Unit::Second)
        .expect("rounding a timestamp to a second stays in range")
}

/// Picks the solution in use from the solutions of a file's start events, or
/// `None` without one.
///
/// A solution whose start comes after the finish of another solution is never
/// in use (Annex A 7.4.3.6). Of the rest, the solution in use is the one that
/// finishes, then credits the most turnpoints, then has the fewest penalty
/// points, then the highest speed and then the latest start. This order
/// stands in for the most points (SWO 7.3.8, Annex A 7.4.3.6), which depend
/// on the day parameters and cannot be known from one file.
pub fn select_solution(solutions: &[TaskSolution]) -> Option<&TaskSolution> {
    let finishes = solutions.iter().filter_map(|solution| solution.finish);
    let first_finish = finishes.min();
    let before_first_finish =
        |solution: &&TaskSolution| first_finish.is_none_or(|finish| solution.start.time <= finish);
    let rank = |solution: &TaskSolution| {
        let (finished, penalty) = (solution.finish.is_some(), solution.penalty());
        (finished, solution.turnpoints.len(), Reverse(penalty))
    };
    let candidates = solutions.iter().filter(before_first_finish);
    candidates.max_by(|a, b| {
        let by_rank = rank(a).cmp(&rank(b));
        let by_speed = || a.speed().total_cmp(&b.speed());
        let by_start = || a.start.time.cmp(&b.start.time);
        by_rank.then_with(by_speed).then_with(by_start)
    })
}

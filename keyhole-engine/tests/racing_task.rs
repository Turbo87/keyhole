mod support;

use insta::assert_snapshot;
use jiff::{Timestamp, Unit};
use keyhole_engine::flight_analysis::{
    FinishEvent, IgcFile, StartEvent, StartLineTolerance, StartLineToleranceRule, TaskEvents,
    TaskOptions, TaskSolution, ToleranceBreach, TurnpointReach, TurnpointTolerance,
    TurnpointToleranceReference, ZoneCrossing, ZoneEvent, task_events, task_solution,
};
use keyhole_engine::geodesy::EarthModel;
use keyhole_engine::task::{Task, TaskKind};
use support::{cylinder, edpa_task, line, parse, seeyou_task, tocumwal_task};

/// A task due north along the meridian on the FAI sphere, where 0.001' is
/// about 1.85 m both ways: a 2 km start line at 0°N, a 500 m cylinder at
/// 6'N and a 2 km finish line at 12'N.
fn meridian_task() -> Task<f64> {
    let points = [
        (0., 0., line(1.)),
        (0., (0.1f64).to_radians(), cylinder(0.5)),
        (0., (0.2f64).to_radians(), line(1.)),
    ];
    seeyou_task(TaskKind::Racing, &points, EarthModel::FaiSphere)
}

fn options(rule: StartLineToleranceRule, reference: TurnpointToleranceReference) -> TaskOptions {
    TaskOptions {
        start_line_tolerance: StartLineTolerance {
            distance: 0.5,
            penalty: 50,
            rule,
        },
        turnpoint_tolerance: TurnpointTolerance {
            distance: 0.5,
            penalty: 50,
            reference,
        },
    }
}

fn lateral(distance: f64) -> TaskOptions {
    let mut options = options(
        StartLineToleranceRule::Lateral,
        TurnpointToleranceReference::NearestFixOrSegment,
    );
    options.start_line_tolerance.distance = distance;
    options
}

fn buffer() -> TaskOptions {
    options(
        StartLineToleranceRule::Buffer,
        TurnpointToleranceReference::NearestFix,
    )
}

fn events(igc_file: &IgcFile, task: &Task<f64>, options: &TaskOptions) -> String {
    render(&task_events(&igc_file.records, task, options))
}

fn render(events: &TaskEvents) -> String {
    let time = |time: Timestamp| {
        let time = time.round(Unit::Millisecond).unwrap();
        time.strftime("%H:%M:%S%.3f").to_string()
    };
    let fix_time = |time: Timestamp| time.strftime("%H:%M:%S").to_string();
    let mut rows = Vec::new();
    for start in &events.starts {
        rows.push(match start {
            StartEvent::Crossing(crossing) => {
                let along = crossing.along;
                format!(
                    "start crossing      {}  along {along:.3} km",
                    time(crossing.time)
                )
            }
            StartEvent::BufferVisit(visit) => {
                let first = fix_time(visit.first_fix.time);
                let last = fix_time(visit.last_fix.time);
                format!("start buffer visit  {first}-{last}")
            }
        });
    }
    for (index, turnpoint) in events.turnpoints.iter().enumerate() {
        let number = index + 1;
        for event in turnpoint {
            rows.push(match event {
                ZoneEvent::Visit(visit) => {
                    let crossing = |crossing: &Option<ZoneCrossing>| match crossing {
                        Some(crossing) => time(crossing.time),
                        None => "-".to_string(),
                    };
                    let (entry, exit) = (crossing(&visit.entry), crossing(&visit.exit));
                    format!("turnpoint {number} visit            entry {entry}  exit {exit}")
                }
                ZoneEvent::ToleranceVisit(visit) => {
                    let first = fix_time(visit.first_fix.time);
                    let last = fix_time(visit.last_fix.time);
                    format!("turnpoint {number} tolerance visit  {first}-{last}")
                }
            });
        }
    }
    for finish in &events.finishes {
        rows.push(match finish {
            FinishEvent::Crossing(crossing) => {
                let along = crossing.along;
                format!(
                    "finish crossing     {}  along {along:.3} km",
                    time(crossing.time)
                )
            }
            FinishEvent::Entry(entry) => format!("finish entry        {}", time(entry.time)),
        });
    }
    rows.join("\n")
}

/// A track that crosses the start line northwards about 297 m and 705 m
/// beyond its east end, then about 556 m east of its middle.
const START_CROSSINGS: &str = "\
ALXVABC
HFDTE160624
B1000000000100S00000700EA0050000500
B1000100000100N00000700EA0050000500
B1000200000100S00000920EA0050000500
B1000300000100N00000920EA0050000500
B1000400000100S00000300EA0050000500
B1000500000100N00000300EA0050000500
";

#[test]
fn a_lateral_start_line_tolerance_extends_the_line_beyond_its_ends() {
    let igc_file = parse(START_CROSSINGS.as_bytes());
    let task = meridian_task();
    assert_snapshot!(events(&igc_file, &task, &lateral(0.5)), @"
    start crossing      10:00:05.000  along 1.297 km
    start crossing      10:00:45.000  along 0.556 km
    ");
    assert_snapshot!(events(&igc_file, &task, &lateral(1.)), @"
    start crossing      10:00:05.000  along 1.297 km
    start crossing      10:00:25.000  along 1.705 km
    start crossing      10:00:45.000  along 0.556 km
    ");
}

#[test]
fn a_buffer_start_line_tolerance_adds_buffer_visits_without_a_crossing() {
    let igc_file = parse(START_CROSSINGS.as_bytes());
    assert_snapshot!(events(&igc_file, &meridian_task(), &buffer()), @"
    start buffer visit  10:00:00-10:00:10
    start crossing      10:00:45.000  along 0.556 km
    ");
}

/// A track that passes the turnpoint about 241 m north of its cylinder with
/// each fix about 686 m from it, then flies through it between two fixes
/// outside.
const TURNPOINT_PASSES: &str = "\
ALXVABC
HFDTE160624
B1000000006400N00000500WA0050000500
B1000100006400N00000500EA0050000500
B1000200006000N00002000EA0050000500
B1000300006000N00000500WA0050000500
";

#[test]
fn the_turnpoint_tolerance_reference_decides_which_tolerance_visits_count() {
    let igc_file = parse(TURNPOINT_PASSES.as_bytes());
    let task = meridian_task();
    assert_snapshot!(events(&igc_file, &task, &lateral(0.5)), @"
    turnpoint 1 tolerance visit  10:00:00-10:00:10
    turnpoint 1 visit            entry 10:00:26.921  exit 10:00:29.079
    ");
    assert_snapshot!(events(&igc_file, &task, &buffer()), @"turnpoint 1 visit            entry 10:00:26.921  exit 10:00:29.079");
}

/// A track that crosses the finish line northwards about 297 m beyond its
/// east end, then about 556 m east of its middle.
const FINISH_CROSSINGS: &str = "\
ALXVABC
HFDTE160624
B1000000011900N00000700EA0050000500
B1000100012100N00000700EA0050000500
B1000200011900N00000300EA0050000500
B1000300012100N00000300EA0050000500
";

#[test]
fn a_finish_line_crossing_counts_only_within_the_half_width() {
    let igc_file = parse(FINISH_CROSSINGS.as_bytes());
    assert_snapshot!(events(&igc_file, &meridian_task(), &lateral(0.5)), @"finish crossing     10:00:25.000  along 0.556 km");
}

#[test]
fn start_line_crossings_and_finish_cylinder_entries_of_soaringspot_flights() {
    let start = parse(include_bytes!("fixtures/start-line-2s-logger.igc"));
    let finish = parse(include_bytes!("fixtures/finish-cylinder-2s-logger.igc"));
    let task = edpa_task();
    assert_snapshot!(events(&start, &task, &lateral(0.5)), @"start crossing      11:13:29.208  along 4.291 km");
    assert_snapshot!(events(&finish, &task, &lateral(0.5)), @"finish entry        13:48:27.089");

    let start = parse(include_bytes!("fixtures/start-line-4s-logger.igc"));
    let finish = parse(include_bytes!("fixtures/finish-cylinder-4s-logger.igc"));
    let task = tocumwal_task();
    assert_snapshot!(events(&start, &task, &lateral(0.5)), @"start crossing      03:13:39.057  along 0.124 km");
    assert_snapshot!(events(&finish, &task, &lateral(0.5)), @"finish entry        06:52:04.993");
}

#[test]
#[should_panic(expected = "the task must be a racing task")]
fn panics_on_an_assigned_area_task() {
    let mut task = meridian_task();
    task.kind = TaskKind::AssignedArea {
        minimum_task_time: jiff::SignedDuration::from_hours(3),
    };
    task_events(&[], &task, &lateral(0.5));
}

#[test]
#[should_panic(expected = "the start of a racing task must be a line")]
fn panics_on_a_start_that_is_not_a_line() {
    let mut task = meridian_task();
    task.start.zone = cylinder(5.);
    task_events(&[], &task, &lateral(0.5));
}

/// A task due north along the meridian on the FAI sphere: a 2 km start line
/// at 0°N, 500 m cylinders at 6'N and 12'N and a 2 km finish line at 18'N,
/// which makes it about 33.358 km long.
fn two_turnpoint_task() -> Task<f64> {
    let minutes = |minutes: f64| (minutes / 60.).to_radians();
    let points = [
        (0., 0., line(1.)),
        (0., minutes(6.), cylinder(0.5)),
        (0., minutes(12.), cylinder(0.5)),
        (0., minutes(18.), line(1.)),
    ];
    seeyou_task(TaskKind::Racing, &points, EarthModel::FaiSphere)
}

/// The solution of every start event, in time order.
fn solutions(igc_file: &IgcFile, task: &Task<f64>, options: &TaskOptions) -> String {
    let events = task_events(&igc_file.records, task, options);
    render_solutions(&events, task, options)
}

fn render_solutions(events: &TaskEvents, task: &Task<f64>, options: &TaskOptions) -> String {
    let solutions = events.starts.iter().map(|start| {
        let solution = task_solution(events, start, task, options);
        render_solution(&solution)
    });
    solutions.collect::<Vec<_>>().join("\n\n")
}

fn render_solution(solution: &TaskSolution) -> String {
    let time = |time: Timestamp| {
        let time = time.round(Unit::Millisecond).unwrap();
        time.strftime("%H:%M:%S%.3f").to_string()
    };
    let breach = |breach: &ToleranceBreach| {
        let ToleranceBreach { distance, penalty } = breach;
        format!("  {distance:.3} km within tolerance, {penalty} points")
    };
    let start = &solution.start;
    let start_breach = start.breach.as_ref().map(breach).unwrap_or_default();
    let mut rows = vec![format!("start        {}{start_breach}", time(start.time))];
    for turnpoint in &solution.turnpoints {
        let reach = match &turnpoint.reach {
            TurnpointReach::Fix => String::new(),
            TurnpointReach::SegmentOnly => "  segment only".to_string(),
            TurnpointReach::Tolerance(tolerance) => breach(tolerance),
        };
        rows.push(format!("turnpoint    {}{reach}", time(turnpoint.time)));
    }
    if let Some(finish) = solution.finish {
        rows.push(format!("finish       {}", time(finish)));
    }
    let distance = solution.achievement.distance;
    rows.push(match solution.achievement.time {
        Some(time) => format!("achievement  {distance:.3} km in {} s", time.as_secs()),
        None => format!("achievement  {distance:.3} km"),
    });
    rows.join("\n")
}

/// A track along the meridian that crosses the start line, enters the first
/// cylinder at a fix, flies through the second between two fixes outside it
/// and crosses the finish line.
const IN_ORDER: &str = "\
ALXVABC
HFDTE160624
B1000000000100S00000000EA0050000500
B1000100000100N00000000EA0050000500
B1010000005000N00000000EA0050000500
B1010100005900N00000000EA0050000500
B1020000011500N00000000EA0050000500
B1020100012500N00000000EA0050000500
B1030000017900N00000000EA0050000500
B1030100018100N00000000EA0050000500
";

#[test]
fn credits_each_turnpoint_at_its_interpolated_entry() {
    let igc_file = parse(IN_ORDER.as_bytes());
    assert_snapshot!(solutions(&igc_file, &two_turnpoint_task(), &lateral(0.5)), @"
    start        10:00:05.000
    turnpoint    10:10:08.113
    turnpoint    10:20:02.302  segment only
    finish       10:30:05.000
    achievement  33.358 km in 1800 s
    ");
}

/// A track that passes the first cylinder about 1.85 km to the east, visits
/// the second, returns to the first from the north, visits the second again
/// and crosses the finish line.
const OUT_OF_ORDER: &str = "\
ALXVABC
HFDTE160624
B1000000000100S00000000EA0050000500
B1000100000100N00000000EA0050000500
B1010000006000N00001000EA0050000500
B1020000011000N00000000EA0050000500
B1020100011900N00000000EA0050000500
B1030000006500N00000000EA0050000500
B1030100006100N00000000EA0050000500
B1040000011000N00000000EA0050000500
B1040100011900N00000000EA0050000500
B1050000017900N00000000EA0050000500
B1050100018100N00000000EA0050000500
";

#[test]
fn credits_a_turnpoint_only_after_the_previous_one() {
    let igc_file = parse(OUT_OF_ORDER.as_bytes());
    assert_snapshot!(solutions(&igc_file, &two_turnpoint_task(), &lateral(0.5)), @"
    start        10:00:05.000
    turnpoint    10:30:05.755
    turnpoint    10:40:08.113
    finish       10:50:05.000
    achievement  33.358 km in 3000 s
    ");
}

/// A track whose nearest fix misses the first cylinder by about 401 m and
/// the second by about 601 m, before it crosses the finish line.
const TOLERANCE_MISSES: &str = "\
ALXVABC
HFDTE160624
B1000000000100S00000000EA0050000500
B1000100000100N00000000EA0050000500
B1010000006000N00000486EA0050000500
B1020000012000N00000594EA0050000500
B1030000017900N00000000EA0050000500
B1030100018100N00000000EA0050000500
";

#[test]
fn credits_a_turnpoint_missed_within_the_turnpoint_tolerance_with_a_penalty() {
    let igc_file = parse(TOLERANCE_MISSES.as_bytes());
    let task = two_turnpoint_task();
    // The segment to the nearest fix comes about 3 m closer than the fix.
    assert_snapshot!(solutions(&igc_file, &task, &lateral(0.5)), @"
    start        10:00:05.000
    turnpoint    10:09:56.024  0.398 km within tolerance, 50 points
    achievement  0.000 km
    ");
    assert_snapshot!(solutions(&igc_file, &task, &buffer()), @"
    start        10:00:05.000
    turnpoint    10:10:00.000  0.401 km within tolerance, 50 points
    achievement  0.000 km
    ");
}

/// A track that passes the first cylinder about 241 m to the north between
/// two fixes about 687 m from it, then visits the second and crosses the
/// finish line.
const SEGMENT_WITHIN_TOLERANCE: &str = "\
ALXVABC
HFDTE160624
B1000000000100S00000000EA0050000500
B1000100000100N00000000EA0050000500
B1010000006400N00000500WA0050000500
B1010100006400N00000500EA0050000500
B1020000011000N00000000EA0050000500
B1020100011900N00000000EA0050000500
B1030000017900N00000000EA0050000500
B1030100018100N00000000EA0050000500
";

#[test]
fn only_the_nearest_fix_or_segment_reference_credits_a_segment_within_the_tolerance() {
    let igc_file = parse(SEGMENT_WITHIN_TOLERANCE.as_bytes());
    let task = two_turnpoint_task();
    assert_snapshot!(solutions(&igc_file, &task, &lateral(0.5)), @"
    start        10:00:05.000
    turnpoint    10:10:05.000  0.241 km within tolerance, 50 points
    turnpoint    10:20:08.113
    finish       10:30:05.000
    achievement  33.358 km in 1800 s
    ");
    assert_snapshot!(solutions(&igc_file, &task, &buffer()), @"
    start        10:00:05.000
    achievement  0.000 km
    ");
}

/// A track that misses the first cylinder by about 401 m, then turns back
/// and enters it before it visits the second and crosses the finish line.
const TOLERANCE_MISS_THEN_VISIT: &str = "\
ALXVABC
HFDTE160624
B1000000000100S00000000EA0050000500
B1000100000100N00000000EA0050000500
B1010000006000N00000486EA0050000500
B1020000005000N00000000EA0050000500
B1020100005900N00000000EA0050000500
B1030000011000N00000000EA0050000500
B1030100011900N00000000EA0050000500
B1040000017900N00000000EA0050000500
B1040100018100N00000000EA0050000500
";

#[test]
fn a_later_visit_is_credited_instead_of_an_earlier_tolerance_visit() {
    let igc_file = parse(TOLERANCE_MISS_THEN_VISIT.as_bytes());
    assert_snapshot!(solutions(&igc_file, &two_turnpoint_task(), &lateral(0.5)), @"
    start        10:00:05.000
    turnpoint    10:20:08.113
    turnpoint    10:30:08.113
    finish       10:40:05.000
    achievement  33.358 km in 2400 s
    ");
}

/// A track that enters a 1 km cylinder at 5.7'N before it reaches the 500 m
/// cylinder at 6'N that comes first in the task, so it is already inside
/// the second turnpoint when it reaches the first.
const INSIDE_THE_NEXT_TURNPOINT: &str = "\
ALXVABC
HFDTE160624
B1000000000100S00000000EA0050000500
B1000100000100N00000000EA0050000500
B1010000005000N00000000EA0050000500
B1010100005900N00000000EA0050000500
B1020000017900N00000000EA0050000500
B1020100018100N00000000EA0050000500
";

#[test]
fn credits_a_turnpoint_at_the_previous_credit_when_already_inside() {
    let minutes = |minutes: f64| (minutes / 60.).to_radians();
    let points = [
        (0., 0., line(1.)),
        (0., minutes(6.), cylinder(0.5)),
        (0., minutes(5.7), cylinder(1.)),
        (0., minutes(18.), line(1.)),
    ];
    let task = seeyou_task(TaskKind::Racing, &points, EarthModel::FaiSphere);
    let igc_file = parse(INSIDE_THE_NEXT_TURNPOINT.as_bytes());
    assert_snapshot!(solutions(&igc_file, &task, &lateral(0.5)), @"
    start        10:00:05.000
    turnpoint    10:10:08.113
    turnpoint    10:10:08.113
    finish       10:20:05.000
    achievement  34.470 km in 1200 s
    ");
}

#[test]
fn a_start_within_the_start_line_tolerance_carries_a_breach() {
    let igc_file = parse(START_CROSSINGS.as_bytes());
    let task = meridian_task();
    assert_snapshot!(solutions(&igc_file, &task, &lateral(0.5)), @"
    start        10:00:05.000  0.297 km within tolerance, 50 points
    achievement  0.000 km

    start        10:00:45.000
    achievement  0.000 km
    ");
    assert_snapshot!(solutions(&igc_file, &task, &buffer()), @"
    start        10:00:10.000  0.350 km within tolerance, 50 points
    achievement  0.000 km

    start        10:00:45.000
    achievement  0.000 km
    ");
}

/// The solution of a task without turnpoints from a start file and a finish
/// file.
fn start_to_finish(start: &IgcFile, finish: &IgcFile, mut task: Task<f64>) -> String {
    task.turnpoints.clear();
    let options = lateral(0.5);
    let events = TaskEvents {
        starts: task_events(&start.records, &task, &options).starts,
        turnpoints: Vec::new(),
        finishes: task_events(&finish.records, &task, &options).finishes,
    };
    render_solutions(&events, &task, &options)
}

#[test]
fn rounds_the_start_and_finish_to_the_nearest_second() {
    let start = parse(include_bytes!("fixtures/start-line-2s-logger.igc"));
    let finish = parse(include_bytes!("fixtures/finish-cylinder-2s-logger.igc"));
    assert_snapshot!(start_to_finish(&start, &finish, edpa_task()), @"
    start        11:13:29.208
    finish       13:48:27.089
    achievement  10.928 km in 9298 s
    ");

    let start = parse(include_bytes!("fixtures/start-line-4s-logger.igc"));
    let finish = parse(include_bytes!("fixtures/finish-cylinder-4s-logger.igc"));
    // The start and the finish share a reference point, so the task without
    // its turnpoints has no distance.
    assert_snapshot!(start_to_finish(&start, &finish, tocumwal_task()), @"
    start        03:13:39.057
    finish       06:52:04.993
    achievement  0.000 km in 13106 s
    ");
}

mod support;

use insta::assert_snapshot;
use jiff::{Timestamp, Unit};
use keyhole_engine::flight_analysis::{
    FinishEvent, IgcFile, StartEvent, StartLineTolerance, StartLineToleranceRule, TaskEvents,
    TaskOptions, TurnpointTolerance, TurnpointToleranceReference, ZoneCrossing, ZoneEvent,
    task_events,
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
            rule,
        },
        turnpoint_tolerance: TurnpointTolerance {
            distance: 0.5,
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

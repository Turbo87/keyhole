//! The steps of the flight analysis of one IGC file, which the platform
//! calls in order: parsing it leniently and analysing its dated records.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use bytes::Bytes;
use igcfile::{ARecord, BRecord, ERecord, HRecord, HValue, LineError, Policy, Reader};
use jiff::civil::Date;
use jiff::{SignedDuration, Timestamp};

use crate::geodesy::LngLat;

mod flat_estimate;
mod flight_detection;
mod line_crossings;
mod racing_task;
mod zone_visits;

pub use line_crossings::{BufferVisit, LineCrossing, buffer_visits, line_crossings};
pub use racing_task::{
    FinishEvent, StartCredit, StartEvent, StartLineTolerance, StartLineToleranceRule, TaskEvents,
    TaskOptions, TaskSolution, ToleranceBreach, TurnpointCredit, TurnpointReach,
    TurnpointTolerance, TurnpointToleranceReference, select_solution, task_events, task_solution,
};
pub use zone_visits::{
    PlacedZone, ToleranceVisit, ZoneCrossing, ZoneEvent, ZoneVisit, zone_visits,
};

/// One recording of a logger.
#[derive(Debug)]
pub struct IgcFile {
    /// The first `A` record, which identifies the logger.
    pub logger: ARecord,
    /// The recorded date, from the first `DTE` header that the reader
    /// accepted.
    pub date: Date,
    /// The `B` and `E` records, ordered by time and line number.
    pub records: Vec<Record>,
}

/// An IGC file with the lines and fixes that reading it left out.
#[derive(Debug)]
pub struct Parsed {
    pub igc_file: IgcFile,
    /// The lines that the IGC reader rejected, in file order.
    pub line_errors: Vec<LineError>,
    /// The 1-based line numbers of the fixes that were dropped because they
    /// are not later than the fix kept before them.
    pub out_of_order_fixes: Vec<usize>,
}

/// Why a file is not an IGC file that the analysis can read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ParseError {
    #[error("no line of the file is an IGC record")]
    NotIgc,
    #[error("the A record is missing or unreadable")]
    MissingLoggerId,
    #[error("the HFDTE header is missing or does not hold a valid date")]
    MissingRecordedDate,
    #[error("a record lies outside the supported range of points in time")]
    TimeOutOfRange,
}

/// Why a date override cannot move an IGC file to the chosen date.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the date override moves a record outside the supported range of points in time")]
pub struct DateOverrideOutOfRange;

/// One `B` or `E` record.
#[derive(Debug)]
pub struct Record {
    /// The 1-based line number in the file.
    pub line: usize,
    /// The point in time of the record, including the fraction of a second
    /// of a fix's `TDS` extension.
    pub time: Timestamp,
    pub kind: RecordKind,
}

#[derive(Debug)]
pub enum RecordKind {
    /// A `B` record.
    Fix(BRecord),
    /// An `E` record, such as a pilot event marker.
    Event(ERecord),
}

impl Record {
    pub fn fix(&self) -> Option<&BRecord> {
        match &self.kind {
            RecordKind::Fix(fix) => Some(fix),
            RecordKind::Event(_) => None,
        }
    }

    fn is_valid_fix(&self) -> bool {
        self.fix().is_some_and(|fix| fix.valid)
    }
}

/// The position and altitudes of a `B` record, as the analysis reads them.
pub trait Fix {
    /// The position, including the digits of the `LAD` and `LOD` extensions.
    fn position(&self) -> LngLat;

    /// The altitude from the given source, in m.
    fn altitude(&self, source: AltitudeSource) -> i32;
}

impl Fix for BRecord {
    fn position(&self) -> LngLat {
        LngLat {
            longitude: self.lon(),
            latitude: self.lat(),
        }
    }

    fn altitude(&self, source: AltitudeSource) -> i32 {
        match source {
            AltitudeSource::Pressure => self.pressure_altitude.into(),
            AltitudeSource::Gnss => self.gnss_altitude.into(),
        }
    }
}

/// The recorded altitude of a fix, pressure or GNSS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AltitudeSource {
    Pressure,
    Gnss,
}

/// The part of an IGC file from a take-off to the following landing.
#[derive(Debug)]
pub struct Flight {
    /// The first fix of the take-off roll, or the first valid fix when the
    /// recording starts in the take-off run.
    pub start: FlightBound,
    /// The fix from which the roll-out stays slow, or the last valid fix when
    /// the recording ends in flight.
    pub end: FlightBound,
}

/// Where a flight starts or stops.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlightBound {
    /// The time of a detected take-off or landing.
    Detected(Timestamp),
    /// The time of the first or last valid fix, which the glider reaches in
    /// flight.
    Airborne(Timestamp),
}

impl FlightBound {
    /// The time of the take-off, landing or valid fix.
    pub fn time(self) -> Timestamp {
        match self {
            Self::Detected(time) | Self::Airborne(time) => time,
        }
    }
}

/// The altitude before a take-off that the flight's altitudes are measured
/// from, with the window of fixes that gives it.
#[derive(Debug)]
pub struct ReferenceAltitude {
    /// In m, the median altitude of the window's valid fixes, in the file's
    /// altitude source.
    pub altitude: i32,
    /// The time of the first fix of the window.
    pub start: Timestamp,
    /// The time of the last fix of the window.
    pub end: Timestamp,
}

impl IgcFile {
    /// Parses an IGC file leniently and dates its `B` and `E` records. Each
    /// fix that is not later than the fix kept before it, in file order, is
    /// dropped, and the records are then ordered by time and line number.
    pub fn parse(contents: Bytes) -> Result<Parsed, ParseError> {
        let mut logger = None;
        let mut date = None;
        let mut records = Vec::new();
        let mut line_errors = Vec::new();
        let mut has_igc_records = false;

        for line in Reader::new(contents, Policy::lenient()) {
            let line = match line {
                Ok(line) => line,
                Err(error) => {
                    line_errors.push(error);
                    continue;
                }
            };
            has_igc_records = true;
            let kind = match line.record {
                igcfile::Record::A(record) => {
                    logger.get_or_insert(record);
                    continue;
                }
                igcfile::Record::H(HRecord {
                    value: HValue::FlightDate(flight_date),
                    ..
                }) => {
                    date.get_or_insert(Date::from(flight_date.date));
                    continue;
                }
                igcfile::Record::B(fix) => RecordKind::Fix(fix),
                igcfile::Record::E(event) => RecordKind::Event(event),
                _ => continue,
            };
            let timestamp = line.timestamp.expect("the reader dates B and E records");
            let time = Timestamp::try_from(timestamp).map_err(|_| ParseError::TimeOutOfRange)?;
            records.push(Record {
                line: line.number,
                time,
                kind,
            });
        }

        if !has_igc_records {
            return Err(ParseError::NotIgc);
        }
        let logger = logger.ok_or(ParseError::MissingLoggerId)?;
        let date = date.ok_or(ParseError::MissingRecordedDate)?;
        let out_of_order_fixes = drop_out_of_order_fixes(&mut records);
        records.sort_unstable_by_key(|record| (record.time, record.line));
        let igc_file = IgcFile {
            logger,
            date,
            records,
        };
        Ok(Parsed {
            igc_file,
            line_errors,
            out_of_order_fixes,
        })
    }

    /// Moves the recorded date and every record by whole days, for a date
    /// override that a scorer sets.
    pub fn shift_days(mut self, days: i32) -> Result<IgcFile, DateOverrideOutOfRange> {
        let shift = SignedDuration::from_hours(i64::from(days) * 24);
        self.date = self
            .date
            .checked_add(shift)
            .map_err(|_| DateOverrideOutOfRange)?;
        for record in &mut self.records {
            record.time = record
                .time
                .checked_add(shift)
                .map_err(|_| DateOverrideOutOfRange)?;
        }
        Ok(self)
    }

    /// Which recorded altitude the flights are detected with, GNSS when every
    /// fix records a pressure altitude of zero. Zero on only some fixes is a
    /// real pressure altitude near sea level.
    pub fn altitude_source(&self) -> AltitudeSource {
        let mut fixes = self.records.iter().filter_map(Record::fix);
        if fixes.all(|fix| fix.pressure_altitude == 0) {
            AltitudeSource::Gnss
        } else {
            AltitudeSource::Pressure
        }
    }

    /// The flights in the recording, in time order.
    pub fn flights(&self) -> Vec<Flight> {
        flight_detection::detect_flights(&self.records, self.altitude_source())
    }

    /// The take-off reference altitude of a detected take-off or one that a
    /// scorer sets, or `None` without a still period or a fix below the still
    /// speed before it.
    pub fn reference_altitude(&self, take_off: Timestamp) -> Option<ReferenceAltitude> {
        flight_detection::reference_altitude(&self.records, self.altitude_source(), take_off)
    }

    /// The records from `start` to `end`, including both ends.
    pub fn records_between(&self, start: Timestamp, end: Timestamp) -> &[Record] {
        let start = self.records.partition_point(|record| record.time < start);
        let end = self.records.partition_point(|record| record.time <= end);
        self.records.get(start..end).unwrap_or_default()
    }
}

/// The stretch between two consecutive valid fixes.
#[derive(Debug)]
pub struct FixGap {
    /// The time of the valid fix before the gap.
    pub start: Timestamp,
    /// The time of the valid fix after the gap.
    pub end: Timestamp,
}

/// The interval that the logger records fixes at, as the most common
/// interval between consecutive fixes, valid or not, and the shorter of
/// equally common ones. `None` with fewer than two fixes.
pub fn recording_interval(records: &[Record]) -> Option<SignedDuration> {
    let fixes = records.iter().filter(|record| record.fix().is_some());
    let times = fixes.map(|record| record.time).collect::<Vec<_>>();
    let mut counts = BTreeMap::<_, usize>::new();
    for pair in times.windows(2) {
        *counts.entry(pair[1].duration_since(pair[0])).or_default() += 1;
    }
    let most_common = counts
        .into_iter()
        .min_by_key(|&(interval, count)| (Reverse(count), interval));
    most_common.map(|(interval, _)| interval)
}

/// The gaps between consecutive valid fixes that last at least `minimum`,
/// in time order.
pub fn fix_gaps(records: &[Record], minimum: SignedDuration) -> Vec<FixGap> {
    let valid_fixes = records.iter().filter(|record| record.is_valid_fix());
    let times = valid_fixes.map(|record| record.time).collect::<Vec<_>>();
    let gaps = times.windows(2).map(|pair| FixGap {
        start: pair[0],
        end: pair[1],
    });
    let gaps = gaps.filter(|gap| gap.end.duration_since(gap.start) >= minimum);
    gaps.collect()
}

/// The flight that is scored unless a scorer sets its take-off or landing:
/// the longest of the given flights, and the first of equally long ones in
/// the given order.
pub fn choose_default_flight(flights: &[Flight]) -> Option<&Flight> {
    let duration = |flight: &Flight| flight.end.time().duration_since(flight.start.time());
    flights
        .iter()
        .min_by_key(|flight| Reverse(duration(flight)))
}

/// Drops each fix that is not later than the last fix kept before it, in
/// file order, and returns the line numbers of the dropped fixes.
fn drop_out_of_order_fixes(records: &mut Vec<Record>) -> Vec<usize> {
    let mut latest_fix = None;
    let mut dropped = Vec::new();
    records.retain(|record| {
        if record.fix().is_none() {
            return true;
        }
        if latest_fix.is_some_and(|latest| record.time <= latest) {
            dropped.push(record.line);
            return false;
        }
        latest_fix = Some(record.time);
        true
    });
    dropped
}

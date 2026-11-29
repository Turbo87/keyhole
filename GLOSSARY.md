# Keyhole

Keyhole is a hosted scoring system for centralised gliding competitions. Users set up their competitions, collect flights and publish daily and overall results.

## Language

### Platform

**Staff**:
The people running the Keyhole platform, with access to every competition.
_Avoid_: Keyhole team, operator, admin, owner, host

**User**:
A person with a Keyhole login, who joined through an invitation from staff or another user.
_Avoid_: Account, member

**Invitation**:
An email offer to a person without a login to join Keyhole, optionally as an admin or scorer of a competition. It records the inviting user and counts toward their invitation limit.
_Avoid_: Referral, signup link

**Competition invitation**:
An email offer to an existing user to join a competition as an admin or scorer, which the user can accept or ignore. It never counts toward the inviting user's invitation limit.
_Avoid_: Membership request, team invite

**Blocked user**:
A user whom staff have barred from logging in.
_Avoid_: Banned, suspended user

### Competitions

**Competition**:
A gliding contest run on Keyhole with its own classes, days and results.
_Avoid_: Contest, event

**Competition date**:
A calendar date on which a competition runs. A competition's dates are usually one continuous range but can leave dates out, such as the weekdays of a competition flown only at weekends.
_Avoid_: Competition day (for the date itself), event date

**Competition time zone**:
The IANA time zone a competition runs in, such as Europe/Berlin. The start opening and closing times and the scoring end time are local times in it, and it decides each IGC file's flight date.
_Avoid_: Local time zone, UTC offset

**Archived competition**:
A finished competition whose scoring work has been removed from Keyhole, leaving only its published results, which can no longer change.
_Avoid_: Closed, deleted, completed competition

**Blocked competition**:
A competition that staff have taken down, so that it looks like it does not exist to everyone except staff.
_Avoid_: Suspended, frozen, hidden competition

**Admin**:
A user who manages a competition's identity, its members and its lifecycle, and can do everything a scorer can. The interface lists a competition's admins and scorers with their pending invitations on a tab labelled Team, which names no role of its own.
_Avoid_: Owner, competition director

**Scorer**:
A user who sets up, scores and publishes a competition.
_Avoid_: Scorekeeper, operator

**Organiser terms**:
The conditions under which a competition's organiser uses Keyhole, including how the organiser and Keyhole share responsibility for pilot data, accepted on the organiser's behalf when the competition is created.
_Avoid_: Terms of service, ToS, AGB

**Class day**:
One class's part of a competition day, with its own task, status and published results.
_Avoid_: Day (when the class matters), task day

**Practice day**:
A class day that is flown and scored but doesn't count toward overall results.
_Avoid_: Training day

**Day status**:
The stage a scorer has set for a class day on its way to final results: unplanned, task published, preliminary, unofficial, final or cancelled. The public sees the day status of the last publish.
_Avoid_: Result status, day state

**Cancelled day**:
A class day the scorer has called off, with or without a task. It keeps its day number and does not count toward overall results.
_Avoid_: Neutralised day, invalid day

**Day number**:
A class day's position within its class, counting every date of the competition in order, with practice days numbered separately.
_Avoid_: Task number

### Classes

**Class**:
A group of competitors in a competition that fly the same tasks and are ranked against each other, either one of the rule set's classes or a local class such as "Hasen".
_Avoid_: Category, group

**Class template**:
One of the rule set's classes, such as Club or Standard, picked when a class is set up so that its rule values and handicap list are filled in from it.
_Avoid_: Rule set class, class type

**Handicapped class**:
A class whose competitors' speeds and distances are divided by their handicaps before scoring.
_Avoid_: Index class

**Handicap**:
The number a competitor's speed or distance is divided by to even out differences between glider types, written on the class's scale of 1.000 or 100.
_Avoid_: Index, factor, Hcap

**Handicap list**:
A published edition of handicaps per glider type, such as the DAeC Indexliste 2026 or the IGC Club Class list, used to fill in competitors' handicaps.
_Avoid_: Index list (except in the DAeC list's own name)

### Competitors

**Competitor**:
One glider's entry in one class of a competition, with its competition ID, glider and crew.
_Avoid_: Pilot (when the entry is meant), participant, entrant

**Crew**:
The one or more people who fly a competitor's glider during the competition.
_Avoid_: Team (unless it is the display name), pilots

**Hors concours**:
A competitor who is scored and shown but does not rank and does not affect other competitors' points.
_Avoid_: Guest, HC (in prose), non-competing

**Deleted competitor**:
A competitor a scorer has removed from the entries, who gets no results or uploads any more but stays in published results until each affected class day is published again.
_Avoid_: Withdrawn competitor, removed competitor

**Logger**:
A flight recorder identified by its manufacturer and serial that produces IGC files, linked to at most one competitor on any date.
_Avoid_: Flight recorder, FR, recorder

**Primary logger**:
The logger a competitor declares as their main logger from a given date. The rule sets prefer its file for scoring and accept PEVs only from it.
_Avoid_: Main logger, first logger

**Engine run**:
A stretch of a flight where a logger's ENL, MOP or current channel stays at or above its threshold for at least the minimum duration, both set per logger. An engine run after the start suggests a flight end at its first fix above the threshold, which a scorer accepts as an override.
_Avoid_: Motor run, engine use, MoP run

**Self-launch**:
An engine run already in progress at take-off, from which the glider climbs to its release.
_Avoid_: Self-start, engine launch

**Engine test**:
An engine run that starts within the rule set's test window after an aerotow release, to show that the logger records engine use.
_Avoid_: MoP test, engine check, Motorlaufnachweis

**In-flight restart**:
An engine run before the start that is neither a self-launch nor an engine test, such as a relaunch over the airfield instead of landing.
_Avoid_: Relaunch, restart, Wiederstart

### Scoring rules

**Rule set**:
A published body of competition rules that defines how flights are scored, such as the DAeC SWO or the IGC Sporting Code Annex A.
_Avoid_: Scoring script, ruleset formula

**Rule set edition**:
One dated version of a rule set, such as the DAeC SWO 2026 or the IGC Sporting Code Annex A 2025a, that a class is scored under.
_Avoid_: Rule set version, rules year

**Local procedures**:
Competition-specific adjustments to the rule set's parameters, such as a minimum scoring distance of 50 km instead of 100 km.
_Avoid_: Custom rules

**Rule overrides**:
A class's or class day's changes to the parameters of its rule set edition, such as the earth model or a minimum scoring distance of 50 km instead of 100 km. They are how Keyhole records a competition's local procedures.
_Avoid_: Custom rules, parameter overrides

**Earth model**:
The shape of the Earth that distances and observation zones are calculated on, either the WGS84 ellipsoid or the FAI Sphere with a radius of 6371 km.
_Avoid_: Datum, geoid, earth radius

### Tasks

**Task**:
The course a class flies on a class day: an ordered list of task points from start to finish, each with an observation zone. A class day has at most one published task, which keeps the letter of the candidate it was published from.
_Avoid_: Route, course

**Task candidate**:
A task prepared for a class day, with its own task sheet, which the scorer can letter for the briefing, such as A, B or C, and publish as the class day's task. Candidates that are never published stay private.
_Avoid_: Alternative task, task variant

**Task sheet**:
The printed sheet for one task candidate that pilots get at briefing, with the task, launch and start settings, limits, airspace, QNH, notes, map, task QR code and upload password.
_Avoid_: Task briefing sheet, Aufgabenblatt (in prose)

**Upload password**:
The password pilots enter to upload their flights to a competition. It is generated when the competition is created, a scorer can change it at any time, and every task sheet prints it.
_Avoid_: Daily password, upload code

**Standing notes**:
A competition's free text printed on every task sheet, such as frequencies, emergency phone and relight area.
_Avoid_: Competition notes, template

**Day notes**:
A task candidate's free text printed on its task sheet, such as grid time, expected first launch and runway.
_Avoid_: Task notes, briefing notes

**Racing task**:
A task whose task points must be reached in order, scored by speed over the task distance.
_Avoid_: Speed task, polygon

**Assigned area task (AAT)**:
A task whose assigned areas must be reached in order within a minimum task time, where pilots choose how deep to fly into each area.
_Avoid_: Area task, turn area task

**Minimum task time**:
The shortest time an assigned area task is scored over. A pilot who finishes sooner is scored as if they had flown for this long.
_Avoid_: Designated time, task time

**Waypoint file**:
The competition's published file of waypoints that its tasks may use.
_Avoid_: Turnpoint file, control point file

**Waypoint**:
A named location from the waypoint file. Its type comes from the file, such as the CUP style Waypoint or Outlanding.
_Avoid_: Turnpoint (the task point a waypoint becomes), control point

**Task point**:
The start, a turnpoint or the finish of a task, with the reference point of the waypoint it uses, an observation zone and an orientation.
_Avoid_: Control point

**Turnpoint**:
A task point between the start and the finish.
_Avoid_: Waypoint (the named location a turnpoint uses), control point

**Turnpoint tolerance**:
How far a flight may miss a turnpoint's observation zone and still have the turnpoint credited with a penalty, measured from the nearest fix or from the nearest fix or track segment as the rule set defines.
_Avoid_: Near miss

**Observation zone**:
The area or line around a reference point that a flight has to reach or cross, such as a line, cylinder, sector or keyhole.
_Avoid_: OZ, turn area (when the shape matters)

**Reference point**:
The point an observation zone is built around and that task distance is measured from: a line's midpoint, a cylinder's centre or a sector's apex.
_Avoid_: Centre, waypoint (the named location a reference point is taken from)

**Line**:
An observation zone shaped as a straight line through its reference point, used for starts and finishes.
_Avoid_: Gate

**Cylinder**:
An observation zone shaped as a circle of a given radius around its reference point, used for starts, turnpoints, assigned areas and finishes.
_Avoid_: Ring, circle, barrel

**Two-arc zone**:
SeeYou's observation zone of radii R1 and R2 and half angles A1 and A2: the R1 sector of half angle A1, minus the R2 disc, plus the R2 sector of half angle A2. An A1 of 180° makes a cylinder, and an A2 of 180° joins a cylinder of radius R2.
_Avoid_: SeeYou sector, generic sector

**Keyhole**:
A sector joined with a cylinder of a smaller radius around the same reference point, a two-arc zone with an A2 of 180°.
_Avoid_: Sector with cylinder

**DAeC keyhole**:
The SWO observation zone for racing task turnpoints between start and finish: a keyhole of a 10 km sector with a half angle of 45° facing away from the course, joined with a 0.5 km cylinder.
_Avoid_: DAeC sector

**Assigned area**:
The observation zone around a turnpoint of an assigned area task, inside which pilots choose where to turn.
_Avoid_: Turn area, AAT sector

**Start procedure**:
How starts work on a class day: the type of start and its options, such as a PEV start, with the start opening and closing times and the maximum start altitude and ground speed.
_Avoid_: Start settings, start rules

**Start opening time**:
The local time of day in the competition time zone from which starts are valid on a class day.
_Avoid_: Gate opening, start gate

**Start closing time**:
The local time of day in the competition time zone after which starts are no longer valid on a class day.
_Avoid_: Gate closing

**Start ground speed**:
The glider's speed over the ground around a start line crossing, measured as the rule set defines it and checked against the maximum start ground speed of the start procedure.
_Avoid_: Start speed, crossing speed, Abfluggeschwindigkeit

**PEV**:
A pilot event marker that the pilot sets by pressing a button on the logger, recorded in the IGC file. Some rule sets use it to time a start.
_Avoid_: Marker, event button

**PEV start**:
A start procedure option in which a start is valid only inside a PEV start window that one of the pilot's PEVs opened.
_Avoid_: PEV gate, event start

**PEV wait time**:
The time from a PEV until the PEV start window it opens.
_Avoid_: PEV delay

**PEV start window**:
The period after a PEV's wait time during which a PEV start is valid.
_Avoid_: PEV window, PEV interval

**PEV limit**:
The number of PEVs that can open a PEV start window, counted per day or per launch as the rule set defines, with PEVs close together counting as one.
_Avoid_: Maximum PEVs

**Credited start point**:
Where a flight's start is credited and where its task distance is measured from, either the reference point of the start's observation zone or the glider's position at the start time.
_Avoid_: Start position, start fix

**Maximum loss of height (MLoH)**:
The most height a pilot may lose between start and finish without a penalty, set per day.
_Avoid_: Height limit, max height loss

**Minimum finish height**:
The lowest altitude in m MSL at which a flight may reach the finish without a penalty.
_Avoid_: Finish altitude

**Tow altitude**:
The highest altitude in m MSL that a class day allows for releasing from a launch or climbing on the engine before the start. Analysis warns when a flight exceeds it.
_Avoid_: Release height, tow height

**Maximum altitude**:
The highest altitude, in m MSL or as a flight level, that a flight may reach at any point on a class day, usually set once for the whole competition.
_Avoid_: Ceiling, max height, sporting limit

**Scoring end time**:
The local time of day in the competition time zone on a class day after which a flight earns no further distance or speed, as if it had landed then.
_Avoid_: Scoring end, finish closing time

**QNH**:
The day's air pressure at sea level in hPa. Analysis uses it to convert flight levels to m MSL and to derive altitudes for flights without a usable take-off, and the task sheet prints the competition's flight levels converted with it.
_Avoid_: Altimeter setting, pressure

**Take-off reference**:
How a flight's altitudes in m MSL are derived: the change in recorded pressure altitude since take-off, added to the airfield elevation.
_Avoid_: QFE, altitude calibration

### Airspace

**Airspace file**:
The competition's airspace file, as uploaded by the organiser.
_Avoid_: Airspace data, airspace database

**Closed airspace**:
An airspace that competitors must not enter on a class day. Every airspace in the airspace file is closed unless the competition or a class day's airspace exception opens it by name, and a class day's NOTAM airspaces are always closed.
_Avoid_: Forbidden airspace, prohibited airspace (prohibited is an ICAO type), active airspace

**Airspace exception**:
A class day's change to whether the airspaces of one name in the airspace file are closed, for the whole day and in either direction.
_Avoid_: Airspace override, activation

**NOTAM airspace**:
An airspace added to one class day only and closed on that day, such as a temporary restricted area published by NOTAM.
_Avoid_: Temporary airspace, day airspace, additional airspace

### Flights and results

**IGC file**:
One recording of a logger in the IGC format: its logger identity, recorded date, fixes and pilot event markers. It can hold several flights.
_Avoid_: Flight, track

**Recording interval**:
The time between fixes that a logger is set to record at, measured as the most common interval between consecutive fixes, valid or not.
_Avoid_: Fix rate, logging interval

**Flight**:
The part of an IGC file from a take-off to the following landing. A flight that starts airborne has no take-off, and one that ends airborne has no landing.
_Avoid_: Airborne period, launch

**Scored flight**:
The one flight of an IGC file that analysis scores: the longest flight unless a scorer sets its take-off or landing.
_Avoid_: Main flight, chosen flight, active flight

**Flight end**:
The end of the scored flight, after which nothing the pilot achieves counts: its landing, or the time a scorer sets instead, for example at an engine run.
_Avoid_: Landing override, flight finish

**Flight analysis**:
Working out from a flight's IGC file what the pilot achieved on the day's task.
_Avoid_: Evaluation, check

**Stale analysis**:
A file's flight analysis whose inputs, or the version of Keyhole that analysed it, changed after it ran. It keeps its result until the scorer analyses the file again, and records why it became stale.
_Avoid_: Outdated analysis, invalid analysis

**Recorded date**:
The UTC date an IGC file states for its flight in its `HFDTE` header. It differs from a flight's flight date when take-off and UTC midnight fall on different sides, and it can be plainly wrong, for example after a GPS week number rollover or in a logger that lost its clock.
_Avoid_: File date

**Flight date**:
The local date in the competition time zone of a flight's take-off, or of its first fix without one. The scored flight's flight date picks the IGC file's logger link and class day, unless a scorer overrides it, for example after a GPS week number rollover.
_Avoid_: File date, take-off date

**Analysis log**:
The list of entries produced while analysing one uploaded IGC file, available even if parsing fails. Debug entries are hidden by default.
_Avoid_: Timeline, event log

**Analysis log entry**:
A message produced while analysing one uploaded IGC file, with the level debug, info, warning or error and supporting evidence where applicable. An entry can concern a moment, an interval or the whole file.
_Avoid_: Finding, event, timeline entry

**Analysis log level**:
What an analysis log entry means:

- **Debug**: Diagnostic detail useful for investigating analysis behaviour.
- **Info**: Routine information, such as take-off, aerotow release or an engine run before the start.
- **Warning**: Something the scorer needs to review, such as a possible airspace infringement.
- **Error**: Something could not be processed, such as an uploaded file failing to parse. The entry identifies what failed, whether the whole file or one analysis check.

Debug and info entries do not require review. Errors indicate incomplete or failed processing; acknowledging an error does not make the missing analysis complete.
_Avoid_: Severity

**Result**:
One competitor's outcome on one class day: its result status and what the pilot achieved (start, turnpoints, finish or landing, distance and time), analysed from its scored file or entered as a manual result.
_Avoid_: Flight result, competitor day, entry, performance, score

**Manual result**:
A result whose achievements are entered by the scorer instead of analysed from a scored file.
_Avoid_: Manual entry, virtual result

**Override**:
A scorer's correction of one part of an IGC file's analysis, such as the start or the flight end, that stays with the file when it is analysed again or moves to another result on the same class day.
_Avoid_: Correction, adjustment

**Result status**:
Where a result stands: unknown, did not fly, scored file or manual result. Every competitor except those who did not fly and hors concours competitors counts toward the day's number of competitors.
_Avoid_: Launch status, start status, DNS, DNF

**Placeholder result**:
The best result of a class day so far, which scoring assumes for a competitor with unknown result status until their result is known. It counts toward the day's parameters but gets no points or rank.
_Avoid_: Hidden finisher, pending competitor, assumed result

**Penalty**:
Points a scorer deducts from a competitor's day score for a rule breach, shown with a public remark. A day score never goes below zero, so a large penalty is a day disqualification.
_Avoid_: Deduction, Strafpunkte

**Day disqualification**:
A penalty large enough to zero a competitor's day score. The flight still counts toward the day's parameters.
_Avoid_: Tagesdisqualifikation (in prose)

**Competition disqualification**:
The annulment of all of a competitor's day scores in a competition for a rule breach, shown with a public remark. Their flights still count toward each day's parameters.
_Avoid_: Disqualification (alone), exclusion, DQ

**Official warning**:
A public remark about a rule breach that deducts no points.
_Avoid_: Warning (alone), caution, Verwarnung (in prose)

**Scored file**:
The one IGC file a result is analysed and scored from, chosen by a scorer.
_Avoid_: Main file, active flight

**Deleted IGC file**:
An IGC file a scorer has removed from a class day's scoring work, which no longer counts for any result and is restored as if newly uploaded when the same file is uploaded again.
_Avoid_: Removed file, discarded file

**Publish**:
Make a class day's day status, task and results visible to the public as a fixed copy that stays unchanged until the scorer publishes the class day again.
_Avoid_: Release

**Results note**:
A scorer's public remark published with a class day's results, such as which complaints led to changes or which flights are still missing.
_Avoid_: Announcement, changelog, publication comment

**Results sheet**:
The printed daily or overall results of a class, rendered from the last publish, which a competition official signs for the notice board.
_Avoid_: Score sheet, results printout

**Review status**:
Whether a scorer still has to look at a result:

- **OK**: The result has no check reasons.
- **Check**: The result has check reasons.

_Avoid_: Flight status, check status, manually OK, reviewed, changed since review

**Check reason**:
Something that happened to a result since a scorer last looked at it, such as a file arriving or leaving or the scored file's analysis output changing. Reviewing the result clears the reasons the scorer saw.
_Avoid_: Review item, flag

**Internal remark**:
A scorer's private text on a result or an IGC file, seen only by the competition's scorers and staff and never published.
_Avoid_: Internal note, comment

**Confirmation**:
A scorer's explicit go-ahead in a dialog before an action that departs from the rule set or skips a check, such as publishing unofficial results while flights are still in check. It is not kept after the action.
_Avoid_: Override, waiver, exception

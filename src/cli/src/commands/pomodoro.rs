// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

//! The `pomodoro` commands.

use std::error::Error;
use std::io::{self, Cursor, Write, stderr, stdout};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use clap::{Args, ValueEnum};
use comfy_table::Table;
use comfy_table::presets::NOTHING;
use indicatif::{ProgressBar, ProgressDrawTarget, ProgressStyle};
use jiff::tz::TimeZone;
use jiff::{Timestamp, civil};
use serde::Serialize;
use uuid::Uuid;

use crate::db::{self, AddOutcome, ListQuery, Pomodoro, PurgeFilter, UpdateOutcome};
use crate::i18n::fl;

pub(crate) const DEFAULT_POMODORO_MINUTES: u64 = 25;
pub(crate) const MAX_POMODORO_MINUTES: u64 = 24 * 60;
pub(crate) const POMODORO_SECONDS: u64 = DEFAULT_POMODORO_MINUTES * 60;
const ALARM: &[u8] = include_bytes!("../../assets/alarm.mp3");

/// Something the user did that the countdown needs to react to.
enum Event {
    /// The user pressed CTRL+C.
    Interrupt,
    /// The user entered a line of text and pressed Enter.
    Line(String),
    /// Standard input was closed.
    InputClosed,
}

/// How the countdown finished.
enum Outcome {
    Completed,
    Ended,
}

/// The stage of a Pomodoro, based on how much of its time is left. The
/// thresholds match the iOS app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Focus,
    Warning,
    Urgent,
}

impl Phase {
    fn from_remaining(remaining: u64, total: u64) -> Self {
        if remaining * 100 <= total * 4 {
            Phase::Urgent
        } else if remaining * 100 <= total * 20 {
            Phase::Warning
        } else {
            Phase::Focus
        }
    }

    fn color(self) -> &'static str {
        match self {
            Phase::Focus => "green",
            Phase::Warning => "yellow",
            Phase::Urgent => "red",
        }
    }
}

fn format_remaining(secs: u64) -> String {
    format!("{}:{:02}", secs / 60, secs % 60)
}

fn bar_style(phase: Phase) -> ProgressStyle {
    let color = phase.color();
    ProgressStyle::with_template(&format!("{{bar:40.{color}}} {{msg:.{color}}}"))
        .expect("the progress bar template is valid")
}

/// Draws the bar with `remaining` of `total` seconds left.
fn show_remaining(
    bar: &ProgressBar,
    out: &mut impl Write,
    remaining: u64,
    total: u64,
) -> io::Result<()> {
    bar.set_style(bar_style(Phase::from_remaining(remaining, total)));
    bar.set_position(remaining);
    bar.set_message(format_remaining(remaining));
    park_cursor(out, bar.is_hidden())
}

/// indicatif leaves the cursor in the last column, where anything the terminal
/// echoes (such as `^C`) wraps onto a new line and upsets the positioning of the
/// prompt. Moves it back to the start of the bar.
fn park_cursor(out: &mut impl Write, hidden: bool) -> io::Result<()> {
    if !hidden {
        write!(out, "\r")?;
        out.flush()?;
    }
    Ok(())
}

#[derive(Args)]
pub struct StartArgs {
    /// Length of the Pomodoro in minutes.
    #[arg(
        short,
        long,
        value_parser = clap::value_parser!(u64).range(1..=MAX_POMODORO_MINUTES),
        default_value_t = DEFAULT_POMODORO_MINUTES,
        hide_default_value = true
    )]
    pub duration: u64,
    /// Output format.
    #[arg(
        short,
        long,
        value_enum,
        default_value_t = OutputFormat::Table,
        hide_possible_values = true,
        hide_default_value = true
    )]
    pub format: OutputFormat,
}

/// Starts a Pomodoro, records it, prints it when it ends, and plays an alarm if
/// it completed.
pub fn start(args: StartArgs) -> Result<(), Box<dyn Error>> {
    let database = db::Database::open_default()?;
    let pomodoro_id = database.start_pomodoro()?;

    let (tx, rx) = mpsc::channel();

    let interrupt_tx = tx.clone();
    ctrlc::set_handler(move || {
        let _ = interrupt_tx.send(Event::Interrupt);
    })?;

    // Read standard input on its own thread so that the countdown keeps
    // running while the user decides how to answer the prompt.
    thread::spawn(move || {
        let stdin = io::stdin();
        loop {
            let mut line = String::new();
            let event = match stdin.read_line(&mut line) {
                Ok(0) | Err(_) => Event::InputClosed,
                Ok(_) => Event::Line(line),
            };
            let closed = matches!(event, Event::InputClosed);
            if tx.send(event).is_err() || closed {
                break;
            }
        }
    });

    let outcome = countdown(args.duration * 60, &rx)?;
    if let Outcome::Completed = outcome {
        database.complete_pomodoro(pomodoro_id)?;
    }
    // Print before the alarm, so that a program reading the output gets it
    // right away, even if the alarm cannot be played.
    report(
        &database,
        pomodoro_id,
        args.format,
        &TimeZone::system(),
        &mut stdout().lock(),
    )?;
    if let Outcome::Completed = outcome {
        play_alarm()?;
    }
    Ok(())
}

/// Prints the Pomodoro with the row id `id`.
fn report(
    database: &db::Database,
    id: i64,
    format: OutputFormat,
    tz: &TimeZone,
    out: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    let pomodoro = database.get_pomodoro_by_row_id(id)?;
    render(std::slice::from_ref(&pomodoro), format, false, tz, out)?;
    out.flush()?;
    Ok(())
}

#[derive(Args)]
pub struct DeleteArgs {
    /// ID of the Pomodoro to delete.
    #[arg(value_parser = parse_pomodoro_id)]
    pub id: Uuid,
}

/// Parses a Pomodoro ID, which is a UUID.
pub fn parse_pomodoro_id(input: &str) -> Result<Uuid, String> {
    Uuid::parse_str(input.trim()).map_err(|_| fl!("error-invalid-pomodoro-id", value = input))
}

/// Deletes a Pomodoro. Deleting an ID that does not exist is not an error.
pub fn delete(args: DeleteArgs) -> Result<(), Box<dyn Error>> {
    db::Database::open_default()?.delete_pomodoro(&args.id)?;
    Ok(())
}

#[derive(Args)]
pub struct RestoreArgs {
    /// ID of the deleted Pomodoro to restore.
    #[arg(value_parser = parse_pomodoro_id)]
    pub id: Uuid,
}

/// Restores a deleted Pomodoro. Fails if there is no deleted Pomodoro with the
/// ID.
pub fn restore(args: RestoreArgs) -> Result<(), Box<dyn Error>> {
    if db::Database::open_default()?.restore_pomodoro(&args.id)? {
        Ok(())
    } else {
        Err(fl!("error-pomodoro-not-deleted", value = args.id.to_string()).into())
    }
}

#[derive(Args)]
pub struct PurgeArgs {
    /// IDs of the deleted Pomodoros to purge. Purges every deleted Pomodoro if
    /// there are none.
    #[arg(value_parser = parse_pomodoro_id, conflicts_with = "before")]
    pub ids: Vec<Uuid>,
    /// Only purge Pomodoros deleted before this time.
    #[arg(long, value_parser = parse_time_arg)]
    pub before: Option<TimeArg>,
}

/// Permanently removes deleted Pomodoros. This cannot be undone. Live
/// Pomodoros, and IDs that are unknown or not deleted, are left alone.
pub fn purge(args: PurgeArgs) -> Result<(), Box<dyn Error>> {
    purge_with(
        &db::Database::open_default()?,
        args,
        &TimeZone::system(),
        &mut stdout().lock(),
    )
}

/// Purges from `database` and reports how many Pomodoros were removed.
fn purge_with(
    database: &db::Database,
    args: PurgeArgs,
    tz: &TimeZone,
    out: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    let filter = match args.before {
        Some(before) => PurgeFilter::DeletedBefore(before.resolve(tz, Bound::Start)?),
        None if args.ids.is_empty() => PurgeFilter::All,
        None => PurgeFilter::Ids(args.ids),
    };
    match database.purge_pomodoros(&filter)? {
        0 => writeln!(out, "{}", fl!("pomodoro-purge-none"))?,
        count => writeln!(out, "{}", fl!("pomodoro-purge-summary", count = count))?,
    }
    Ok(())
}

/// How the user answered the confirmation prompt.
#[derive(Debug, PartialEq)]
enum Answer {
    Yes,
    No,
    Invalid,
}

/// Interprets a line typed at the prompt. The localized answers are accepted
/// along with the English `y` and `n`, so a partially translated locale stays
/// usable. An empty answer (just Enter) selects the default, no.
fn classify_answer(line: &str, yes: &str, no: &str) -> Answer {
    let answer = line.trim().to_lowercase();
    if answer == yes || answer == "y" {
        Answer::Yes
    } else if answer.is_empty() || answer == no || answer == "n" {
        Answer::No
    } else {
        Answer::Invalid
    }
}

/// Counts down from `total` seconds, showing the time remaining once per
/// second.
///
/// If the user presses CTRL+C, a confirmation prompt is shown below the bar.
/// The bar is frozen while the prompt is showing so that redrawing it does not
/// disturb what the user is typing, but the countdown continues. Answering `y`
/// ends the Pomodoro; answering `n` removes the prompt and the bar catches up.
///
/// The bar and prompt are written to standard error, leaving standard output
/// free to be piped to another program.
fn countdown(total: u64, events: &Receiver<Event>) -> io::Result<Outcome> {
    let start = Instant::now();
    let mut out = stderr();
    let bar = ProgressBar::with_draw_target(Some(total), ProgressDrawTarget::stderr());
    let mut prompting = false;
    // Fluent trims trailing whitespace, so the space after the prompt is added
    // here.
    let prompt = format!("{} ", fl!("pomodoro-end-prompt"));
    let yes = fl!("pomodoro-answer-yes").to_lowercase();
    let no = fl!("pomodoro-answer-no").to_lowercase();

    for elapsed in 0..=total {
        let remaining = total - elapsed;
        if !prompting {
            show_remaining(&bar, &mut out, remaining, total)?;
        }

        if remaining == 0 {
            break;
        }

        // Wait for the next whole-second tick (avoiding cumulative drift)
        // while handling anything the user does in the meantime.
        let next_tick = start + Duration::from_secs(elapsed + 1);
        loop {
            let timeout = next_tick.saturating_duration_since(Instant::now());
            let event = match events.recv_timeout(timeout) {
                Ok(event) => event,
                Err(RecvTimeoutError::Timeout) => break,
                Err(RecvTimeoutError::Disconnected) => {
                    thread::sleep(timeout);
                    break;
                }
            };

            match event {
                Event::Interrupt if !prompting => {
                    prompting = true;
                    // Redraw to erase the echoed `^C`.
                    show_remaining(&bar, &mut out, remaining, total)?;
                    write!(out, "\n{prompt}")?;
                    out.flush()?;
                }
                Event::Interrupt => {}
                Event::Line(_) if !prompting => {
                    // The echoed Enter moved the cursor below the bar.
                    if !bar.is_hidden() {
                        write!(out, "\x1b[1A\r")?;
                        out.flush()?;
                    }
                    show_remaining(&bar, &mut out, remaining, total)?;
                }
                Event::Line(line) => match classify_answer(&line, &yes, &no) {
                    Answer::Yes => {
                        // Move up over the bar and prompt and clear them.
                        write!(out, "\x1b[2A\r\x1b[J")?;
                        out.flush()?;
                        bar.finish_and_clear();
                        return Ok(Outcome::Ended);
                    }
                    // An empty answer (just Enter) selects the default, "n".
                    Answer::No => {
                        prompting = false;
                        // Clear the prompt, leaving the cursor on the bar.
                        write!(out, "\x1b[1A\r\x1b[J\x1b[1A\r")?;
                        out.flush()?;
                        // Catch the bar up immediately.
                        let remaining = total.saturating_sub(start.elapsed().as_secs());
                        show_remaining(&bar, &mut out, remaining, total)?;
                    }
                    Answer::Invalid => {
                        // Invalid answer: replace it with a fresh prompt.
                        write!(out, "\x1b[1A\r\x1b[J{prompt}")?;
                        out.flush()?;
                    }
                },
                Event::InputClosed => {
                    // No way to answer, so carry on as if the user said no.
                    if prompting {
                        prompting = false;
                        write!(out, "\r\x1b[J\x1b[1A\r")?;
                        out.flush()?;
                    }
                }
            }
        }
    }

    if prompting {
        // The Pomodoro finished while the prompt was showing; remove it and
        // bring the frozen bar up to date.
        write!(out, "\r\x1b[J\x1b[1A\r")?;
        out.flush()?;
        show_remaining(&bar, &mut out, 0, total)?;
    }
    // Unlike `finish`, `abandon` leaves the bar drained.
    bar.abandon();
    writeln!(out)?;
    Ok(Outcome::Completed)
}

/// Plays the embedded alarm sound and blocks until it finishes.
fn play_alarm() -> Result<(), Box<dyn Error>> {
    let mut sink = rodio::DeviceSinkBuilder::open_default_sink()?;
    // We block until playback finishes, so dropping the sink afterward is safe.
    sink.log_on_drop(false);
    let player = rodio::Player::connect_new(sink.mixer());
    player.append(rodio::Decoder::try_from(Cursor::new(ALARM))?);
    player.sleep_until_end();
    Ok(())
}

/// How commands print Pomodoros.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum OutputFormat {
    Table,
    Csv,
    Json,
}

/// A date or time given on the command line.
#[derive(Clone, Debug, PartialEq)]
pub enum TimeArg {
    /// A full timestamp with an offset or `Z`.
    Instant(Timestamp),
    /// A date and time in the user's local time zone.
    Local(civil::DateTime),
    /// A whole day in the user's local time zone.
    Date(civil::Date),
}

/// Which end of a range a [`TimeArg`] is used for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bound {
    Start,
    End,
}

impl TimeArg {
    /// Converts to an instant. A date alone means the start of that day, or
    /// for the end of a range, the start of the next day so the whole day is
    /// included.
    pub fn resolve(&self, tz: &TimeZone, bound: Bound) -> Result<Timestamp, jiff::Error> {
        match self {
            TimeArg::Instant(ts) => Ok(*ts),
            TimeArg::Local(dt) => Ok(tz.to_zoned_datetime(*dt)?.timestamp()),
            TimeArg::Date(date) => {
                let day = if bound == Bound::End {
                    date.tomorrow()?
                } else {
                    *date
                };
                Ok(tz.to_zoned_datetime(day.at(0, 0, 0, 0))?.timestamp())
            }
        }
    }
}

/// Parses `YYYY-MM-DD`, `YYYY-MM-DD[T ]HH:MM[:SS]`, or an RFC 3339 timestamp.
pub fn parse_time_arg(input: &str) -> Result<TimeArg, String> {
    let text = input.trim();
    let invalid = || fl!("error-invalid-time", value = input);
    if !text.contains(['T', 't', ' ']) {
        return text.parse().map(TimeArg::Date).map_err(|_| invalid());
    }
    if let Ok(ts) = text.parse::<Timestamp>() {
        return Ok(TimeArg::Instant(ts));
    }
    let normalized = text.replacen(' ', "T", 1);
    normalized
        .parse()
        .map(TimeArg::Local)
        .map_err(|_| invalid())
}

#[derive(Args)]
pub struct ListArgs {
    /// Output format.
    #[arg(
        short,
        long,
        value_enum,
        default_value_t = OutputFormat::Table,
        hide_possible_values = true,
        hide_default_value = true
    )]
    pub format: OutputFormat,
    /// Show at most this many Pomodoros.
    #[arg(short = 'n', long, value_parser = clap::value_parser!(u32).range(1..))]
    pub limit: Option<u32>,
    /// Only show Pomodoros started at or after this time.
    #[arg(long, value_parser = parse_time_arg)]
    pub start_time: Option<TimeArg>,
    /// Only show Pomodoros started before this time.
    #[arg(long, value_parser = parse_time_arg)]
    pub end_time: Option<TimeArg>,
    /// Show only deleted Pomodoros.
    #[arg(long)]
    pub deleted: bool,
}

/// Prints recorded Pomodoros, most recent first. With `--deleted`, prints only
/// the deleted ones.
pub fn list(args: ListArgs) -> Result<(), Box<dyn Error>> {
    let tz = TimeZone::system();
    let since = args
        .start_time
        .map(|t| t.resolve(&tz, Bound::Start))
        .transpose()?;
    let until = args
        .end_time
        .map(|t| t.resolve(&tz, Bound::End))
        .transpose()?;
    if let (Some(since), Some(until)) = (since, until)
        && since >= until
    {
        return Err(fl!("error-time-range").into());
    }

    let database = db::Database::open_default()?;
    let pomodoros = database.list_pomodoros(&ListQuery {
        since,
        until,
        limit: args.limit,
        after: None,
        deleted: args.deleted,
    })?;
    render(
        &pomodoros,
        args.format,
        args.deleted,
        &tz,
        &mut stdout().lock(),
    )
}

/// Parses a point in time: a local date and time or an RFC 3339 timestamp. A
/// date on its own is rejected.
pub fn parse_instant_arg(input: &str) -> Result<TimeArg, String> {
    match parse_time_arg(input)? {
        TimeArg::Date(_) => Err(fl!("error-invalid-update-time", value = input)),
        arg => Ok(arg),
    }
}

#[derive(Args)]
#[group(required = true, multiple = true)]
pub struct UpdateTimes {
    /// New start time.
    #[arg(long, value_parser = parse_instant_arg)]
    pub start_time: Option<TimeArg>,
    /// New end time.
    #[arg(long, value_parser = parse_instant_arg)]
    pub end_time: Option<TimeArg>,
}

#[derive(Args)]
pub struct UpdateArgs {
    /// ID of the Pomodoro to update.
    #[arg(value_parser = parse_pomodoro_id)]
    pub id: Uuid,
    #[command(flatten)]
    pub times: UpdateTimes,
}

/// Changes the start and/or end time of a recorded Pomodoro.
pub fn update(args: UpdateArgs) -> Result<(), Box<dyn Error>> {
    let tz = TimeZone::system();
    let start = args
        .times
        .start_time
        .map(|t| t.resolve(&tz, Bound::Start))
        .transpose()?;
    let end = args
        .times
        .end_time
        .map(|t| t.resolve(&tz, Bound::Start))
        .transpose()?;
    let database = db::Database::open_default()?;
    match database.update_pomodoro(&args.id, start, end)? {
        UpdateOutcome::Updated => Ok(()),
        UpdateOutcome::NotFound => {
            Err(fl!("error-pomodoro-not-found", value = args.id.to_string()).into())
        }
        UpdateOutcome::InvalidRange => Err(fl!("error-update-time-range").into()),
    }
}

#[derive(Args)]
pub struct AddArgs {
    /// When the Pomodoro started.
    #[arg(long, required = true, value_parser = parse_instant_arg)]
    pub start_time: Option<TimeArg>,
    /// When the Pomodoro ended.
    #[arg(long, required = true, value_parser = parse_instant_arg)]
    pub end_time: Option<TimeArg>,
    /// ID for the Pomodoro; a new UUIDv7 is generated if omitted.
    #[arg(long, value_parser = parse_pomodoro_id)]
    pub id: Option<Uuid>,
    /// Output format.
    #[arg(
        short,
        long,
        value_enum,
        default_value_t = OutputFormat::Table,
        hide_possible_values = true,
        hide_default_value = true
    )]
    pub format: OutputFormat,
}

/// Records a completed Pomodoro that was done outside Naked Time and prints it.
pub fn add(args: AddArgs) -> Result<(), Box<dyn Error>> {
    let tz = TimeZone::system();
    let (Some(start), Some(end)) = (args.start_time, args.end_time) else {
        unreachable!("clap requires --start-time and --end-time");
    };
    let start = start.resolve(&tz, Bound::Start)?;
    let end = end.resolve(&tz, Bound::Start)?;
    if start >= end {
        return Err(fl!("error-add-time-range").into());
    }

    let id = args.id.unwrap_or_else(Uuid::now_v7);
    let database = db::Database::open_default()?;
    match database.add_pomodoro(&id, start, end)? {
        AddOutcome::Added(pomodoro) => render(
            std::slice::from_ref(&pomodoro),
            args.format,
            false,
            &tz,
            &mut stdout().lock(),
        ),
        AddOutcome::DuplicateId => {
            Err(fl!("error-pomodoro-id-exists", value = id.to_string()).into())
        }
    }
}

/// The fixed, unlocalized shape of a Pomodoro in CSV and JSON output.
#[derive(Serialize)]
pub(crate) struct Row<'a> {
    pub(crate) id: &'a str,
    pub(crate) start_time: &'a str,
    pub(crate) end_time: Option<&'a str>,
    pub(crate) status: &'static str,
    /// Present only for a deleted Pomodoro.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) deleted_at: Option<&'a str>,
}

impl<'a> From<&'a Pomodoro> for Row<'a> {
    fn from(p: &'a Pomodoro) -> Self {
        Row {
            id: &p.public_id,
            start_time: &p.start_time,
            end_time: p.end_time.as_deref(),
            status: if p.is_completed() {
                "completed"
            } else {
                "incomplete"
            },
            deleted_at: p.deleted_at.as_deref(),
        }
    }
}

/// Writes `pomodoros` in `format`. `deleted` marks a listing of deleted
/// Pomodoros, which gets an extra deletion time column or field.
fn render(
    pomodoros: &[Pomodoro],
    format: OutputFormat,
    deleted: bool,
    tz: &TimeZone,
    out: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    match format {
        OutputFormat::Table => render_table(pomodoros, deleted, tz, out),
        OutputFormat::Csv => {
            let mut writer = csv::Writer::from_writer(out);
            let mut header = vec!["id", "start_time", "end_time", "status"];
            if deleted {
                header.push("deleted_at");
            }
            writer.write_record(header)?;
            for row in pomodoros.iter().map(Row::from) {
                let mut record = vec![
                    row.id,
                    row.start_time,
                    row.end_time.unwrap_or(""),
                    row.status,
                ];
                if deleted {
                    record.push(row.deleted_at.unwrap_or(""));
                }
                writer.write_record(record)?;
            }
            writer.flush()?;
            Ok(())
        }
        OutputFormat::Json => {
            let rows: Vec<Row> = pomodoros.iter().map(Row::from).collect();
            serde_json::to_writer_pretty(&mut *out, &rows)?;
            writeln!(out)?;
            Ok(())
        }
    }
}

/// Formats a stored UTC timestamp in `tz`, or returns it unchanged if it
/// cannot be parsed.
fn local_time(stored: &str, tz: &TimeZone) -> String {
    stored
        .parse::<Timestamp>()
        .map(|ts| {
            ts.to_zoned_datetime(tz.clone())
                .strftime("%Y-%m-%d %H:%M:%S")
                .to_string()
        })
        .unwrap_or_else(|_| stored.to_string())
}

fn render_table(
    pomodoros: &[Pomodoro],
    deleted: bool,
    tz: &TimeZone,
    out: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    if pomodoros.is_empty() {
        let message = if deleted {
            fl!("pomodoro-list-empty-deleted")
        } else {
            fl!("pomodoro-list-empty")
        };
        writeln!(out, "{message}")?;
        return Ok(());
    }
    let mut table = Table::new();
    table.load_style(NOTHING);
    let mut header = vec![
        fl!("pomodoro-list-header-id"),
        fl!("pomodoro-list-header-start"),
        fl!("pomodoro-list-header-end"),
        fl!("pomodoro-list-header-status"),
    ];
    if deleted {
        header.push(fl!("pomodoro-list-header-deleted"));
    }
    table.set_header(header);
    for p in pomodoros {
        let mut row = vec![
            p.public_id.clone(),
            local_time(&p.start_time, tz),
            p.end_time
                .as_deref()
                .map_or_else(String::new, |t| local_time(t, tz)),
            if p.is_completed() {
                fl!("pomodoro-status-completed")
            } else {
                fl!("pomodoro-status-incomplete")
            },
        ];
        if deleted {
            row.push(
                p.deleted_at
                    .as_deref()
                    .map_or_else(String::new, |t| local_time(t, tz)),
            );
        }
        table.add_row(row);
    }
    writeln!(out, "{table}")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// Records a Pomodoro, optionally completes it, and returns what `report`
    /// prints for it along with the record itself.
    fn reported(format: OutputFormat, completed: bool) -> (String, Pomodoro) {
        let database = db::Database::open(Path::new(":memory:")).unwrap();
        let id = database.start_pomodoro().unwrap();
        if completed {
            database.complete_pomodoro(id).unwrap();
        }
        let mut out = Vec::new();
        report(&database, id, format, &TimeZone::UTC, &mut out).unwrap();
        let pomodoro = database.get_pomodoro_by_row_id(id).unwrap();
        (String::from_utf8(out).unwrap(), pomodoro)
    }

    #[test]
    fn a_completed_pomodoro_is_reported_as_completed() {
        let (text, pomodoro) = reported(OutputFormat::Json, true);
        let rows: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(rows.as_array().unwrap().len(), 1);
        assert_eq!(rows[0]["id"], pomodoro.public_id.as_str());
        assert_eq!(rows[0]["status"], "completed");
        assert_eq!(rows[0]["end_time"], pomodoro.end_time.unwrap().as_str());
    }

    #[test]
    fn a_pomodoro_ended_early_is_reported_as_incomplete() {
        let (text, pomodoro) = reported(OutputFormat::Csv, false);
        assert_eq!(
            text,
            format!(
                "id,start_time,end_time,status\n{},{},,incomplete\n",
                pomodoro.public_id, pomodoro.start_time
            )
        );
    }

    #[test]
    fn a_reported_pomodoro_is_shown_in_a_table() {
        let (text, pomodoro) = reported(OutputFormat::Table, true);
        assert!(text.contains(&pomodoro.public_id), "{text}");
    }

    #[test]
    fn a_pomodoro_is_in_focus_until_a_fifth_remains() {
        assert_eq!(Phase::from_remaining(1500, 1500), Phase::Focus);
        assert_eq!(Phase::from_remaining(301, 1500), Phase::Focus);
        assert_eq!(Phase::from_remaining(21, 100), Phase::Focus);
    }

    #[test]
    fn a_pomodoro_warns_from_a_fifth_remaining() {
        assert_eq!(Phase::from_remaining(300, 1500), Phase::Warning);
        assert_eq!(Phase::from_remaining(61, 1500), Phase::Warning);
        assert_eq!(Phase::from_remaining(20, 100), Phase::Warning);
        assert_eq!(Phase::from_remaining(5, 100), Phase::Warning);
    }

    #[test]
    fn a_pomodoro_is_urgent_from_four_percent_remaining() {
        assert_eq!(Phase::from_remaining(60, 1500), Phase::Urgent);
        assert_eq!(Phase::from_remaining(0, 1500), Phase::Urgent);
        assert_eq!(Phase::from_remaining(4, 100), Phase::Urgent);
        assert_eq!(Phase::from_remaining(0, 0), Phase::Urgent);
    }

    #[test]
    fn each_phase_has_its_color() {
        assert_eq!(Phase::Focus.color(), "green");
        assert_eq!(Phase::Warning.color(), "yellow");
        assert_eq!(Phase::Urgent.color(), "red");
    }

    #[test]
    fn remaining_time_is_formatted_as_minutes_and_seconds() {
        assert_eq!(format_remaining(1500), "25:00");
        assert_eq!(format_remaining(599), "9:59");
        assert_eq!(format_remaining(60), "1:00");
        assert_eq!(format_remaining(5), "0:05");
        assert_eq!(format_remaining(0), "0:00");
    }

    #[test]
    fn every_phase_has_a_valid_bar_style() {
        for phase in [Phase::Focus, Phase::Warning, Phase::Urgent] {
            bar_style(phase);
        }
    }

    #[test]
    fn the_cursor_returns_to_the_start_of_a_visible_bar() {
        let mut out = Vec::new();
        park_cursor(&mut out, false).unwrap();
        assert_eq!(out, b"\r");
    }

    #[test]
    fn nothing_is_written_for_a_hidden_bar() {
        let mut out = Vec::new();
        park_cursor(&mut out, true).unwrap();
        assert!(out.is_empty());
    }

    fn memory() -> db::Database {
        db::Database::open(std::path::Path::new(":memory:")).unwrap()
    }

    /// Adds a Pomodoro and soft deletes it if `deleted`; returns its ID.
    fn seed(database: &db::Database, deleted: bool) -> Uuid {
        let id = Uuid::now_v7();
        let start = "2026-12-01T09:00:00Z".parse().unwrap();
        let end = "2026-12-01T09:25:00Z".parse().unwrap();
        database.add_pomodoro(&id, start, end).unwrap();
        if deleted {
            database.delete_pomodoro(&id).unwrap();
        }
        id
    }

    fn purge_output(database: &db::Database, args: PurgeArgs) -> String {
        let mut out = Vec::new();
        purge_with(database, args, &TimeZone::UTC, &mut out).unwrap();
        String::from_utf8(out).unwrap()
    }

    fn purge_args(ids: Vec<Uuid>, before: Option<&str>) -> PurgeArgs {
        PurgeArgs {
            ids,
            before: before.map(|b| parse_time_arg(b).unwrap()),
        }
    }

    #[test]
    fn purge_with_nothing_deleted_says_so() {
        let database = memory();
        seed(&database, false);
        let text = purge_output(&database, purge_args(vec![], None));
        assert_eq!(text, "No deleted Pomodoros to purge.\n");
    }

    #[test]
    fn purge_reports_the_singular_and_plural_counts() {
        let database = memory();
        seed(&database, true);
        assert_eq!(
            purge_output(&database, purge_args(vec![], None)),
            "Purged 1 deleted Pomodoro.\n"
        );
        seed(&database, true);
        seed(&database, true);
        assert_eq!(
            purge_output(&database, purge_args(vec![], None)),
            "Purged 2 deleted Pomodoros.\n"
        );
    }

    #[test]
    fn purge_by_id_leaves_other_pomodoros_alone() {
        let database = memory();
        let target = seed(&database, true);
        let other = seed(&database, true);
        let live = seed(&database, false);
        let text = purge_output(&database, purge_args(vec![target, live], None));
        assert_eq!(text, "Purged 1 deleted Pomodoro.\n");
        assert!(!database.restore_pomodoro(&target).unwrap());
        assert!(database.restore_pomodoro(&other).unwrap());
        assert!(database.get_pomodoro(&live).unwrap().is_some());
    }

    #[test]
    fn purge_before_a_past_time_keeps_recent_deletions() {
        let database = memory();
        let id = seed(&database, true);
        let text = purge_output(&database, purge_args(vec![], Some("2000-01-01")));
        assert_eq!(text, "No deleted Pomodoros to purge.\n");
        assert!(database.restore_pomodoro(&id).unwrap());
    }

    #[test]
    fn purge_before_a_future_time_removes_all_deletions() {
        let database = memory();
        seed(&database, true);
        let text = purge_output(&database, purge_args(vec![], Some("2999-01-01")));
        assert_eq!(text, "Purged 1 deleted Pomodoro.\n");
    }

    #[test]
    fn parses_pomodoro_ids_case_insensitively() {
        let id = "0198f2a4-7b3c-7d5e-9a1b-2c3d4e5f6a7b";
        let lower = parse_pomodoro_id(id).unwrap();
        assert_eq!(lower.to_string(), id);
        assert_eq!(parse_pomodoro_id(&id.to_uppercase()).unwrap(), lower);
    }

    #[test]
    fn rejects_invalid_pomodoro_ids() {
        assert!(parse_pomodoro_id("abc").is_err());
        assert!(parse_pomodoro_id("").is_err());
    }

    #[test]
    fn instant_args_reject_dates() {
        assert!(parse_instant_arg("2026-12-01T09:30").is_ok());
        assert!(parse_instant_arg("2026-12-01 09:30:15").is_ok());
        assert!(parse_instant_arg("2026-12-01T09:30:00Z").is_ok());
        assert!(parse_instant_arg("2026-12-01").is_err());
        assert!(parse_instant_arg("nope").is_err());
    }

    #[test]
    fn classifies_answers() {
        assert_eq!(classify_answer("y\n", "y", "n"), Answer::Yes);
        assert_eq!(classify_answer(" N ", "y", "n"), Answer::No);
        assert_eq!(classify_answer("\n", "y", "n"), Answer::No);
        assert_eq!(classify_answer("maybe", "y", "n"), Answer::Invalid);
    }

    #[test]
    fn accepts_localized_and_english_answers() {
        assert_eq!(classify_answer("Oui", "oui", "non"), Answer::Yes);
        assert_eq!(classify_answer("non", "oui", "non"), Answer::No);
        assert_eq!(classify_answer("y", "oui", "non"), Answer::Yes);
    }

    fn sample() -> Vec<Pomodoro> {
        vec![
            Pomodoro {
                public_id: "b".into(),
                start_time: "2026-12-02T14:30:00.000Z".into(),
                end_time: None,
                deleted_at: None,
            },
            Pomodoro {
                public_id: "a".into(),
                start_time: "2026-12-01T14:30:00.000Z".into(),
                end_time: Some("2026-12-01T14:55:00.000Z".into()),
                deleted_at: None,
            },
        ]
    }

    fn sample_deleted() -> Vec<Pomodoro> {
        let mut list = sample();
        list[0].deleted_at = Some("2026-12-03T10:00:00.000Z".into());
        list[1].deleted_at = Some("2026-12-04T11:15:00.000Z".into());
        list
    }

    fn rendered(format: OutputFormat, tz: &TimeZone, list: &[Pomodoro]) -> String {
        let mut out = Vec::new();
        render(list, format, false, tz, &mut out).unwrap();
        String::from_utf8(out).unwrap()
    }

    fn rendered_deleted(format: OutputFormat, tz: &TimeZone, list: &[Pomodoro]) -> String {
        let mut out = Vec::new();
        render(list, format, true, tz, &mut out).unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn deleted_csv_adds_a_utc_deleted_at_column() {
        let text = rendered_deleted(OutputFormat::Csv, &TimeZone::UTC, &sample_deleted());
        assert_eq!(
            text,
            "id,start_time,end_time,status,deleted_at\n\
             b,2026-12-02T14:30:00.000Z,,incomplete,2026-12-03T10:00:00.000Z\n\
             a,2026-12-01T14:30:00.000Z,2026-12-01T14:55:00.000Z,completed,2026-12-04T11:15:00.000Z\n"
        );
    }

    #[test]
    fn deleted_json_includes_deleted_at_and_live_json_omits_it() {
        let text = rendered_deleted(OutputFormat::Json, &TimeZone::UTC, &sample_deleted());
        let value: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(value[0]["deleted_at"], "2026-12-03T10:00:00.000Z");
        assert_eq!(value[1]["deleted_at"], "2026-12-04T11:15:00.000Z");

        let text = rendered(OutputFormat::Json, &TimeZone::UTC, &sample());
        let value: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert!(value[0].get("deleted_at").is_none(), "{text}");
    }

    #[test]
    fn deleted_table_shows_a_local_deleted_column() {
        let tz = TimeZone::fixed(jiff::tz::offset(-5));
        let text = rendered_deleted(OutputFormat::Table, &tz, &sample_deleted());
        assert!(text.contains("Deleted"), "{text}");
        assert!(text.contains("2026-12-03 05:00:00"), "{text}");
        assert!(text.contains("2026-12-04 06:15:00"), "{text}");

        let live = rendered(OutputFormat::Table, &tz, &sample());
        assert!(!live.contains("Deleted"), "{live}");
    }

    #[test]
    fn empty_deleted_output_per_format() {
        let tz = TimeZone::UTC;
        assert_eq!(
            rendered_deleted(OutputFormat::Csv, &tz, &[]),
            "id,start_time,end_time,status,deleted_at\n"
        );
        assert_eq!(rendered_deleted(OutputFormat::Json, &tz, &[]).trim(), "[]");
        assert_eq!(
            rendered_deleted(OutputFormat::Table, &tz, &[]),
            "No deleted Pomodoros.\n"
        );
    }

    #[test]
    fn csv_is_utc_and_unlocalized() {
        let text = rendered(OutputFormat::Csv, &TimeZone::UTC, &sample());
        assert_eq!(
            text,
            "id,start_time,end_time,status\n\
             b,2026-12-02T14:30:00.000Z,,incomplete\n\
             a,2026-12-01T14:30:00.000Z,2026-12-01T14:55:00.000Z,completed\n"
        );
    }

    #[test]
    fn json_has_null_end_time_for_incomplete() {
        let text = rendered(OutputFormat::Json, &TimeZone::UTC, &sample());
        let value: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(value[0]["id"], "b");
        assert!(value[0]["end_time"].is_null());
        assert_eq!(value[0]["status"], "incomplete");
        assert_eq!(value[1]["status"], "completed");
    }

    #[test]
    fn empty_output_per_format() {
        let tz = TimeZone::UTC;
        assert_eq!(
            rendered(OutputFormat::Csv, &tz, &[]),
            "id,start_time,end_time,status\n"
        );
        assert_eq!(rendered(OutputFormat::Json, &tz, &[]).trim(), "[]");
        assert_eq!(
            rendered(OutputFormat::Table, &tz, &[]),
            "No Pomodoros recorded yet.\n"
        );
    }

    #[test]
    fn table_shows_local_time_and_localized_status() {
        let tz = TimeZone::fixed(jiff::tz::offset(-5));
        let text = rendered(OutputFormat::Table, &tz, &sample());
        assert!(text.contains("Status"), "{text}");
        assert!(text.contains("2026-12-02 09:30:00"), "{text}");
        assert!(text.contains("2026-12-01 09:55:00"), "{text}");
        assert!(
            text.contains("Completed") && text.contains("Incomplete"),
            "{text}"
        );
        assert!(text.find("2026-12-02").unwrap() < text.find("2026-12-01").unwrap());
    }

    #[test]
    fn parses_accepted_time_forms() {
        assert!(matches!(parse_time_arg("2026-12-01"), Ok(TimeArg::Date(_))));
        assert!(matches!(
            parse_time_arg("2026-12-01T09:30"),
            Ok(TimeArg::Local(_))
        ));
        assert!(matches!(
            parse_time_arg("2026-12-01 09:30:15"),
            Ok(TimeArg::Local(_))
        ));
        assert!(matches!(
            parse_time_arg("2026-12-01T14:30:00Z"),
            Ok(TimeArg::Instant(_))
        ));
        assert!(matches!(
            parse_time_arg("2026-12-01T09:30:00-05:00"),
            Ok(TimeArg::Instant(_))
        ));
    }

    #[test]
    fn rejects_invalid_time() {
        let err = parse_time_arg("yesterday").unwrap_err();
        assert!(err.contains("yesterday"), "{err}");
        assert!(parse_time_arg("2026-13-45").is_err());
    }

    #[test]
    fn date_bounds_cover_whole_local_day() {
        let tz = TimeZone::fixed(jiff::tz::offset(-5));
        let day = parse_time_arg("2026-12-01").unwrap();
        assert_eq!(
            day.resolve(&tz, Bound::Start).unwrap().to_string(),
            "2026-12-01T05:00:00Z"
        );
        assert_eq!(
            day.resolve(&tz, Bound::End).unwrap().to_string(),
            "2026-12-02T05:00:00Z"
        );
        let local = parse_time_arg("2026-12-01T09:30").unwrap();
        assert_eq!(
            local.resolve(&tz, Bound::Start).unwrap().to_string(),
            "2026-12-01T14:30:00Z"
        );
    }
}

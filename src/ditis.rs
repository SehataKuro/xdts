//! DiTiS — the native file of DiTiS (`.ditis`, or `.json`), which holds
//! everything the application knows about a sheet.
//!
//! DiTiS is an open-source digital timesheet for compositing. Its own file is
//! JSON with no header line, as `buildDitisJson` and `loadSheetData` in
//! DiTiS's `js/fileOperations.js` write and read it:
//!
//! ```text
//! {
//!   "version": "1.0",
//!   "sheets": [
//!     {
//!       "name": "Sheet1",
//!       "fps": 24,
//!       "layers": ["A", "B", …],          // column names
//!       "frames": 144,
//!       "framePageSize": 144,
//!       "data": [["1", "1", "2", …], …],  // per column, one value per frame
//!       "insertedFrames": [],
//!       "disabledFrames": []
//!     }
//!   ]
//! }
//! ```
//!
//! Unlike the exchange formats, a column stores **every frame**, not the
//! changes: `"1", "1", "2"` is drawing 1 for two frames, then 2. A column
//! stops at its last value and the list of columns at its last non-empty
//! one. The values are DiTiS's own: a drawing as written, `×` for a frame
//! marked empty, `○` and `●` for the in-between marks, `""` for nothing, and
//! `-`, which older versions wrote to mean "as the frame before". Files from
//! before the column lists (`layers` of `{id, name}` and `data` keyed by
//! frame, then layer id) are read too.
//!
//! # From frames to changes, and back
//!
//! Reading works out the changes the way DiTiS's own XDTS export does
//! (`buildTimesheetTable` in `js/parsers.js`): `×` and `""` are both
//! [`NULL_CELL`], `○` and `●` are [`TICK_1`] and [`TICK_2`], `-` is
//! [`HYPHEN`], and a change is recorded where the value differs from the one
//! before. Writing goes the way DiTiS's import does (`importExchangeTimesheet`)
//! — each value fills the frames up to the next change, [`NULL_CELL`] as `×`
//! and [`HYPHEN`] as the drawing it continues — except that empty frames at
//! the end of a column are left out rather than filled with `×`, as DiTiS
//! itself saves a column, so that a DiTiS file read and written again is the
//! same sheet. A sheet saved as DiTiS creates one comes back byte for byte;
//! one DiTiS imported from XDTS or TDTS comes back with `frames` in a new
//! sheet's place and the `×` that filled a column to its end gone, which is
//! the same sheet to DiTiS.
//!
//! # Everything else
//!
//! A DiTiS sheet's frame rate is [`TimeTable::fps`]. It carries a good deal
//! else this crate does not model — the page size, inserted and disabled rows, notes, and
//! `timesheetSource`, the XDTS or TDTS document a sheet was imported from,
//! which is how DiTiS keeps dialogue, camerawork and colours it has no editor
//! for. All of it is kept as it was read, in [`TimeTable::extra`] and
//! [`Sheet::extra`], and written back into a DiTiS file, and only into one:
//! see [`Sheet::read_from`]. A sheet that did not come from DiTiS is written
//! with its own frame rate where it has one, 24 where it does not, and what
//! a new DiTiS sheet has otherwise (one page, no inserted or disabled rows). DiTiS has only cell columns, so a sheet's dialogue and
//! camerawork fields, and a cell's p1 marks, are not written.
//!
//! # Byte for byte
//!
//! A DiTiS file read and written again is the file it was, byte for byte,
//! whichever way DiTiS made the sheet. Two things make that so, and both
//! are about a sheet read from DiTiS:
//!
//! * A sheet's [`TimeTable::extra`] holds **every** key of the sheet, in the
//!   file's order — the four this crate models (`name`, `frames`, `layers`,
//!   `data`) as well — and the writer goes through them in that order. The
//!   values of those four in the extras are not used for anything but this:
//!   what is written for them comes from the model.
//! * `data` is written back exactly as it was read while the cells are
//!   unchanged — the same length and columns, and the same changes in every
//!   column. That keeps what the changes cannot say: whether an empty frame
//!   was `×` or `""`, a `-` where a drawing goes on. Once a cell is changed
//!   the whole of `data` is written from the model, as above.
//!
//! The extras of the other formats never hold a modelled key, and their
//! writers would not write one twice.

use std::collections::{BTreeMap, HashMap};

use crate::json::{self, Value};
use crate::{
    Error, Format, Sheet, TimeTable, Track, WriteOptions, HYPHEN, NULL_CELL, TICK_1, TICK_2,
};

/// The version a DiTiS file is written with when the sheet did not come
/// from one.
pub const VERSION: &str = "1.0";

/// The marks DiTiS writes in a cell for the symbols.
pub const EMPTY_MARK: &str = "×";
/// ○ in a DiTiS cell.
pub const TICK_1_MARK: &str = "○";
/// ● in a DiTiS cell.
pub const TICK_2_MARK: &str = "●";

/// The sheet keys this crate models. Everything else is kept in the extras.
const SHEET_KEYS: &[&str] = &["name", "frames", "layers", "data"];

/// Whether `text` looks like a DiTiS file: a JSON object with a `sheets`
/// list.
pub fn is_ditis(text: &str) -> bool {
    let t = text.trim_start_matches('\u{feff}').trim_start();
    t.starts_with('{') && t.contains("\"sheets\"")
}

/// Read a DiTiS file. Every sheet in it is a time table.
pub fn from_str(text: &str) -> Result<Sheet, Error> {
    from_value(&json::parse(text.trim_start_matches('\u{feff}'))?)
}

/// Read a DiTiS document already parsed.
pub fn from_value(v: &Value) -> Result<Sheet, Error> {
    let Value::Object(root) = v else {
        return Err(Error::Parse("a DiTiS file is a JSON object".into()));
    };
    let sheets = v
        .get("sheets")
        .and_then(Value::as_array)
        .ok_or_else(|| Error::Parse("a DiTiS file has a \"sheets\" list".into()))?;
    if sheets.is_empty() {
        return Err(Error::Parse("a DiTiS file with no sheets".into()));
    }
    let tables = sheets
        .iter()
        .map(table_from_value)
        .collect::<Result<_, _>>()?;
    Ok(Sheet {
        tables,
        read_from: Some(Format::Ditis),
        extra: root
            .iter()
            .filter(|(k, _)| k != "sheets")
            .cloned()
            .collect(),
        ..Sheet::default()
    })
}

fn table_from_value(v: &Value) -> Result<TimeTable, Error> {
    let Value::Object(m) = v else {
        return Err(Error::Parse("a DiTiS sheet is a JSON object".into()));
    };
    let duration = v
        .get("frames")
        .and_then(Value::as_index)
        .filter(|&n| n > 0)
        .ok_or_else(|| Error::Parse("a DiTiS sheet has no length (\"frames\")".into()))?
        as usize;
    if duration > crate::MAX_FRAMES {
        return Err(crate::xdts::too_long("frames", duration));
    }

    // Column names: a list of names, or, in older files, of {id, name}.
    let layers = v.get("layers").and_then(Value::as_array).unwrap_or(&[]);
    let columns: Vec<String> = layers
        .iter()
        .map(|l| match l {
            Value::Object(_) => l.get("name").map(Value::to_text).unwrap_or_default(),
            other => other.to_text(),
        })
        .collect();
    let ids: Vec<String> = layers
        .iter()
        .enumerate()
        .map(|(i, l)| {
            l.get("id")
                .map(Value::to_text)
                .unwrap_or_else(|| format!("L{}", i + 1))
        })
        .collect();

    // As far as each column has values: see `column_track`.
    let tracks = match v.get("data") {
        Some(Value::Array(cols)) => (0..columns.len())
            .map(|c| {
                column_track(
                    cols.get(c).and_then(Value::as_array).unwrap_or(&[]),
                    duration,
                )
            })
            .collect(),
        // { "1": { "L1": "1" } }: frames from 1, by layer id.
        Some(Value::Object(rows)) => keyed_tracks(rows, &ids, duration),
        _ => vec![Track::default(); columns.len()],
    };

    Ok(TimeTable {
        name: v.get("name").map(Value::to_text).unwrap_or_default(),
        duration,
        columns,
        tracks,
        fps: v
            .get("fps")
            .and_then(Value::as_f64)
            .filter(|f| f.is_finite() && *f > 0.0),
        // Every key, the modelled ones too: see "Byte for byte".
        extra: m.clone(),
        ..TimeTable::default()
    })
}

/// The older keyed `data`, one track per layer id: each row is a frame from
/// 1, holding a value for some of the layers.
fn keyed_tracks(rows: &[(String, Value)], ids: &[String], duration: usize) -> Vec<Track> {
    let mut by_id: HashMap<&str, Vec<usize>> = HashMap::new();
    for (c, id) in ids.iter().enumerate() {
        by_id.entry(id.as_str()).or_default().push(c);
    }
    let mut columns: Vec<BTreeMap<usize, String>> = vec![BTreeMap::new(); ids.len()];
    for (key, row) in rows {
        let Some(f) = key.parse::<usize>().ok().and_then(|f| f.checked_sub(1)) else {
            continue;
        };
        let (true, Value::Object(cells)) = (f < duration, row) else {
            continue;
        };
        for (id, value) in cells {
            for &c in by_id.get(id.as_str()).into_iter().flatten() {
                columns[c].insert(f, value.to_text());
            }
        }
    }
    columns
        .into_iter()
        .map(|col| {
            // Each value, and the empty frame after any gap or after the last
            // one: the frames in between are empty too, and say nothing more.
            let mut frames = Vec::new();
            let mut next = 0;
            for (f, v) in col {
                if f > next {
                    frames.push((next, String::new()));
                }
                frames.push((f, v));
                next = f + 1;
            }
            if next < duration {
                frames.push((next, String::new()));
            }
            track_from_frames(frames.into_iter())
        })
        .collect()
}

/// One column's frames as changes, as DiTiS's XDTS export works them out.
///
/// `values` is `(frame, value)` in frame order. A frame left out is taken to
/// hold what the one before it held, which is only right where that was
/// empty: the callers leave out nothing but runs of empty frames, giving the
/// first of each.
fn track_from_frames(values: impl Iterator<Item = (usize, String)>) -> Track {
    let mut frames = Vec::new();
    let mut previous = NULL_CELL.to_string();
    for (f, v) in values {
        let value = match v.as_str() {
            "-" => HYPHEN,
            "" | EMPTY_MARK => NULL_CELL,
            TICK_1_MARK => TICK_1,
            TICK_2_MARK => TICK_2,
            other => other,
        };
        if value != previous || value == HYPHEN {
            frames.push((f, value.into()));
        }
        if value != HYPHEN {
            previous = value.to_string();
        }
    }
    Track { frames }
}

/// What DiTiS shows for one change point's value, or `None` for a hyphen,
/// which goes on showing what came before.
fn shown(value: &str) -> Option<&str> {
    match value {
        NULL_CELL => Some(EMPTY_MARK),
        HYPHEN => None,
        TICK_1 => Some(TICK_1_MARK),
        TICK_2 => Some(TICK_2_MARK),
        v => Some(v),
    }
}

fn is_blank(v: &str) -> bool {
    v.is_empty() || v == EMPTY_MARK
}

/// How many frames of a column DiTiS saves: up to the empty run it ends
/// with, which it does not save. Worked out from the change points, so that
/// it costs what the sheet holds and not what its duration says.
///
/// A change is applied when [`frames_from_track`] reaches its frame, in list
/// order, so one listed after a later frame takes effect at that later
/// frame; this follows the same rule.
fn column_len(track: &Track, duration: usize) -> usize {
    // What a frame shows is what is left once every change applied at it
    // has been, so the changes are taken a frame at a time.
    let mut shown_blank = true; // what the frames before this one show
    let mut run_start = 0;
    let mut at = 0;
    let mut blank = true;
    for (f, cell) in &track.frames {
        let next = at.max(*f);
        if next >= duration {
            break;
        }
        if next != at {
            if blank && !shown_blank {
                run_start = at;
            }
            shown_blank = blank;
            at = next;
        }
        if let Some(v) = shown(&cell.value) {
            blank = is_blank(v);
        }
    }
    if blank && !shown_blank {
        run_start = at;
    }
    if blank {
        run_start
    } else {
        duration
    }
}

/// One column as the value DiTiS stores on every frame, as far as
/// [`column_len`] says it goes.
fn frames_from_track(track: &Track, len: usize) -> Vec<String> {
    let mut out = Vec::with_capacity(len);
    let mut current = "";
    let mut changes = track.frames.iter().peekable();
    for f in 0..len {
        while let Some((_, cell)) = changes.next_if(|(at, _)| *at <= f) {
            if let Some(v) = shown(&cell.value) {
                current = v;
            }
        }
        out.push(current.to_string());
    }
    out
}

/// The column of an array-form `data` as changes. A column is read as far
/// as it has values and the frame after: every frame past the end of a
/// column is empty, and a run of empty frames is one change at most. So the
/// work is what the file holds, not what its `frames` claims, which a file
/// of a few bytes can make enormous.
fn column_track(col: &[Value], duration: usize) -> Track {
    let end = duration.min(col.len() + 1);
    track_from_frames((0..end).map(|f| (f, col.get(f).map(Value::to_text).unwrap_or_default())))
}

/// The most values the DiTiS writer writes for one document, in all its
/// columns together: ten million.
///
/// DiTiS stores a value on every frame of every column, so its file grows
/// as frames times columns where the exchange formats grow as the changes.
/// A sheet that is long and wide at once — which a small XDTS file can claim
/// to be — would otherwise have every one of those values built in memory
/// before a byte is written. A sheet past this is an [`Error::Unsupported`];
/// it is far past anything DiTiS's own editor shows.
pub const MAX_CELLS: usize = 10_000_000;

/// The document a sheet is written as.
///
/// Fails with [`Error::Unsupported`] for a sheet that would take more than
/// [`MAX_CELLS`] values to write.
pub fn to_value(sheet: &Sheet) -> Result<Value, Error> {
    let own = sheet.read_from == Some(Format::Ditis);
    let mut root = Vec::new();
    let version = own
        .then(|| sheet.extra.iter().find(|(k, _)| k == "version"))
        .flatten()
        .map(|(_, v)| v.clone())
        .unwrap_or_else(|| VERSION.into());
    root.push(("version".to_string(), version));
    let mut budget = MAX_CELLS;
    let sheets = sheet
        .tables
        .iter()
        .enumerate()
        .map(|(i, t)| sheet_value(t, i, own, &mut budget))
        .collect::<Result<Vec<_>, _>>()?;
    root.push(("sheets".to_string(), Value::Array(sheets)));
    if own {
        root.extend(sheet.extra.iter().filter(|(k, _)| k != "version").cloned());
    }
    Ok(Value::Object(root))
}

fn sheet_value(t: &TimeTable, index: usize, own: bool, budget: &mut usize) -> Result<Value, Error> {
    let name = if t.name.is_empty() {
        format!("Sheet{}", index + 1)
    } else {
        t.name.clone()
    };
    let columns = t.columns.len().max(t.tracks.len());
    let layers = Value::Array(
        (0..columns)
            .map(|c| Value::from(t.columns.get(c).cloned().unwrap_or_default()))
            .collect(),
    );
    let data = match data_as_read(t, own) {
        Some(v) => v.clone(),
        None => data_value(t, columns, budget)?,
    };
    let modelled = |key: &str| -> Option<Value> {
        match key {
            "name" => Some(name.clone().into()),
            "frames" => Some(t.duration.into()),
            "layers" => Some(layers.clone()),
            "data" => Some(data.clone()),
            "fps" => t.fps.map(Value::from),
            _ => None,
        }
    };

    // A sheet from DiTiS: its keys, in its order, with the modelled ones
    // filled from the model, and any of those it lacked at the end.
    if own {
        let mut m: Vec<(String, Value)> = t
            .extra
            .iter()
            .map(|(k, v)| (k.clone(), modelled(k).unwrap_or_else(|| v.clone())))
            .collect();
        for key in SHEET_KEYS.iter().chain(&["fps"]) {
            if !m.iter().any(|(k, _)| k == key) {
                m.extend(modelled(key).map(|v| (key.to_string(), v)));
            }
        }
        return Ok(Value::Object(m));
    }

    // Any other sheet: the keys a new DiTiS sheet has, in its order.
    let mut m = vec![("name".to_string(), Value::from(name.clone()))];
    // DiTiS's own default, where the sheet does not say.
    m.push(("fps".into(), t.fps.map_or(24usize.into(), Value::from)));
    m.push(("layers".into(), layers.clone()));
    m.push(("frames".into(), t.duration.into()));
    m.push(("framePageSize".into(), t.duration.into()));
    m.push(("data".into(), data.clone()));
    m.push(("insertedFrames".into(), Value::Array(Vec::new())));
    m.push(("disabledFrames".into(), Value::Array(Vec::new())));
    Ok(Value::Object(m))
}

/// The `data` a sheet read from DiTiS can go back with as it was read, if it
/// can: see "Byte for byte".
fn data_as_read(t: &TimeTable, own: bool) -> Option<&Value> {
    own.then(|| t.extra.iter().find(|(k, _)| k == "data"))
        .flatten()
        .map(|(_, v)| v)
        .filter(|v| unchanged(t, v))
}

/// How many values writing this sheet as DiTiS would build: every frame up
/// to the empty end of every column written from the model. A column that
/// goes back as it was read builds none.
pub(crate) fn values_to_write(sheet: &Sheet) -> usize {
    let own = sheet.read_from == Some(Format::Ditis);
    sheet
        .tables
        .iter()
        .filter(|t| data_as_read(t, own).is_none())
        .map(|t| {
            column_lens(t)
                .iter()
                .fold(0usize, |a, &n| a.saturating_add(n))
        })
        .fold(0usize, usize::saturating_add)
}

fn column_lens(t: &TimeTable) -> Vec<usize> {
    let empty = Track::default();
    let columns = t.columns.len().max(t.tracks.len());
    (0..columns)
        .map(|c| column_len(t.tracks.get(c).unwrap_or(&empty), t.duration))
        .collect()
}

/// `data` written from the model.
fn data_value(t: &TimeTable, columns: usize, budget: &mut usize) -> Result<Value, Error> {
    let empty = Track::default();
    let track = |c: usize| t.tracks.get(c).unwrap_or(&empty);
    let lens = column_lens(t);
    let total = lens.iter().fold(0usize, |a, &n| a.saturating_add(n));
    if total > *budget {
        return Err(Error::Unsupported(format!(
            "DiTiS stores every frame of every column, and this document would need more than {MAX_CELLS} values (sheet {:?}: {} columns of {} frames)",
            t.name, columns, t.duration
        )));
    }
    *budget -= total;
    let mut data: Vec<Value> = (0..columns)
        .map(|c| {
            let values = frames_from_track(track(c), lens[c]);
            Value::Array(values.into_iter().map(Value::from).collect())
        })
        .collect();
    while matches!(data.last(), Some(Value::Array(a)) if a.is_empty()) {
        data.pop();
    }
    Ok(Value::Array(data))
}

/// Whether `data`, as read, still says what the model says: the same
/// changes in every column. Only the column-list form is written back; the
/// older keyed form is always written anew.
fn unchanged(t: &TimeTable, data: &Value) -> bool {
    let Value::Array(cols) = data else {
        return false;
    };
    let columns = t.columns.len().max(t.tracks.len());
    if cols.len() > columns {
        return false;
    }
    let empty = Track::default();
    (0..columns).all(|c| {
        let read = cols.get(c).and_then(Value::as_array).unwrap_or(&[]);
        if read.len() > t.duration {
            return false;
        }
        &column_track(read, t.duration) == t.tracks.get(c).unwrap_or(&empty)
    })
}

/// Write a sheet as a DiTiS file.
///
/// Fails with [`Error::Unsupported`] for a sheet that would take more than
/// [`MAX_CELLS`] values to write; see there.
pub fn to_string(sheet: &Sheet, opts: &WriteOptions) -> Result<String, Error> {
    let v = to_value(sheet)?;
    Ok(if opts.pretty {
        v.to_pretty()
    } else {
        v.to_compact()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Cell;

    fn values(t: &Track) -> Vec<(usize, &str)> {
        t.frames
            .iter()
            .map(|(f, c)| (*f, c.value.as_str()))
            .collect()
    }

    #[test]
    fn every_frame_becomes_the_changes() {
        let t = track_from_frames(
            ["", "1", "1", "-", "2", "×", "○", "○", "", "3"]
                .iter()
                .map(|s| s.to_string())
                .enumerate(),
        );
        assert_eq!(
            values(&t),
            [
                (1, "1"),
                (3, HYPHEN),
                (4, "2"),
                (5, NULL_CELL),
                (6, TICK_1),
                (8, NULL_CELL),
                (9, "3"),
            ]
        );
    }

    #[test]
    fn the_changes_fill_every_frame_and_stop_at_the_last_drawing() {
        let t = Track {
            frames: vec![
                (1, "1".into()),
                (3, HYPHEN.into()),
                (4, NULL_CELL.into()),
                (5, TICK_2.into()),
                (6, "2".into()),
                (7, NULL_CELL.into()),
            ],
        };
        assert_eq!(
            frames_from_track(&t, column_len(&t, 10)),
            ["", "1", "1", "1", "×", "●", "2"]
        );
    }

    /// The writer works a column's length out from its changes instead of
    /// writing every frame and trimming the empty ones off the end. That is
    /// the same answer, for every arrangement of changes, out of order and
    /// on the same frame included.
    #[test]
    fn the_length_is_what_trimming_every_frame_would_leave() {
        // Every frame written, then the empty end trimmed: the old writer.
        fn trimmed(track: &Track, duration: usize) -> Vec<String> {
            let mut out = frames_from_track(track, duration);
            while out.last().is_some_and(|v| is_blank(v)) {
                out.pop();
            }
            out
        }
        let values = ["1", "2", "", NULL_CELL, HYPHEN, TICK_1, TICK_2];
        let mut seed = 0x2545_f491_u64;
        let mut next = |n: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % n as u64) as usize
        };
        for _ in 0..20_000 {
            let duration = next(12);
            let frames = (0..next(6))
                .map(|_| (next(14), Cell::from(values[next(values.len())])))
                .collect();
            let t = Track { frames };
            let want = trimmed(&t, duration);
            assert_eq!(
                column_len(&t, duration),
                want.len(),
                "{t:?} over {duration}"
            );
            assert_eq!(frames_from_track(&t, column_len(&t, duration)), want);
        }
    }

    /// A sheet that is long and wide at once is refused before anything is
    /// built, not written by trying to hold every value at once.
    #[test]
    fn a_sheet_too_big_to_write_is_refused() {
        let wide = TimeTable {
            duration: crate::MAX_FRAMES,
            tracks: vec![
                Track {
                    frames: vec![(0, "1".into())]
                };
                11
            ],
            ..TimeTable::default()
        };
        let sheet = Sheet {
            tables: vec![wide],
            ..Sheet::default()
        };
        assert!(matches!(to_value(&sheet), Err(Error::Unsupported(_))));
    }

    /// Nor does reading a DiTiS file cost what its `frames` claims, when its
    /// columns hold next to nothing.
    #[test]
    fn a_long_empty_sheet_is_read_by_what_it_holds() {
        let layers = vec!["\"A\""; 2000].join(",");
        let text = format!(
            r#"{{"version":"1.0","sheets":[{{"name":"S","frames":{},"layers":[{layers}],"data":[["1"]]}}]}}"#,
            crate::MAX_FRAMES
        );
        let start = std::time::Instant::now();
        let s = from_str(&text).unwrap();
        assert_eq!(s.tables[0].tracks[0].frames.len(), 2);
        assert!(start.elapsed().as_secs() < 5, "took {:?}", start.elapsed());
    }
}

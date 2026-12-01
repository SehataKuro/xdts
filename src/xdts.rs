//! XDTS — "eXchange Digital Time Sheet" (CELSYS with 東映アニメーション, 2018).
//!
//! A UTF-8 text file: the fixed header line [`HEADER`] followed by a JSON
//! document.
//!
//! ```text
//! exchangeDigitalTimeSheet Save Data
//! {
//!   "timeTables": [{
//!     "duration": 72,
//!     "fields": [{ "tracks": [{
//!         "trackNo": 0,
//!         "frames": [ { "data": [{ "id": 0, "values": ["1"] }], "frame": 0 }, ... ] }],
//!       "fieldId": 0 }],
//!     "name": "cut001",
//!     "timeTableHeaders": [{ "names": ["A", "B"], "fieldId": 0 }]
//!   }],
//!   "version": 5,
//!   "header": { "cut": "1", "scene": "1" }
//! }
//! ```
//!
//! (Spaced out here to be read; see below for how it is laid out.)
//!
//! The keys, the layout and the version are what CLIP STUDIO PAINT EX 5.1.5
//! exports: `tests/data/csp_5_1_5_*.xdts` are three of its files, and
//! `tests/csp_5_1_5.rs` checks that each is written back byte for byte. JSON
//! key order carries no meaning, so this is not about being read correctly;
//! it is so a file from here can be diffed against one from the application
//! that reads it.
//!
//! The published schema requires `timeTables` and `version` and makes
//! `header` optional. Inside, `duration` has a minimum of 1, `fieldId` must
//! be 0, 3 or 5, `data[].id` must be 0, and `values` needs at least one
//! element. This crate writes all of that. `header.cut` and `header.scene`
//! are `\d{1,4}`, which files in the wild do not keep to — the sheet in
//! `tests/data/` has `"scene": ""` — and those two go out as the caller has
//! them: see [`header`].
//!
//! # Versions
//!
//! Two versions are published, and `version` is the one key that tells them
//! apart:
//!
//! | version | document | what it adds |
//! |---|---|---|
//! | 5 | *XDTS File Format*, 2018-11-29 | — |
//! | 10 | *XDTS File Format*, 2022-12-06 | camerawork carries the camera position |
//!
//! Nothing else in the schema changed: the 2022 document is the 2018 one with
//! `version` widened to `[5, 10]` and the camerawork field's `values` grown
//! from the direction alone to the direction plus six numbers (position X and
//! Y, magnification percentage, rotation angle, centre X and Y).
//!
//! This crate writes 5 all the same, camera position or not, because that is
//! what CLIP STUDIO PAINT EX 5.1.5 does: its export says `"version": 5` with
//! all seven camerawork values in it. The application that made the format
//! is the reader a sheet most needs to agree with, and 5 is also the version
//! every reader has. See [`version`]. [`from_str`] accepts both, and does
//! not refuse a version it has not heard of. Files saying version 11 exist, but
//! no specification has it. DiTiS's first releases wrote it, with DiTiS's own
//! marks in the cells, and those files are read as DiTiS meant them
//! ([`DITIS_11`]); DiTiS was copying the Toei digital timesheet's export,
//! whose later releases may write 11 too, so any other version 11 file is
//! read as written. The published
//! specifications, the latest dated 2022-12-06, define 5 and 10 and nothing
//! else.
//!
//! All three fields are written: 0 (cells), and 3 (dialogue) and 5
//! (camerawork) where the sheet has them.
//!
//! # Key order and layout
//!
//! The order is CLIP STUDIO PAINT EX 5.1.5's: `timeTables`, `version`,
//! `header`; in a time table `duration`, `fields`, `name`,
//! `timeTableHeaders`; and in a field, a header entry or a frame the
//! contents before the number that identifies them — `tracks` before
//! `fieldId`, `names` before `fieldId`, `data` before `frame` — but in a
//! track `trackNo` before `frames`. TDTS has its own, alphabetical order; see
//! [`crate::tdts`]. Another editor's sample, `synthetic_v5.xdts`, has the same
//! order as the application.
//!
//! [`WriteOptions::pretty`] (the default) is the application's layout: every
//! key and every element on its own line, no indent, no space after the
//! colon, and no newline after the closing brace. Without it the document is
//! one line, as that editor writes it.
//!
//! Tools that assemble XDTS often write another order and layout —
//! `version`, `header`, `timeTables`, the number first everywhere, a
//! two-space indent. This crate wrote that until the 5.1.5 files showed what
//! the application does. Such a document is still read, like any XDTS.
//!
//! # The p1 extension
//!
//! One unofficial extension is carried as well, and it is the one with a
//! reader: `options` on a cell, holding [`crate::OPTION_KEYFRAME`] or
//! [`crate::OPTION_REFERENCEFRAME`], with `subversion: "p1"` on the document
//! to say which extension that is. OpenToonz writes and reads these keys —
//! they are where it keeps a sheet's circled and triangled numbers — and the
//! schema they come from is published at
//! <https://github.com/shun-iwasawa/XDTS-uext>.
//!
//! They are not in the official schema, so a sheet that does not use them is
//! written without either key and remains exactly what a validator expects:
//! see [`subversion`].

use crate::json::{self, Value};
use crate::{
    Cell, Error, Extra, Field, Format, Instruction, Sheet, TimeTable, Track, ValueTrack,
    WriteOptions, FIELD_CAMERA, FIELD_CELL, FIELD_CELL_ALT, FIELD_DIALOG,
};

/// The first line of every XDTS file, which is how one is recognised.
pub const HEADER: &str = "exchangeDigitalTimeSheet Save Data";

/// The 2018 version, and the one this crate writes.
pub const VERSION: u32 = 5;

/// The 2022 version, which is version 5 plus the camera position on a
/// camerawork instruction. Read, and not written: see [`version`].
pub const VERSION_CAMERA: u32 = 10;

/// The version written for this sheet: [`VERSION`], whatever is in it.
///
/// The 2022 specification gives the camera position to version 10, and this
/// used to say 10 for a sheet that had one. CLIP STUDIO PAINT EX 5.1.5 says 5
/// for the same thing — its export has all seven camerawork values under
/// `"version": 5` (`tests/data/csp_5_1_5_camera.xdts`) — and this crate
/// writes what the application writes. The sheet is still taken so that the
/// answer can depend on it again without a change to the signature.
pub fn version(_sheet: &Sheet) -> u32 {
    VERSION
}

/// The `subversion` of the one unofficial extension this crate writes:
/// *Studio Ponoc extended version 1*.
///
/// It adds nothing but [`crate::OPTION_KEYFRAME`] and
/// [`crate::OPTION_REFERENCEFRAME`] on a cell, as an `options` array beside
/// that cell's `values`. OpenToonz reads and writes it — the key it keeps a
/// sheet's circled and triangled numbers in — so this is an extension with a
/// reader, not a guess.
///
/// `subversion` is not in the published schema, and a validator that refuses
/// unknown keys will refuse a file that has it. That is why it is written
/// only for a sheet that uses the marks: see [`subversion`].
pub const SUBVERSION_P1: &str = "p1";

/// `Some(SUBVERSION_P1)` if any cell in this sheet carries an option, and
/// `None` otherwise.
///
/// Like the version, the subversion is a consequence and not a choice. A
/// sheet with no marks on it is the published format and says nothing about
/// any extension; the moment one cell is a key, the file has to admit which
/// extension put it there. This is what OpenToonz does with the same keys.
pub fn subversion(sheet: &Sheet) -> Option<&'static str> {
    sheet
        .tables
        .iter()
        .flat_map(|t| &t.tracks)
        .any(Track::has_options)
        .then_some(SUBVERSION_P1)
}

/// A cut or scene number reduced to what an anchored reading of the schema
/// would take: one to four digits, or nothing.
///
/// This crate does **not** use it — [`header`] writes what the caller has —
/// and it is here for a caller who would rather hand a reader `112` than
/// `C-112`. See [`header`] for why that is the caller's decision and not
/// this crate's.
pub fn header_number(text: &str) -> String {
    if text.len() <= 4 && text.bytes().all(|b| b.is_ascii_digit()) {
        return text.to_string();
    }
    let digits: String = text.chars().filter(char::is_ascii_digit).collect();
    if digits.is_empty() || digits.len() > 4 {
        String::new()
    } else {
        digits
    }
}

/// One `frames[]` entry. `values` is the whole list the field's instruction
/// takes: one string for a cell, up to two for dialogue, up to seven for a
/// camera move in version 10. `options` is the p1 extension's, and is left
/// out when there is none, which is every sheet the published format can
/// describe.
pub(crate) fn frame_entry(
    frame: usize,
    values: &[String],
    options: &[String],
    font_color: Option<u32>,
) -> Value {
    let mut data = Value::obj();
    // TDTS puts the colour before the instruction type; its keys are in
    // alphabetical order, which is the order its files have them in.
    if let Some(c) = font_color {
        data = data.with("fontColorId", c);
    }
    data = data.with("id", 0u32);
    if !options.is_empty() {
        data = data.with(
            "options",
            Value::Array(options.iter().map(|o| Value::from(o.as_str())).collect()),
        );
    }
    let values: Vec<Value> = values.iter().map(|v| Value::from(v.as_str())).collect();
    // The schema asks for at least one value, and a frame with nothing in it
    // has no business being a change point.
    let data = Value::Array(vec![data.with("values", Value::Array(values))]);
    // Both formats put the frame number after what is on it: a saved TDTS
    // because `data` sorts before `frame`, an exported XDTS because that is
    // the order it has.
    Value::obj().with("data", data).with("frame", frame)
}

/// The `tracks[]` of one field, numbered from the bottom layer up.
pub(crate) fn field_tracks<'a>(frames: impl Iterator<Item = Vec<Value>> + 'a, d: Dialect) -> Value {
    Value::Array(
        frames
            .enumerate()
            .map(|(i, frames)| {
                let frames = Value::Array(frames);
                if d.number_first {
                    Value::obj().with("trackNo", i).with("frames", frames)
                } else {
                    Value::obj().with("frames", frames).with("trackNo", i)
                }
            })
            .collect(),
    )
}

/// One XDTS `timeTableHeaders[]` entry: the column names, then the field
/// they belong to, as CLIP STUDIO PAINT EX exports it. (TDTS writes its own,
/// `fieldId` first.)
fn header_entry(id: u32, names: Value) -> Value {
    Value::obj().with("names", names).with("fieldId", id)
}

/// What one format writes that the other does not.
///
/// The marks are XDTS's p1 extension and nothing says the application behind
/// TDTS knows the key; the colours are TDTS's and are not in the XDTS schema.
/// Each writer states which it has rather than passing a bare flag around.
#[derive(Clone, Copy)]
pub(crate) struct Dialect {
    pub options: bool,
    pub font_colors: bool,
    /// Whether a track's number comes before its frames.
    ///
    /// A sheet exported by CLIP STUDIO PAINT EX has `trackNo` before
    /// `frames`, while a saved TDTS has its keys in alphabetical order
    /// throughout, which puts `frames` first. A frame's number comes after
    /// its `data` in both, and is not decided here.
    ///
    /// JSON does not care about any of this. Being able to diff a sheet from
    /// here against one an application saved is the whole point of matching
    /// either.
    pub number_first: bool,
}

pub(crate) const XDTS_DIALECT: Dialect = Dialect {
    options: true,
    font_colors: false,
    number_first: true,
};

pub(crate) const TDTS_DIALECT: Dialect = Dialect {
    options: false,
    font_colors: true,
    number_first: false,
};

/// The cell field's frame entries, one list per column.
pub(crate) fn cell_frames<'a>(
    t: &'a TimeTable,
    d: Dialect,
) -> impl Iterator<Item = Vec<Value>> + 'a {
    t.tracks.iter().map(move |tr| {
        tr.frames
            .iter()
            .map(|(f, c)| {
                let marks: &[String] = if d.options { &c.options } else { &[] };
                let color = d.font_colors.then_some(c.font_color);
                frame_entry(*f, std::slice::from_ref(&c.value), marks, color)
            })
            .collect()
    })
}

/// A dialogue or camerawork field's frame entries, one list per column.
pub(crate) fn value_frames<'a>(f: &'a Field, d: Dialect) -> impl Iterator<Item = Vec<Value>> + 'a {
    // A line or a camera move has no marks, and in TDTS has a colour.
    f.tracks.iter().map(move |tr| {
        tr.frames
            .iter()
            .map(|(fr, i)| {
                let color = d.font_colors.then_some(i.font_color);
                frame_entry(*fr, &i.values, &[], color)
            })
            .collect()
    })
}

/// The keys of `obj` that are not in `known`, in the order the file has them.
///
/// `known` is exactly the keys the writer for that format writes out of the
/// model, so that whatever is not one of them is kept and goes back. A key
/// this crate reads but that format's writer does not write — `direction` in
/// an XDTS file, say — is kept as well, for that reason.
pub(crate) fn extra_of(obj: &Value, known: &[&str]) -> Extra {
    match obj {
        Value::Object(m) => m
            .iter()
            .filter(|(k, _)| !known.contains(&k.as_str()))
            .cloned()
            .collect(),
        _ => Vec::new(),
    }
}

/// `obj` with each key in `extra` that it does not already have, at the end.
/// A key the writer wrote from the model wins over one kept from the file.
pub(crate) fn with_extra(mut obj: Value, extra: &[(String, Value)]) -> Value {
    if let Value::Object(m) = &mut obj {
        for (k, v) in extra {
            if !m.iter().any(|(key, _)| key == k) {
                m.push((k.clone(), v.clone()));
            }
        }
    }
    obj
}

/// The keys of each object an XDTS writer writes out of the model; see
/// [`extra_of`].
pub(crate) struct Keys {
    pub root: &'static [&'static str],
    pub header: &'static [&'static str],
    pub table: &'static [&'static str],
}

pub(crate) const XDTS_KEYS: Keys = Keys {
    root: &["timeTables", "version", "subversion", "header"],
    header: &["cut", "scene"],
    table: &[
        "duration",
        "fields",
        "name",
        "operatorName",
        "timeTableHeaders",
    ],
};

fn field(id: u32, tracks: Value) -> Value {
    // An exported XDTS names the field after the tracks in it.
    Value::obj().with("tracks", tracks).with("fieldId", id)
}

fn names(columns: &[String]) -> Value {
    Value::Array(columns.iter().map(|n| Value::from(n.as_str())).collect())
}

fn time_table(t: &TimeTable, sheet: &Sheet) -> Value {
    // Field 0 is always there; the other two are written only where the sheet
    // has something to put in them, so a cells-only sheet is byte for byte
    // what it was before this crate could carry the rest.
    let mut fields = vec![field(
        FIELD_CELL,
        field_tracks(cell_frames(t, XDTS_DIALECT), XDTS_DIALECT),
    )];
    let mut headers = vec![header_entry(FIELD_CELL, names(&t.columns))];
    for (id, f) in [(FIELD_DIALOG, &t.dialogue), (FIELD_CAMERA, &t.camera)] {
        if f.is_empty() {
            continue;
        }
        fields.push(field(
            id,
            field_tracks(value_frames(f, XDTS_DIALECT), XDTS_DIALECT),
        ));
        headers.push(header_entry(id, names(&f.columns)));
    }
    // Fields this crate does not read go back as the file had them, after the
    // ones it writes, as the keys it does not know do.
    if sheet.read_from == Some(Format::Xdts) {
        fields.extend(t.extra_fields.iter().cloned());
        headers.extend(t.extra_headers.iter().cloned());
    }
    let mut v = Value::obj()
        // The schema asks for at least one frame.
        .with("duration", t.duration.max(1))
        .with("fields", Value::Array(fields))
        .with("name", t.name.as_str())
        .with("timeTableHeaders", Value::Array(headers));
    // Not in the published schema and not written by every application, but
    // an unknown key is accepted and the alternative is dropping a name the
    // caller has in hand. Left out entirely when there is none, so a sheet
    // with no operator is byte for byte what the schema describes. No sheet
    // seen in the wild has it, so its place here is this crate's own choice:
    // last, where there is no key of the application's own to displace.
    if !sheet.operator.is_empty() {
        v = v.with("operatorName", sheet.operator.as_str());
    }
    if sheet.read_from == Some(Format::Xdts) {
        with_extra(v, &t.extra)
    } else {
        v
    }
}

/// The cut and scene numbers, written as the caller has them.
///
/// The schema says both are `\d{1,4}`, and this crate used to reduce anything
/// else to its digits — `C-112` to `112` — or to the empty string. That was
/// wrong twice over.
///
/// A JSON Schema `pattern` is a search and not an anchored match, so
/// `C-112` and `12345` both satisfy `\d{1,4}` as written: the reduction threw
/// away values that were already valid. And for the one kind of value that
/// genuinely cannot conform, a number with no digits in it at all, the empty
/// string does not conform either — `""` does not match `\d{1,4}` — so the
/// reduction bought nothing there and lost the number as well. The sheet this
/// crate is checked against has `"scene": ""`, which is to say the
/// application writes a value its own pattern refuses.
///
/// What is left is a choice between handing a stricter-than-specified reader
/// something it may refuse, and silently changing a cut number. A refusal is
/// visible and can be fixed; a quietly rewritten number is the kind of thing
/// this crate exists because of. So the value goes out as it came in, and
/// [`header_number`] is there for a caller who wants the other behaviour.
pub fn header(sheet: &Sheet) -> Value {
    Value::obj()
        .with("cut", sheet.cut.as_str())
        .with("scene", sheet.scene.as_str())
}

/// The whole document, ready to be written, at the version this sheet
/// needs.
pub fn to_value(sheet: &Sheet) -> Value {
    let tables: Vec<Value> = sheet.tables.iter().map(|t| time_table(t, sheet)).collect();
    // The order a sheet exported by CLIP STUDIO PAINT EX 5.1.5 has: the
    // sheets, the version, then the header. This is not alphabetical and not
    // the order the specification lists the properties in; it is what the
    // file has.
    let mut v = Value::obj()
        .with("timeTables", Value::Array(tables))
        .with("version", version(sheet));
    // No file that has one has been seen, so this is where the extension's
    // own document appends it: after the version it extends.
    if let Some(sub) = subversion(sheet) {
        v = v.with("subversion", sub);
    }
    // Keys this crate does not model go back where they came from, at the end
    // of their object: there is no order to put them in but the file's own,
    // and XDTS's is not alphabetical.
    if sheet.read_from == Some(Format::Xdts) {
        v = v.with("header", with_extra(header(sheet), &sheet.header_extra));
        with_extra(v, &sheet.extra)
    } else {
        v.with("header", header(sheet))
    }
}

/// The whole file: the header line, then the JSON, with no newline after
/// it — CLIP STUDIO PAINT EX 5.1.5 ends the file at the closing brace.
pub fn to_string(sheet: &Sheet, opts: &WriteOptions) -> String {
    let v = to_value(sheet);
    let body = if opts.pretty {
        v.to_lines()
    } else {
        v.to_compact()
    };
    format!("{HEADER}\n{body}")
}

/// The `names` of one `timeTableHeaders[]` entry, or nothing if it is not the
/// field asked for.
fn header_names(h: &Value, id: u32) -> Option<Vec<String>> {
    if h.get("fieldId").and_then(|f| f.as_f64()) != Some(id as f64) {
        return None;
    }
    Some(
        h.get("names")
            .and_then(|n| n.as_array())
            .unwrap_or(&[])
            .iter()
            .map(|n| n.to_text())
            .collect(),
    )
}

/// One decoded column before it is given to a field: `(frame, values,
/// options, fontColorId)` per change point, since the last two belong to a
/// cell and the other two fields have no use for them.
type Column = Vec<(usize, Vec<String>, Vec<String>, u32)>;

/// One field's columns, in track order, with the highest frame number seen.
///
/// `trackNo` is what orders the columns, not the order the array has them in,
/// because that is what the column names are indexed by.
fn tracks_of(tt: &Value, id: u32) -> Result<(Vec<Column>, usize), Error> {
    let mut decoded: Vec<(usize, Column)> = Vec::new();
    let mut max_frame = 0;
    for field in tt.get("fields").and_then(|f| f.as_array()).unwrap_or(&[]) {
        if field.get("fieldId").and_then(|f| f.as_f64()) != Some(id as f64) {
            continue;
        }
        for tr in field
            .get("tracks")
            .and_then(|t| t.as_array())
            .unwrap_or(&[])
        {
            let no = tr
                .get("trackNo")
                .and_then(|n| n.as_index())
                .map_or(decoded.len(), |n| n as usize);
            let mut frames = Vec::new();
            for fr in tr.get("frames").and_then(|f| f.as_array()).unwrap_or(&[]) {
                // A frame that is not a whole number from zero up is not a
                // frame, and the entry is skipped rather than guessed at.
                let Some(f) = fr.get("frame").and_then(|f| f.as_index()) else {
                    continue;
                };
                let f = f as usize;
                if f > crate::MAX_FRAMES {
                    return Err(too_long("frame", f));
                }
                let data = fr
                    .get("data")
                    .and_then(|d| d.as_array())
                    .and_then(|d| d.first());
                let font_color = data
                    .and_then(|d| d.get("fontColorId"))
                    .and_then(|c| c.as_index())
                    .unwrap_or(0);
                let strings = |key: &str| -> Vec<String> {
                    data.and_then(|d| d.get(key))
                        .and_then(|v| v.as_array())
                        .unwrap_or(&[])
                        .iter()
                        .map(|v| v.to_text())
                        .collect()
                };
                max_frame = max_frame.max(f);
                // `options` is the p1 extension's and is simply absent from a
                // file that does not use it.
                frames.push((f, strings("values"), strings("options"), font_color));
            }
            frames.sort_by_key(|(f, ..)| *f);
            decoded.push((no, frames));
        }
    }
    decoded.sort_by_key(|d| d.0);
    Ok((decoded.into_iter().map(|(_, t)| t).collect(), max_frame))
}

/// One field, with its column names.
fn field_from_value(tt: &Value, id: u32) -> Result<(Field, usize), Error> {
    let columns = tt
        .get("timeTableHeaders")
        .and_then(|h| h.as_array())
        .unwrap_or(&[])
        .iter()
        .find_map(|h| header_names(h, id))
        .unwrap_or_default();
    let (decoded, max_frame) = tracks_of(tt, id)?;
    // Dialogue and camerawork have no marks on them, so the options go no
    // further here; the colour does, as it does for a cell.
    let tracks = decoded
        .into_iter()
        .map(|frames| ValueTrack {
            frames: frames
                .into_iter()
                .map(|(f, values, _, font_color)| (f, Instruction { values, font_color }))
                .collect(),
        })
        .collect();
    Ok((Field { columns, tracks }, max_frame))
}

/// The cell field, whose change points are single values with the marks on
/// them.
fn cells_from_value(tt: &Value, id: u32) -> Result<(Vec<Track>, usize), Error> {
    let (decoded, max_frame) = tracks_of(tt, id)?;
    let tracks = decoded
        .into_iter()
        .map(|frames| Track {
            frames: frames
                .into_iter()
                .map(|(f, mut values, options, font_color)| {
                    // A cell holds one value; anything past the first is not
                    // something the format puts in this field.
                    let value = if values.is_empty() {
                        String::new()
                    } else {
                        values.swap_remove(0)
                    };
                    (
                        f,
                        Cell {
                            value,
                            options,
                            font_color,
                        },
                    )
                })
                .collect(),
        })
        .collect();
    Ok((tracks, max_frame))
}

/// A count: a whole number from zero up, or nothing.
fn count(tt: &Value, key: &str) -> usize {
    tt.get(key).and_then(|v| v.as_index()).unwrap_or(0) as usize
}

/// Decode one `timeTables[]` entry, all three fields of it.
///
/// Cells become [`Track`]s of [`Cell`]s, since one change point is one value
/// there, with the p1 marks on it where a file has them; dialogue and
/// camerawork keep the whole list the file gave, which for camerawork in a
/// version 10 file is the camera position as well as the direction.
///
/// Keys it does not model go into [`TimeTable::extra`], judged against the
/// keys an XDTS writer writes, and fields it does not model into
/// [`TimeTable::extra_fields`]. Fails on a frame count or frame number past
/// [`crate::MAX_FRAMES`].
pub fn time_table_from_value(tt: &Value) -> Result<TimeTable, Error> {
    time_table_from_value_with(tt, XDTS_KEYS.table, false)
}

/// The `fieldId` of a `fields[]` or `timeTableHeaders[]` entry, if it is a
/// whole number this crate could have a model for.
fn field_id(entry: &Value) -> Option<u32> {
    entry.get("fieldId").and_then(|f| f.as_index())
}

/// The entries of `tt[key]` whose field is not one of `read`, whole.
fn unread_entries(tt: &Value, key: &str, read: &[u32]) -> Vec<Value> {
    tt.get(key)
        .and_then(|f| f.as_array())
        .unwrap_or(&[])
        .iter()
        .filter(|e| !field_id(e).is_some_and(|id| read.contains(&id)))
        .cloned()
        .collect()
}

/// [`time_table_from_value`], with the time table keys of the format being
/// read, so that what counts as unknown is judged against the right writer,
/// and whether that format has a second cell column (TDTS does, XDTS does
/// not).
pub(crate) fn time_table_from_value_with(
    tt: &Value,
    known: &[&str],
    has_alt_cells: bool,
) -> Result<TimeTable, Error> {
    let duration = tt.get("duration").and_then(|d| d.as_index()).unwrap_or(0) as usize;
    if duration > crate::MAX_FRAMES {
        return Err(too_long("duration", duration));
    }
    // TDTS has two cell columns and shows the other one where it has
    // anything in it. In XDTS a field 4 is a field it does not have, and is
    // kept as one.
    let mut cell_field = FIELD_CELL;
    let (mut tracks, mut cell_end) = cells_from_value(tt, FIELD_CELL)?;
    if has_alt_cells {
        let (alt, alt_end) = cells_from_value(tt, FIELD_CELL_ALT)?;
        if alt.iter().any(|t| !t.frames.is_empty()) {
            (cell_field, tracks, cell_end) = (FIELD_CELL_ALT, alt, alt_end);
        }
    }
    let read = [cell_field, FIELD_DIALOG, FIELD_CAMERA];
    let columns = tt
        .get("timeTableHeaders")
        .and_then(|h| h.as_array())
        .unwrap_or(&[])
        .iter()
        .find_map(|h| header_names(h, cell_field))
        .unwrap_or_default();
    let (dialogue, dialogue_end) = field_from_value(tt, FIELD_DIALOG)?;
    let (camera, camera_end) = field_from_value(tt, FIELD_CAMERA)?;
    let max_frame = duration.max(cell_end).max(dialogue_end).max(camera_end);
    Ok(TimeTable {
        extra_fields: unread_entries(tt, "fields", &read),
        extra_headers: unread_entries(tt, "timeTableHeaders", &read),
        name: tt.get("name").map(|n| n.to_text()).unwrap_or_default(),
        duration: if duration > 0 { duration } else { max_frame },
        columns,
        tracks,
        cell_field,
        dialogue,
        camera,
        // Set by the readers, which know which format's keys are which, and
        // by the TDTS reader, which is the only place a sheet has a history
        // or a `timeSheets[]` entry to be read out of.
        extra: extra_of(tt, known),
        sheet_extra: Vec::new(),
        revisions: Vec::new(),
        // TDTS keys, read here because both formats' time tables are decoded
        // by this one function. XDTS has none of them and simply has none.
        color: tt.get("color").and_then(|c| c.as_index()).unwrap_or(0),
        direction: tt.get("direction").map(|d| d.to_text()).unwrap_or_default(),
        head_dummy: count(tt, "headDummykomas"),
        foot_dummy: count(tt, "footDummykomas"),
    })
}

/// The error for a frame count or a frame number past [`crate::MAX_FRAMES`].
pub(crate) fn too_long(what: &str, n: usize) -> Error {
    Error::Parse(format!(
        "{what} {n} is past the {} frames this crate reads",
        crate::MAX_FRAMES
    ))
}

/// A sheet with its header filled in and no time tables yet.
///
/// `episode` is a TDTS key. Reading it here costs nothing and means the one
/// decoder serves both formats.
pub(crate) fn sheet_from_header(v: &Value) -> Sheet {
    let mut sheet = Sheet::default();
    if let Some(h) = v.get("header") {
        sheet.cut = h.get("cut").map(|c| c.to_text()).unwrap_or_default();
        sheet.scene = h.get("scene").map(|c| c.to_text()).unwrap_or_default();
        sheet.episode = h.get("episode").map(|c| c.to_text()).unwrap_or_default();
    }
    sheet
}

/// The `operatorName` on a time table, which is where both formats keep it.
pub(crate) fn operator_of(tt: &Value) -> String {
    tt.get("operatorName")
        .map(|o| o.to_text())
        .unwrap_or_default()
}

/// Decode a document body. Shared with [`crate::tdts`], whose time tables
/// have the same shape inside their wrapper.
pub fn from_value(v: &Value) -> Result<Sheet, Error> {
    from_value_as(v, Format::Xdts, &XDTS_KEYS)
}

/// [`from_value`] for either format, given that format's keys: a version 5
/// TDTS has this shape too.
pub(crate) fn from_value_as(v: &Value, format: Format, keys: &Keys) -> Result<Sheet, Error> {
    let mut sheet = sheet_from_header(v);
    let tables = v
        .get("timeTables")
        .and_then(|t| t.as_array())
        .ok_or_else(|| Error::Parse("no timeTables".into()))?;
    if let Some(first) = tables.first() {
        sheet.operator = operator_of(first);
    }
    sheet.tables = tables
        .iter()
        .map(|tt| time_table_from_value_with(tt, keys.table, format == Format::Tdts))
        .collect::<Result<_, _>>()?;
    if format == Format::Xdts && is_ditis_11(v) {
        sheet.tables.iter_mut().for_each(read_as_ditis_11);
    }
    sheet.read_from = Some(format);
    sheet.extra = extra_of(v, keys.root);
    if let Some(h) = v.get("header") {
        sheet.header_extra = extra_of(h, keys.header);
    }
    Ok(sheet)
}

/// The version DiTiS's first releases wrote on XDTS (295b38e, 2026-02-22, to
/// cef38d4, 2026-10-12), which no published specification has. DiTiS's own
/// notes now call it DiTiS's own and write 5 or 10 instead.
///
/// It may not be DiTiS's alone. That writer's null keys (`comas`, `komas`,
/// `tableHeader`, `tableHeaders`, `timeLineHeaders`, `timeTableData`) are
/// exactly the ones the Toei digital timesheet's own XDTS export carries
/// (v2.45.0, `incoming/tdts/`), so DiTiS was copying that application's
/// files, and a later release of it (3.x) may write 11 itself. v2.45.0 writes
/// 10. So only a version 11 file DiTiS can be told by is read as below: one
/// with `"free": []`, an array, which is how that writer wrote it, where the
/// Toei application writes `"free": {}`. Any other version 11 file is read
/// as written, as every other version is.
///
/// That writer (`generateXdtsData` in its `js/parsers.js`) put DiTiS's own
/// value on every frame that had one: a change point on every frame, the
/// drawing repeated, and its own marks as they are — `×` for empty, `○` and
/// `●` for the in-betweens, `-` for "as before" — where the format has its
/// symbols. Read today, DiTiS turns those marks into the symbols when it
/// writes the file again (`encodeTimesheetValue`). So this crate reads such
/// a file as DiTiS does: the marks are the symbols they stand for, and a
/// frame that only repeats the one before is no change.
pub const DITIS_11: u32 = 11;

/// Whether this document is DiTiS's early version 11: that version, and
/// `free` as the array that writer put there. See [`DITIS_11`].
fn is_ditis_11(v: &Value) -> bool {
    v.get("version").and_then(|n| n.as_index()) == Some(DITIS_11)
        && matches!(v.get("free"), Some(Value::Array(_)))
}

/// A version 11 time table as DiTiS meant it; see [`DITIS_11`].
fn read_as_ditis_11(t: &mut TimeTable) {
    for track in &mut t.tracks {
        let mut previous: Option<String> = None;
        track.frames.retain_mut(|(_, cell)| {
            let symbol = match cell.value.as_str() {
                "×" => Some(crate::NULL_CELL),
                "○" => Some(crate::TICK_1),
                "●" => Some(crate::TICK_2),
                "-" => Some(crate::HYPHEN),
                _ => None,
            };
            if let Some(s) = symbol {
                cell.value = s.to_string();
            }
            let repeat = cell.value != crate::HYPHEN
                && cell.options.is_empty()
                && previous.as_deref() == Some(cell.value.as_str());
            if cell.value != crate::HYPHEN {
                previous = Some(cell.value.clone());
            }
            !repeat
        });
    }
}

/// Read an XDTS file, with or without a BOM.
///
/// Any version is accepted, including one this crate has not heard of:
/// the time tables are the same shape. A version 11 file from DiTiS's early
/// releases is read as DiTiS meant it; see [`DITIS_11`]. Fails if the first line is not
/// [`HEADER`], or there are no time tables.
pub fn from_str(text: &str) -> Result<Sheet, Error> {
    let text = text.trim_start_matches('\u{feff}');
    let (first, body) = text.split_once('\n').unwrap_or((text, ""));
    if first.trim() != HEADER {
        return Err(Error::Parse(format!("expected header line {HEADER:?}")));
    }
    from_value(&json::parse(body)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A cut number goes out as it came in. `C-112` is what someone wrote on
    /// the sheet, and it is not this crate's to shorten.
    #[test]
    fn the_header_numbers_are_the_callers_own() {
        for raw in ["", "12", "0001", "C-112", "no.3", "12345", "カット"] {
            let h = header(&Sheet {
                cut: raw.into(),
                scene: raw.into(),
                ..Sheet::default()
            });
            assert_eq!(h.get("cut").unwrap().to_text(), raw, "{raw:?}");
            assert_eq!(h.get("scene").unwrap().to_text(), raw, "{raw:?}");
        }
    }

    /// The reduction a caller can ask for instead. `""` is in here as the
    /// reason the writer no longer does this by itself: it does not match
    /// `\d{1,4}` any more than `カット` does, so turning one into the other
    /// buys no conformance and loses the number.
    #[test]
    fn header_number_reduces_what_it_can_and_empties_the_rest() {
        for (raw, want) in [
            ("", ""),
            ("12", "12"),
            ("0001", "0001"),
            ("C-112", "112"),
            ("no.3", "3"),
            ("12345", ""),
            ("カット", ""),
        ] {
            assert_eq!(header_number(raw), want, "{raw:?}");
        }
    }

    #[test]
    fn an_empty_sheet_still_says_one_frame() {
        let t = time_table(&TimeTable::default(), &Sheet::default());
        assert_eq!(t.get("duration").and_then(|d| d.as_f64()), Some(1.0));
    }
}

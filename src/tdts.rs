//! TDTS — the native format of 東映アニメーション デジタルタイムシート.
//!
//! A UTF-8 text file with no BOM: the fixed header line [`HEADER`] followed
//! by JSON, LF line endings, four spaces to a level. Reading accepts CRLF
//! and a BOM as well.
//!
//! ```text
//! toeiDigitalTimeSheet Save Data
//! { "timeSheets": [ { "free": {}, "header": {...}, "timeTables": [...] } ], "version": 10 }
//! ```
//!
//! There is no published specification. What is written here was read off a
//! sheet the application itself saved: `tests/data/saved_v10.tdts` is that
//! shape, holding none of that sheet's contents, and `tests/formats.rs`
//! checks this crate's output against it key for key and reads it back byte
//! for byte.
//!
//! It is close to XDTS but **not** XDTS with a different header line:
//!
//! | | XDTS | TDTS |
//! |---|---|---|
//! | `version` | 5 or 10 | **10** |
//! | sheets | `timeTables` at the top | wrapped in **`timeSheets`**, beside a **`free`** |
//! | written as | LF, two spaces | LF, **four spaces** |
//! | `data[]` | `id`, `values` | plus **`fontColorId`** |
//! | `timeTableHeaders` | only the fields written | **every field 0..5** |
//! | sheet header | `cut`, `scene` | plus `episode`, `showHeadDummy`, `timeTableFontColors`, `workSlip` |
//! | time table | `duration`, `name`, `fields`, `timeTableHeaders` | plus `color`, `direction`, `headDummykomas`, `footDummykomas` |
//!
//! Version 5 is the older form, with `timeTables` at the top level and no
//! wrapper, so `timeSheets` carrying `version: 5` is a shape no reader
//! expects. [`from_str`] accepts both, and [`version`] says what is written
//! back: the version a file was read with, where that shape can be written.
//!
//! Two of those keys are worth a note, because this crate had them wrong
//! until a saved sheet turned up. It wrote `showHeaderDummy`, which no saved
//! sheet has — the key is `showHeadDummy`, the head of the sheet, as
//! `headDummykomas` counts its dummy frames — and it wrote a `books`, which
//! no saved sheet has either. Both came from following another editor's
//! sample file as though it were the format.
//!
//! # Cuts and sheets
//!
//! Each `timeSheets[]` entry is a **cut**: the cut the file was made for,
//! and one more for each 兼用カット (a cut sharing the sheet) added with
//! タイムシート → 兼用カット追加. Each has its own header and `free`.
//!
//! The `timeTables` inside one entry are **that cut's sheets**: the tabs the
//! application shows as sheet1, sheet2, …, each added with the tab bar's `+`.
//! Every one of them is a sheet in its own right, which the application
//! edits and exports to XDTS alike — the export writes whichever tab is
//! showing — and keeps in the order of the tabs. Saving the file again adds
//! nothing to either list.
//!
//! So [`from_str`] reads every time table of every entry into
//! [`Sheet::tables`], in file order, and notes in [`TimeTable::cut_index`]
//! which entry it came from; [`to_value`] writes one entry per run of tables
//! with the same `cut_index`. A sheet from a format with one cut to a file is
//! one cut, with all its tables as its tabs.
//!
//! This was checked against the application itself (v2.45.0): the files in
//! `incoming/tdts/kenyou/` were saved with cuts and tabs added, and
//! `tests/data/tabs_v10.tdts` is one of them. An earlier version of this
//! crate followed a third party's notes and read the tabs before the last as
//! earlier revisions of it, which turned every tab but one into history.
//!
//! The sheet's `direction` — the written instruction above the columns — and
//! the time table's own `name` are kept as they were read. Writing a fixed
//! empty string and a sheet number in their place is how a real sheet loses
//! its camerawork note by passing through a converter.
//!
//! Cell data goes in field 0, exactly as in XDTS, and the dialogue and
//! camerawork fields are written where the sheet has them. The application
//! has two cell columns: CLIP STUDIO PAINT's Ver.1.13.0 release notes say it
//! gained a 動画欄 (CELL column) beside its ACTION column. A converter whose
//! TDTS column ids this crate was checked against calls field 0 ACTION and
//! field 4 CELL, and says the application shows field 4 in preference to
//! field 0 where both have data. So a sheet is read from field 4 when that
//! column has anything in it and from field 0 otherwise, and is written back
//! to the column it came from; a new sheet goes in field 0, which is where
//! the sheet in `tests/data/` has its cells. The column not read is kept
//! whole in [`TimeTable::extra_fields`] and written back too: a sheet with
//! cells in both is someone's ACTION column and someone's CELL column, and
//! saving it again must not empty either. That the CELL column is field 4
//! is not official, and `tests/data/` has nothing in field 4, so the tests
//! for it are built by hand.
//!
//! The p1 extension's `options` and `subversion` are XDTS's, and nothing says
//! the application behind TDTS knows those keys, so a cell's marks are left
//! out here rather than written into a file that may be refused for having
//! them.
//!
//! Fields this crate has no model for — 1 and 2, and whichever cell column
//! the cells are not in — go back as the file had them where the sheet was
//! read from TDTS, and otherwise as the empty structure the application
//! saves, as the work slip does: a file without them is not the format.

use crate::json::{self, Value};
use crate::xdts;
use crate::{
    Error, Format, Process, Sheet, TimeTable, Work, WorkSlip, WorkTrack, WriteOptions,
    FIELD_CAMERA, FIELD_CELL, FIELD_CELL_ALT, FIELD_DIALOG,
};

/// The first line of every TDTS file, which is how one is recognised.
pub const HEADER: &str = "toeiDigitalTimeSheet Save Data";

/// The version a sheet saved by the application carries, and what this crate
/// writes. See the module note on why this is not XDTS's 5.
pub const VERSION: u32 = 10;

/// The indent a sheet saved by the application has, in spaces per level.
const INDENT: usize = 4;

/// The keys of each object this crate's TDTS writer writes out of the model.
/// Anything else a file has is kept and written back; see [`xdts::extra_of`].
/// `free` is not among them: this crate writes it empty, and keeps whatever
/// a file had in it.
const ROOT_KEYS: &[&str] = &["timeSheets", "version"];
const SHEET_KEYS: &[&str] = &["header", "timeTables"];
const HEADER_KEYS: &[&str] = &[
    "cut",
    "episode",
    "scene",
    "showHeadDummy",
    "timeTableFontColors",
    "workSlip",
];
const SLIP_KEYS: &[&str] = &["memo", "processes", "works"];
const TABLE_KEYS: &[&str] = &[
    "color",
    "direction",
    "duration",
    "fields",
    "footDummykomas",
    "headDummykomas",
    "name",
    "operatorName",
    "timeTableHeaders",
];

/// A version 5 TDTS has the XDTS shape, with this format's keys.
const V5_KEYS: xdts::Keys = xdts::Keys {
    root: &["header", "timeTables", "version"],
    header: HEADER_KEYS,
    table: TABLE_KEYS,
};

/// `obj` with the keys kept from the file put back, where this sheet came
/// from a TDTS file, and every key in alphabetical order, which is the order
/// a saved sheet has them in at every level. Sorting does not move the keys
/// this crate writes, which it writes in that order already; it is what puts
/// a kept key back where the application would have put it.
fn finish(obj: Value, sheet: &Sheet, extra: &[(String, Value)]) -> Value {
    let mut obj = if sheet.read_from == Some(Format::Tdts) {
        xdts::with_extra(obj, extra)
    } else {
        obj
    };
    if let Value::Object(m) = &mut obj {
        m.sort_by(|a, b| a.0.cmp(&b.0));
    }
    obj
}

/// The application's own text colours: black, red, green, blue, purple,
/// orange.
const FONT_COLORS: [[u8; 3]; 6] = [
    [0, 0, 0],
    [224, 0, 0],
    [32, 128, 32],
    [32, 32, 192],
    [192, 32, 192],
    [255, 128, 32],
];

fn strings(v: &[&str]) -> Value {
    Value::Array(v.iter().map(|s| Value::from(*s)).collect())
}

/// The work slip, with the rest of the form filled out blank.
///
/// A saved sheet has three processes and two works of seven tracks whether
/// or not anyone wrote in them, so a shorter [`WorkSlip`] is padded rather
/// than written short: a file without the whole form is not the format.
fn work_slip(w: &WorkSlip, sheet: &Sheet) -> Value {
    let process = |p: Option<&Process>| {
        let d = Process::default();
        let p = p.unwrap_or(&d);
        Value::obj()
            .with("assistant", p.assistant.as_str())
            .with("chief", p.chief.as_str())
            .with("director", p.director.as_str())
            .with("free", p.free.as_str())
            .with("freeRole", p.free_role.as_str())
    };
    let work = |w: Option<&Work>| {
        let d = Work::default();
        let w = w.unwrap_or(&d);
        let tracks: Vec<Value> = (0..WORK_TRACKS)
            .map(|i| {
                let d = WorkTrack::default();
                let t = w.tracks.get(i).unwrap_or(&d);
                Value::obj()
                    .with("artist", t.artist.as_str())
                    .with("numberOfSheets", t.sheets)
            })
            .collect();
        Value::obj()
            .with("enable", w.enable)
            .with("tracks", Value::Array(tracks))
    };
    let slip = Value::obj()
        .with("memo", w.memo.as_str())
        .with(
            "processes",
            Value::Array(
                (0..PROCESSES)
                    .map(|i| process(w.processes.get(i)))
                    .collect(),
            ),
        )
        .with(
            "works",
            Value::Array((0..WORKS).map(|i| work(w.works.get(i))).collect()),
        );
    finish(slip, sheet, &w.extra)
}

/// One `workSlip` as the application lays it out.
const PROCESSES: usize = 3;
const WORKS: usize = 2;
const WORK_TRACKS: usize = 7;

/// Read a work slip back.
fn work_slip_from_value(v: &Value) -> WorkSlip {
    let text = |o: &Value, k: &str| o.get(k).map(|v| v.to_text()).unwrap_or_default();
    let array = |o: &Value, k: &str| o.get(k).and_then(|v| v.as_array()).unwrap_or(&[]).to_vec();
    WorkSlip {
        memo: text(v, "memo"),
        processes: array(v, "processes")
            .iter()
            .map(|p| Process {
                assistant: text(p, "assistant"),
                chief: text(p, "chief"),
                director: text(p, "director"),
                free: text(p, "free"),
                free_role: text(p, "freeRole"),
            })
            .collect(),
        works: array(v, "works")
            .iter()
            .map(|w| Work {
                enable: w.get("enable").and_then(|e| e.as_bool()).unwrap_or(false),
                tracks: array(w, "tracks")
                    .iter()
                    .map(|t| WorkTrack {
                        artist: text(t, "artist"),
                        sheets: t
                            .get("numberOfSheets")
                            .and_then(|n| n.as_index())
                            .unwrap_or(0),
                    })
                    .collect(),
            })
            .collect(),
        extra: xdts::extra_of(v, SLIP_KEYS),
    }
}

/// Column names, or the application's own defaults for a field this sheet
/// has nothing in. Unlike XDTS, every field 0..=5 gets a header entry
/// whether or not it is used.
fn names_or(columns: &[String], default: &[&str]) -> Value {
    if columns.is_empty() {
        strings(default)
    } else {
        Value::Array(columns.iter().map(|n| Value::from(n.as_str())).collect())
    }
}

/// Headers for fields 0..=5, and after them any other field's this sheet
/// kept from the file it was read from.
///
/// Fields 1 and 2, and whichever cell column the cells are not in, are the
/// application's defaults unless the file said something else about them:
/// this crate has no model for them, and keeps what a file had in `kept`
/// ([`TimeTable::extra_headers`]).
fn headers(t: &TimeTable, kept: &[Value]) -> Value {
    let kept_for = |id: u32| {
        kept.iter()
            .find(|h| h.get("fieldId").and_then(|f| f.as_index()) == Some(id))
            .cloned()
    };
    // The cell names belong to whichever of the two cell columns this sheet
    // keeps its cells in; the other one gets the empty header it has in a
    // sheet that does not use it.
    let defaults: [&str; 7] = ["a", "b", "c", "d", "e", "f", "g"];
    let cells = |id: u32, default: &[&str]| {
        if t.cell_field == id {
            names_or(&t.columns, default)
        } else {
            names_or(&[], default)
        }
    };
    let entry = |id: u32, names: Value| {
        let modelled = id == t.cell_field || id == FIELD_DIALOG || id == FIELD_CAMERA;
        match kept_for(id) {
            Some(h) if !modelled => h,
            _ => Value::obj().with("fieldId", id).with("names", names),
        }
    };
    let mut out = vec![
        entry(0, cells(0, &[])),
        entry(1, strings(&[""])),
        entry(2, strings(&[""])),
        entry(3, names_or(&t.dialogue.columns, &["S1", "S2"])),
        entry(4, cells(4, &defaults)),
        entry(5, names_or(&t.camera.columns, &["1", "2"])),
    ];
    out.extend(
        kept.iter()
            .filter(|h| {
                !h.get("fieldId")
                    .and_then(|f| f.as_index())
                    .is_some_and(|id| id <= 5)
            })
            .cloned(),
    );
    Value::Array(out)
}

/// The headers the writer writes for a sheet with nothing kept, which a
/// header read from a file is compared against before it is kept.
pub(crate) fn default_headers(cell_field: u32) -> Vec<Value> {
    let t = TimeTable {
        cell_field,
        ..TimeTable::default()
    };
    match headers(&t, &[]) {
        Value::Array(a) => a,
        _ => Vec::new(),
    }
}

fn time_table(t: &TimeTable, sheet: &Sheet, index: usize) -> Value {
    // Back into the column the cells came from: a sheet read out of field 4
    // is a sheet whose cells the application looks for in field 4.
    let cell_field = if t.cell_field == FIELD_CELL_ALT {
        FIELD_CELL_ALT
    } else {
        FIELD_CELL
    };
    let mut fields = vec![Value::obj().with("fieldId", cell_field).with(
        "tracks",
        xdts::field_tracks(xdts::cell_frames(t, xdts::TDTS_DIALECT), xdts::TDTS_DIALECT),
    )];
    for (id, f) in [(FIELD_DIALOG, &t.dialogue), (FIELD_CAMERA, &t.camera)] {
        if f.is_empty() {
            continue;
        }
        fields.push(Value::obj().with("fieldId", id).with(
            "tracks",
            xdts::field_tracks(
                xdts::value_frames(f, xdts::TDTS_DIALECT),
                xdts::TDTS_DIALECT,
            ),
        ));
    }
    // The fields this crate does not read go back as the file had them —
    // the ACTION column of a sheet whose cells were read from its CELL
    // column among them — and every field in `fieldId` order, the order the
    // headers are in.
    let ours = sheet.read_from == Some(Format::Tdts);
    let (kept_fields, kept_headers): (&[Value], &[Value]) = if ours {
        (&t.extra_fields, &t.extra_headers)
    } else {
        (&[], &[])
    };
    fields.extend(kept_fields.iter().cloned());
    fields.sort_by_key(|f| {
        f.get("fieldId")
            .and_then(|id| id.as_index())
            .unwrap_or(u32::MAX)
    });
    // Keys in the order a sheet saved by the application has them.
    let v = Value::obj()
        .with("color", t.color)
        .with("direction", t.direction.as_str())
        .with("duration", t.duration.max(1))
        .with("fields", Value::Array(fields))
        .with("footDummykomas", t.foot_dummy)
        // The application names its sheets sheet1, sheet2, …, which is what a
        // table with no name of its own gets. A name the caller has is not
        // overwritten with a number.
        .with("headDummykomas", t.head_dummy)
        .with(
            "name",
            if t.name.is_empty() {
                format!("sheet{}", index + 1)
            } else {
                t.name.clone()
            },
        )
        .with("operatorName", sheet.operator.as_str())
        .with("timeTableHeaders", headers(t, kept_headers));
    finish(v, sheet, &t.extra)
}

/// The sheet header. Unlike XDTS this has somewhere to put the episode.
pub fn header(sheet: &Sheet) -> Value {
    // The application's own six colours, unless the sheet came with others.
    let colors: Vec<Value> = if sheet.font_colors.is_empty() {
        FONT_COLORS
            .iter()
            .map(|c| Value::Array(c.iter().map(|&v| Value::from(v as i64)).collect()))
            .collect()
    } else {
        sheet
            .font_colors
            .iter()
            .map(|c| Value::Array(c.iter().map(|&v| Value::from(v as i64)).collect()))
            .collect()
    };
    let h = Value::obj()
        .with("cut", sheet.cut.as_str())
        .with("episode", sheet.episode.as_str())
        .with("scene", sheet.scene.as_str())
        // `showHeadDummy`, not `showHeaderDummy`: the dummy frames at the
        // head of the sheet, as `headDummykomas` below counts them.
        .with("showHeadDummy", sheet.show_head_dummy)
        .with("timeTableFontColors", Value::Array(colors))
        .with("workSlip", work_slip(&sheet.work_slip, sheet));
    finish(h, sheet, &sheet.header_extra)
}

/// One `timeSheets[]` entry: a cut, and its sheets. `table` is the first of
/// them, which holds what was kept of the entry.
fn time_sheet(sheet: &Sheet, table: Option<&TimeTable>, tables: Vec<Value>) -> Value {
    let ts = Value::obj()
        .with("header", header(sheet))
        .with("timeTables", Value::Array(tables));
    let kept = table.map(|t| t.sheet_extra.as_slice()).unwrap_or(&[]);
    let mut ts = finish(ts, sheet, kept);
    // `free` is in every saved sheet, empty in every one seen so far. What a
    // file had in it was kept above; a sheet with none gets the empty one.
    if let Value::Object(m) = &mut ts {
        if !m.iter().any(|(k, _)| k == "free") {
            m.push(("free".into(), Value::obj()));
            m.sort_by(|a, b| a.0.cmp(&b.0));
        }
    }
    ts
}

/// The whole document, ready to be written.
pub fn to_value(sheet: &Sheet) -> Value {
    // One `timeSheet` per cut, holding that cut's sheets — its tabs — in
    // order. A new cut starts wherever `cut_index` changes, so a sheet that
    // came from XDTS, every table of it in cut 0, is one cut with several
    // sheets, as an XDTS file with one header is.
    let mut groups: Vec<Vec<&TimeTable>> = Vec::new();
    for t in &sheet.tables {
        match groups.last_mut() {
            Some(g) if g[0].cut_index == t.cut_index => g.push(t),
            _ => groups.push(vec![t]),
        }
    }
    let mut sheets: Vec<Value> = groups
        .iter()
        .map(|g| {
            // A tab with no name of its own is named for its place in its
            // cut, as the application names them.
            let tables = g
                .iter()
                .enumerate()
                .map(|(i, t)| time_table(t, sheet, i))
                .collect();
            time_sheet(sheet, Some(g[0]), tables)
        })
        .collect();
    // A sheet with nothing in it is still a document with a header.
    if sheets.is_empty() {
        sheets.push(time_sheet(sheet, None, Vec::new()));
    }
    let root = Value::obj()
        .with("timeSheets", Value::Array(sheets))
        .with("version", version(sheet));
    finish(root, sheet, &sheet.extra)
}

/// The version to write: the one the sheet was read with, where this crate
/// can write that shape, and [`VERSION`] otherwise.
///
/// Versions 7 and up all wrap their sheets in `timeSheets`, and nothing
/// shows that a saved version 7 sheet has different keys from a saved
/// version 10 one, so a file read as 7 is written back as 7 rather than
/// silently moved forward. Version 5 is a different shape — the time tables
/// at the top level, no wrapper — which this crate reads and does not write,
/// so a version 5 file comes back as 10. That is an upgrade, and saying 5
/// over the wrapper would be the exact lie this crate exists to prevent.
pub fn version(sheet: &Sheet) -> u32 {
    if sheet.version >= 7 {
        sheet.version
    } else {
        VERSION
    }
}

/// The whole file: the header line, the JSON, LF throughout.
pub fn to_string(sheet: &Sheet, opts: &WriteOptions) -> String {
    let v = to_value(sheet);
    let body = if opts.pretty {
        v.to_pretty_indent(INDENT)
    } else {
        v.to_compact()
    };
    // LF, as a sheet saved by the application is: it has no BOM and no CR
    // either, and this crate used to write CRLF on the strength of nothing.
    format!("{HEADER}\n{body}\n")
}

/// Read a TDTS file, with or without a BOM and with either kind of line
/// ending.
///
/// Fails if the first line is not [`HEADER`], or the JSON does not hold a
/// sheet.
pub fn from_str(text: &str) -> Result<Sheet, Error> {
    let text = text.trim_start_matches('\u{feff}');
    let (first, body) = text.split_once('\n').unwrap_or((text, ""));
    if first.trim() != HEADER {
        return Err(Error::Parse(format!("expected header line {HEADER:?}")));
    }
    let v = json::parse(body)?;
    let file_version = v.get("version").and_then(|n| n.as_index()).unwrap_or(0);
    // Version 5 has the time tables at the top level, with no wrapper, and is
    // then the shape XDTS has, with this format's keys.
    let Some(sheets) = v.get("timeSheets").and_then(|t| t.as_array()) else {
        let mut sheet = xdts::from_value_as(&v, Format::Tdts, &V5_KEYS)?;
        sheet.tables.iter_mut().for_each(forget_default_headers);
        sheet.version = file_version;
        if let Some(h) = v.get("header") {
            read_header(&mut sheet, h);
        }
        return Ok(sheet);
    };
    let Some(first) = sheets.first() else {
        return Err(Error::Parse("timeSheets is empty".into()));
    };
    // The header is the first cut's: this crate has one header per document,
    // and writes it into every cut. Every 兼用カット saved so far has had the
    // same header as its first cut; one with a cut number of its own has not
    // been seen, and would come back with the first cut's.
    let mut sheet = xdts::sheet_from_header(first);
    sheet.version = file_version;
    sheet.read_from = Some(Format::Tdts);
    sheet.extra = xdts::extra_of(&v, ROOT_KEYS);
    if let Some(h) = first.get("header") {
        read_header(&mut sheet, h);
    }
    // Each entry is a cut, and each of its time tables is one of that cut's
    // sheets — a tab in the application, with nothing to say one of them is
    // more current than the others. All of them are read.
    for (cut, ts) in sheets.iter().enumerate() {
        let tables = ts
            .get("timeTables")
            .and_then(|t| t.as_array())
            .unwrap_or(&[]);
        for (i, tt) in tables.iter().enumerate() {
            if sheet.operator.is_empty() {
                sheet.operator = xdts::operator_of(tt);
            }
            let mut table = xdts::time_table_from_value_with(tt, TABLE_KEYS, true)?;
            forget_default_headers(&mut table);
            table.cut_index = cut;
            // What the entry itself had beside its header and its sheets goes
            // with its first sheet, which is the one the writer takes it from.
            if i == 0 {
                table.sheet_extra = xdts::extra_of(ts, SHEET_KEYS);
                // An empty `free` is what the writer puts in every entry
                // anyway, so it is nothing to keep, and keeping it would make
                // a sheet read twice differ from the sheet read once.
                table.sheet_extra.retain(|(k, v)| {
                    !(k == "free" && matches!(v, Value::Object(m) if m.is_empty()))
                });
            }
            sheet.tables.push(table);
        }
    }
    Ok(sheet)
}

/// Drop the kept headers that say only what the writer writes for that field
/// anyway, as an empty `free` is dropped: a sheet read twice should be the
/// sheet read once, and one with the application's usual headers should not
/// carry them about as though they were its own.
fn forget_default_headers(t: &mut TimeTable) {
    let defaults = default_headers(t.cell_field);
    t.extra_headers.retain(|h| !defaults.contains(h));
}

/// The parts of a sheet header XDTS does not have, and the keys in it this
/// crate does not model.
fn read_header(sheet: &mut Sheet, h: &Value) {
    sheet.header_extra = xdts::extra_of(h, HEADER_KEYS);
    sheet.show_head_dummy = h
        .get("showHeadDummy")
        .and_then(|b| b.as_bool())
        .unwrap_or(false);
    if let Some(w) = h.get("workSlip") {
        sheet.work_slip = work_slip_from_value(w);
    }
    // Only when they are not the ones the application always writes, so that
    // a sheet with the usual colours stays a sheet with no colours of its
    // own. All or nothing: a cell's colour is an index into this list, so
    // dropping one entry that does not read would quietly recolour every
    // cell after it.
    let colors: Option<Vec<[u8; 3]>> = h
        .get("timeTableFontColors")
        .and_then(|c| c.as_array())
        .unwrap_or(&[])
        .iter()
        .map(|c| {
            let c = c.as_array()?;
            let get = |i: usize| u8::try_from(c.get(i)?.as_index()?).ok();
            Some([get(0)?, get(1)?, get(2)?])
        })
        .collect();
    if let Some(colors) = colors.filter(|c| !c.is_empty() && c[..] != FONT_COLORS) {
        sheet.font_colors = colors;
    }
}

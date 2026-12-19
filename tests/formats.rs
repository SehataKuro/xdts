//! Round trips, and conformance against files a real application wrote.
//!
//! Neither format has a specification this crate can check itself against —
//! XDTS has a published schema but TDTS has nothing at all — so the next best
//! thing is the *shape* of a file the software itself produced.
//! `tests/data/saved_v10.tdts` is the shape of a sheet the 東映 digital
//! timesheet itself saved, checked against a real one key for key and byte
//! for byte and holding none of its contents (see NOTICE), and it is the TDTS
//! reference. For XDTS the reference is `csp_5_1_5_*.xdts`, three sheets
//! CLIP STUDIO PAINT EX 5.1.5 exported from an invented canvas, unchanged
//! (`tests/csp_5_1_5.rs` reads them and writes each back byte for byte).
//!
//! `synthetic_v7.tdts` and `synthetic_v5.xdts` are another editor's invented
//! samples (MIT; see NOTICE). They are read here, and their *keys* are worth
//! checking against, but neither is a reference: following the TDTS one is
//! how this crate came to write a key no saved sheet has. The XDTS one's key
//! order happens to be the one CLIP STUDIO PAINT EX 5.1.5 exports, but it is
//! the application's files that say so.

use xdts::{
    json, tdts, xdts as x, Cell, Error, Field, Format, LossKind, Process, Sheet, TimeTable, Track,
    ValueTrack, Work, WorkSlip, WorkTrack, WriteOptions, FIELD_CELL_ALT, OPTION_KEYFRAME,
    OPTION_REFERENCEFRAME,
};

fn sample() -> Sheet {
    Sheet {
        cut: "12".into(),
        scene: "3".into(),
        episode: "7".into(),
        operator: "nobody".into(),
        tables: vec![TimeTable {
            name: "cut012".into(),
            duration: 12,
            columns: vec!["A".into(), "B".into()],
            tracks: vec![
                Track {
                    frames: vec![
                        (0, "1".into()),
                        (2, "2".into()),
                        (4, "3".into()),
                        (6, xdts::NULL_CELL.into()),
                        (8, "10".into()),
                        (12, xdts::NULL_CELL.into()),
                    ],
                },
                Track {
                    frames: vec![
                        (0, xdts::NULL_CELL.into()),
                        (2, "1".into()),
                        (3, xdts::TICK_1.into()),
                        (5, xdts::TICK_2.into()),
                        (6, "3".into()),
                        (12, xdts::NULL_CELL.into()),
                    ],
                },
            ],
            ..TimeTable::default()
        }],
        ..Sheet::default()
    }
}

/// The same sheet with a line and a camera move, the camera move carrying the
/// position that the 2022 specification gave to version 10.
fn sample_with_camera() -> Sheet {
    let mut s = sample();
    let t = &mut s.tables[0];
    t.dialogue = Field {
        columns: vec!["S1".into()],
        tracks: vec![ValueTrack {
            frames: vec![(0, ["A", "おはよう"].into()), (4, [xdts::HYPHEN].into())],
        }],
    };
    t.camera = Field {
        columns: vec!["1".into()],
        tracks: vec![ValueTrack {
            frames: vec![
                (0, ["T.U.", "0", "0", "100", "0", "0", "0"].into()),
                (
                    11,
                    ["SYMBOL_HYPHEN", "120", "-40", "150", "15", "10", "5"].into(),
                ),
            ],
        }],
    };
    s
}

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!("tests/data/{name}")).expect("fixture missing")
}

/// Every key path in a document, with array elements collapsed to `[]`.
fn key_paths(v: &json::Value, path: &str, out: &mut Vec<String>) {
    match v {
        json::Value::Object(m) => {
            for (k, child) in m {
                let p = format!("{path}/{k}");
                out.push(p.clone());
                key_paths(child, &p, out);
            }
        }
        json::Value::Array(a) => {
            // One element is enough: every element of a well-formed array has
            // the same shape, and walking all of them only adds duplicates.
            if let Some(first) = a.first() {
                key_paths(first, &format!("{path}[]"), out);
            }
        }
        _ => {}
    }
}

fn paths_of(text: &str) -> Vec<String> {
    let body = text
        .trim_start_matches('\u{feff}')
        .split_once('\n')
        .map(|(_, b)| b)
        .unwrap_or("");
    let mut out = Vec::new();
    key_paths(&json::parse(body).expect("not JSON"), "", &mut out);
    out.sort();
    out.dedup();
    out
}

/// Every object's key order, by key path, as `(path, keys)` pairs.
///
/// JSON does not care about this, and both applications do: a sheet written
/// with the keys in another order cannot be diffed against one they saved.
fn key_order(v: &json::Value, path: &str, out: &mut Vec<(String, Vec<String>)>) {
    match v {
        json::Value::Object(m) => {
            out.push((path.to_string(), m.iter().map(|(k, _)| k.clone()).collect()));
            for (k, child) in m {
                key_order(child, &format!("{path}/{k}"), out);
            }
        }
        json::Value::Array(a) => {
            if let Some(first) = a.first() {
                key_order(first, &format!("{path}[]"), out);
            }
        }
        _ => {}
    }
}

fn order_of(text: &str) -> Vec<(String, Vec<String>)> {
    let body = text
        .trim_start_matches('\u{feff}')
        .split_once('\n')
        .map(|(_, b)| b)
        .unwrap_or("");
    let mut out = Vec::new();
    key_order(&json::parse(body).expect("not JSON"), "", &mut out);
    out
}

#[test]
fn xdts_round_trip() {
    let s = sample();
    let text = x::to_string(&s, &WriteOptions::default());
    assert!(text.starts_with("exchangeDigitalTimeSheet Save Data\n"));
    let back = x::from_str(&text).unwrap();
    assert_eq!(back.cut, "12");
    assert_eq!(back.scene, "3");
    assert_eq!(back.tables[0].columns, s.tables[0].columns);
    assert_eq!(back.tables[0].tracks, s.tables[0].tracks);
    // The episode has nowhere to go in XDTS and does not come back; the
    // operator does, through a key the schema does not list.
    assert_eq!(back.episode, "");
    assert_eq!(back.operator, "nobody");
}

#[test]
fn tdts_round_trip() {
    let s = sample();
    let text = tdts::to_string(&s, &WriteOptions::default());
    assert!(text.starts_with("toeiDigitalTimeSheet Save Data\n"));
    let back = tdts::from_str(&text).unwrap();
    assert_eq!(back.cut, "12");
    assert_eq!(back.tables[0].tracks, s.tables[0].tracks);
    // TDTS has a place for it, so it survives.
    assert_eq!(back.episode, "7");
    assert_eq!(back.operator, "nobody");
}

/// TDTS wraps its sheets and is not XDTS with another header line. Writing
/// `timeSheets` with `version: 5` is a shape no reader expects, and is the
/// mistake this crate exists to stop being made twice.
#[test]
fn tdts_is_not_xdts() {
    let text = tdts::to_string(&sample(), &WriteOptions::default());
    assert!(text.contains("\"version\": 10"), "not version 10");
    assert!(text.contains("\"timeSheets\": ["), "sheets are not wrapped");
    for id in 0..=5 {
        assert!(
            text.contains(&format!("\"fieldId\": {id}")),
            "no header for field {id}"
        );
    }
    assert!(text.contains("\"fontColorId\": 0"), "no fontColorId");
    assert!(text.contains("\"workSlip\""), "no work slip");
    assert!(text.contains("\"free\""), "no free");
    // `showHeadDummy`, as a saved sheet spells it, and the dummy frame counts
    // it spells the same way.
    assert!(text.contains("\"showHeadDummy\""), "no showHeadDummy");
    assert!(!text.contains("showHeaderDummy"), "the misspelling got out");
    assert!(text.contains("\"headDummykomas\""), "no headDummykomas");
    // And not `books`: the application writes it only for a sheet with a
    // book in it (`books_saved_by_version_3_8_0`), and this one has none.
    assert!(!text.contains("books"), "books got out");
    assert!(!text.contains('\r'), "a CR got out");
}

/// A version 5 TDTS has its time tables at the top level, with no wrapper.
#[test]
fn a_version_5_tdts_is_still_read() {
    let body = x::to_value(&sample()).to_pretty();
    let old = format!("{}\n{}\n", tdts::HEADER, body);
    assert_eq!(tdts::from_str(&old).unwrap().cut, "12");
}

/// Our TDTS has exactly the keys a sheet saved by the application has — no
/// more and no less. The furniture (`workSlip`, `free`,
/// `timeTableFontColors`, the headers for columns this crate never fills) is
/// not optional decoration: a file without it is not the format.
///
/// The reference is `saved_v10.tdts`, whose shape was taken from a sheet the
/// application itself saved. It is deliberately not `synthetic_v7.tdts`:
/// that file is another editor's invention, and following it is how this
/// crate came to write `showHeaderDummy`, a key no saved sheet has.
#[test]
fn tdts_has_the_same_keys_as_a_saved_sheet() {
    let mine = paths_of(&tdts::to_string(&sample(), &WriteOptions::default()));
    let real = paths_of(&fixture("saved_v10.tdts"));
    let missing: Vec<&String> = real.iter().filter(|p| !mine.contains(p)).collect();
    let extra: Vec<&String> = mine.iter().filter(|p| !real.contains(p)).collect();
    assert!(
        missing.is_empty(),
        "a real sheet has and we do not: {missing:?}"
    );
    assert!(
        extra.is_empty(),
        "we write and a real sheet does not: {extra:?}"
    );
}

/// Our XDTS has every key a real one has, and the only thing beyond it is
/// `operatorName` — not in the schema, not written by every application, but
/// accepted, and better than dropping a name the caller has in hand.
#[test]
fn xdts_has_the_keys_a_real_sheet_has() {
    let mine = paths_of(&x::to_string(&sample(), &WriteOptions::default()));
    let real = paths_of(&fixture("synthetic_v5.xdts"));
    let missing: Vec<&String> = real.iter().filter(|p| !mine.contains(p)).collect();
    let extra: Vec<&String> = mine
        .iter()
        .filter(|p| !real.contains(p) && *p != "/timeTables[]/operatorName")
        .collect();
    assert!(
        missing.is_empty(),
        "a real sheet has and we do not: {missing:?}"
    );
    assert!(extra.is_empty(), "unexpected keys: {extra:?}");
}

/// With no operator name there is nothing extra at all.
#[test]
fn xdts_without_an_operator_is_exactly_the_schema() {
    let mut s = sample();
    s.operator.clear();
    let mine = paths_of(&x::to_string(&s, &WriteOptions::default()));
    let real = paths_of(&fixture("synthetic_v5.xdts"));
    let extra: Vec<&String> = mine.iter().filter(|p| !real.contains(p)).collect();
    assert!(extra.is_empty(), "unexpected keys: {extra:?}");
}

/// And both fixtures read back, which is the other half of being compatible
/// with them.
#[test]
fn the_real_sheets_can_be_read() {
    let t = tdts::from_str(&fixture("synthetic_v7.tdts")).expect("tdts");
    assert_eq!(t.cut, "001");
    assert_eq!(t.episode, "sample#01");
    assert_eq!(t.tables[0].columns, ["A", "B", "C"]);
    assert_eq!(t.tables[0].duration, 48);
    assert!(!t.tables[0].tracks.is_empty());

    let s = xdts::from_str(&fixture("synthetic_v5.xdts")).expect("by header line");
    assert_eq!(s.cut, "001");
    assert_eq!(s.tables[0].columns, ["A", "B", "C"]);
    // The in-between mark in the sample survives the read.
    assert!(s.tables[0].tracks[0]
        .frames
        .iter()
        .any(|(_, v)| v == xdts::TICK_1));
}

/// Reading a real sheet and writing it again gives back the same cell data.
#[test]
fn a_real_sheet_survives_being_rewritten() {
    let once = tdts::from_str(&fixture("synthetic_v7.tdts")).unwrap();
    let twice = tdts::from_str(&tdts::to_string(&once, &WriteOptions::default())).unwrap();
    assert_eq!(once.tables[0].tracks, twice.tables[0].tracks);
    assert_eq!(once.cut, twice.cut);
    assert_eq!(once.episode, twice.episode);
    // Not just the cells: comparing only those is how the written direction
    // was lost without a test noticing.
    assert_eq!(once.tables[0], twice.tables[0]);
}

/// The written direction above the columns is the sheet's camerawork note,
/// and a real sheet has one. Writing a fixed empty string in its place is
/// silent data loss, and only a test that reads the fixture's own text can
/// say it did not happen.
#[test]
fn the_written_direction_is_not_thrown_away() {
    let s = tdts::from_str(&fixture("synthetic_v7.tdts")).unwrap();
    assert_eq!(s.tables[0].direction, "◇PAN A→B 全尺");

    let again = tdts::to_string(&s, &WriteOptions::default());
    assert!(again.contains("◇PAN A→B 全尺"), "the direction was dropped");
    assert_eq!(
        tdts::from_str(&again).unwrap().tables[0].direction,
        s.tables[0].direction
    );
}

/// A time table keeps the name it has. The application's own sheet1, sheet2,
/// … is what a table with no name of its own gets, not what one with a name
/// is renamed to.
#[test]
fn a_time_table_keeps_its_name() {
    let s = sample();
    assert_eq!(s.tables[0].name, "cut012");
    let back = tdts::from_str(&tdts::to_string(&s, &WriteOptions::default())).unwrap();
    assert_eq!(back.tables[0].name, "cut012");

    // The real sheet's name is the application's own numbering, and it comes
    // back as it was too.
    let real = tdts::from_str(&fixture("synthetic_v7.tdts")).unwrap();
    assert_eq!(real.tables[0].name, "sheet1");

    let mut unnamed = sample();
    unnamed.tables[0].name.clear();
    let text = tdts::to_string(&unnamed, &WriteOptions::default());
    assert!(text.contains("\"name\": \"sheet1\""), "no default name");
}

#[test]
fn compact_output_is_the_same_document() {
    let s = sample();
    let compact = x::to_string(&s, &WriteOptions { pretty: false });
    // The header line always ends in a newline; the body is what collapses.
    let body = compact.split_once('\n').unwrap().1;
    assert!(
        !body.trim_end().contains('\n'),
        "the body is not on one line"
    );
    assert_eq!(
        x::from_str(&compact).unwrap(),
        x::from_str(&x::to_string(&s, &WriteOptions::default())).unwrap()
    );
}

/// Version 5 is what a sheet without camera coordinates says, because that is
/// the version every reader has. Nothing in a cells-only sheet needs 10.
#[test]
fn a_sheet_without_a_camera_is_still_version_5() {
    let text = x::to_string(&sample(), &WriteOptions::default());
    assert!(text.contains("\"version\":5"), "not version 5");
    assert_eq!(x::version(&sample()), 5);
}

/// The 2022 specification widened `version` to [5, 10] and gave the camera
/// position to 10, but CLIP STUDIO PAINT EX 5.1.5 exports the position under
/// `"version": 5` (`csp_5_1_5_camera.xdts`), and this crate writes what the
/// application writes. All seven values still go out and come back.
#[test]
fn a_camera_position_is_written_as_version_5() {
    let s = sample_with_camera();
    assert_eq!(x::version(&s), 5);
    let text = x::to_string(&s, &WriteOptions::default());
    assert!(text.contains("\"version\":5"), "not version 5");

    let back = x::from_str(&text).unwrap();
    assert_eq!(back.tables[0].camera, s.tables[0].camera);
    assert_eq!(back.tables[0].dialogue, s.tables[0].dialogue);
    // All seven values of the move survive, in order.
    assert_eq!(
        back.tables[0].camera.tracks[0].at(11).unwrap(),
        ["SYMBOL_HYPHEN", "120", "-40", "150", "15", "10", "5"]
    );
}

/// A camera move with only a direction is what version 5 always allowed, so
/// it does not force the newer version on a reader that cannot take it.
#[test]
fn a_direction_on_its_own_is_still_version_5() {
    let mut s = sample_with_camera();
    for t in &mut s.tables {
        t.camera.tracks[0].frames = vec![(0, ["T.U."].into()), (11, [xdts::HYPHEN].into())];
    }
    assert_eq!(x::version(&s), 5);
    let back = x::from_str(&x::to_string(&s, &WriteOptions::default())).unwrap();
    assert_eq!(back.tables[0].camera, s.tables[0].camera);
}

/// The dialogue and camerawork fields are written and read, in both formats,
/// so a sheet does not lose them by passing through this crate.
#[test]
fn the_other_two_fields_survive_both_formats() {
    let s = sample_with_camera();
    let o = WriteOptions::default();
    for back in [
        x::from_str(&x::to_string(&s, &o)).unwrap(),
        tdts::from_str(&tdts::to_string(&s, &o)).unwrap(),
    ] {
        assert_eq!(back.tables[0].dialogue, s.tables[0].dialogue);
        assert_eq!(back.tables[0].camera, s.tables[0].camera);
        // And the cells are still the cells.
        assert_eq!(back.tables[0].tracks, s.tables[0].tracks);
    }
}

/// The columns this crate never filled before are a real sheet's columns too,
/// and the fixtures have them.
#[test]
fn a_real_sheet_keeps_its_dialogue_and_camera() {
    for text in [fixture("synthetic_v7.tdts"), fixture("synthetic_v5.xdts")] {
        let once = xdts::from_str(&text).unwrap();
        let t = &once.tables[0];
        assert!(!t.dialogue.is_empty(), "no dialogue was read");
        assert!(!t.camera.is_empty(), "no camerawork was read");
        assert_eq!(t.dialogue.columns, ["S1", "S2"]);

        let rewritten = xdts::from_str(&tdts::to_string(&once, &WriteOptions::default())).unwrap();
        assert_eq!(rewritten.tables[0].dialogue, t.dialogue);
        assert_eq!(rewritten.tables[0].camera, t.camera);
    }
}

/// The writer's layout is the applications' layout.
///
/// Parsing keeps key order, so re-writing a file the software itself saved
/// must give that file back byte for byte. This is what catches a writer that
/// is merely valid JSON: 東映 DTS puts every array element on its own line,
/// however short the array, and a sheet written any other way is a different
/// file from the one the application would have written.
#[test]
fn rewriting_a_saved_sheet_gives_the_same_bytes() {
    for (name, pretty) in [("synthetic_v7.tdts", true), ("synthetic_v5.xdts", false)] {
        let text = fixture(name).replace("\r\n", "\n");
        let (head, body) = text.split_once('\n').unwrap();
        let v = json::parse(body).expect("fixture parses");
        let written = if pretty {
            v.to_pretty()
        } else {
            v.to_compact()
        };
        assert_eq!(
            written.trim_end(),
            body.trim_end(),
            "{name} ({head}) is not written back as it was saved"
        );
    }
}

/// The same sheet with the p1 marks on two of its drawings.
fn sample_with_marks() -> Sheet {
    let mut s = sample();
    let frames = &mut s.tables[0].tracks[0].frames;
    frames[0].1 = Cell::marked("1", [OPTION_KEYFRAME]);
    frames[2].1 = Cell::marked("3", [OPTION_REFERENCEFRAME]);
    s
}

/// A sheet with no marks says nothing about any extension, and is the
/// published format exactly. This is the half that matters: using the
/// extension must cost nothing to everyone who does not.
#[test]
fn a_sheet_without_marks_says_nothing_about_p1() {
    let text = x::to_string(&sample(), &WriteOptions::default());
    assert!(!text.contains("subversion"), "an unused extension got out");
    assert!(!text.contains("options"), "an unused extension got out");
    assert_eq!(x::subversion(&sample()), None);
}

/// One marked drawing and the file has to admit which extension put it
/// there, because `options` is not a key the published schema has.
#[test]
fn a_marked_drawing_makes_it_p1() {
    let s = sample_with_marks();
    assert_eq!(x::subversion(&s), Some("p1"));
    let text = x::to_string(&s, &WriteOptions::default());
    assert!(text.contains("\"subversion\":\"p1\""), "no subversion");
    // Every array element is on its own line, as the applications write
    // them, so the key and its value are looked for apart.
    assert!(text.contains("\"options\":["), "no options");
    assert!(text.contains(OPTION_KEYFRAME), "no keyframe mark");
    // The version is still the published one: p1 and version 10 are
    // unrelated, and a marked sheet with no camera needs nothing from 2022.
    assert!(text.contains("\"version\":5"), "not version 5");

    let back = x::from_str(&text).unwrap();
    assert_eq!(back.tables[0].tracks, s.tables[0].tracks);
    assert!(back.tables[0].tracks[0].at(0).unwrap().has(OPTION_KEYFRAME));
    assert!(back.tables[0].tracks[0]
        .at(4)
        .unwrap()
        .has(OPTION_REFERENCEFRAME));
    // And the cell is still the cell it was.
    assert_eq!(back.tables[0].tracks[0].value_at(4), Some("3"));
}

/// `options` goes beside `values` in the one `data[]` entry the cell has, in
/// alphabetical order, which is where OpenToonz's writer puts it.
#[test]
fn options_sit_where_a_reader_looks_for_them() {
    let text = x::to_string(&sample_with_marks(), &WriteOptions::default());
    let body = text.split_once('\n').unwrap().1;
    let v = json::parse(body).unwrap();
    let data = v.get("timeTables").unwrap().as_array().unwrap()[0]
        .get("fields")
        .unwrap()
        .as_array()
        .unwrap()[0]
        .get("tracks")
        .unwrap()
        .as_array()
        .unwrap()[0]
        .get("frames")
        .unwrap()
        .as_array()
        .unwrap()[0]
        .get("data")
        .unwrap()
        .as_array()
        .unwrap()[0]
        .clone();
    assert_eq!(data.get("id").unwrap().as_f64(), Some(0.0));
    assert_eq!(
        data.get("options").unwrap().as_array().unwrap()[0].to_text(),
        OPTION_KEYFRAME
    );
    assert_eq!(
        data.get("values").unwrap().as_array().unwrap()[0].to_text(),
        "1"
    );
    // Alphabetical, as the key order of a sheet saved beside one is.
    let keys = json::parse(&data.to_compact()).unwrap();
    let text = keys.to_compact();
    assert!(
        text.find("\"id\"") < text.find("\"options\"")
            && text.find("\"options\"") < text.find("\"values\""),
        "keys are out of order: {text}"
    );
}

/// TDTS is not XDTS, and nothing says the application behind it knows the
/// key. The marks are dropped rather than written into a file that may be
/// refused for having them.
#[test]
fn tdts_does_not_carry_the_marks() {
    let text = tdts::to_string(&sample_with_marks(), &WriteOptions::default());
    assert!(!text.contains("options"), "p1 got into a TDTS file");
    assert!(!text.contains("subversion"), "p1 got into a TDTS file");
    let back = tdts::from_str(&text).unwrap();
    // The cells survive; only the marks on them are gone.
    assert_eq!(back.tables[0].tracks[0].value_at(0), Some("1"));
    assert!(!back.tables[0].tracks[0].has_options());
}

/// The `timeSheets` and `timeTables` of `body`, as the number of tables in
/// each sheet.
fn shape_of(text: &str) -> Vec<usize> {
    let body = text.split_once('\n').unwrap().1;
    json::parse(body)
        .unwrap()
        .get("timeSheets")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|ts| ts.get("timeTables").unwrap().as_array().unwrap().len())
        .collect()
}

/// A sheet of two time tables in one cut is one `timeSheet` with two
/// `timeTables`: two tabs of one cut, which is how the application saves a
/// cut with a second sheet added, and what an XDTS file with two time tables
/// under one header is.
#[test]
fn the_tables_of_one_cut_are_its_tabs() {
    let mut s = sample();
    let mut second = s.tables[0].clone();
    second.name = "cut013".into();
    s.tables.push(second);

    let text = tdts::to_string(&s, &WriteOptions::default());
    assert_eq!(shape_of(&text), [2], "the tables are not tabs of one cut");

    let back = tdts::from_str(&text).unwrap();
    assert_eq!(back.tables.len(), 2);
    assert_eq!(back.tables[0].name, "cut012");
    assert_eq!(back.tables[1].name, "cut013");
    assert_eq!(back.operator, "nobody");
    for (mine, theirs) in back.tables.iter().zip(&s.tables) {
        assert_eq!(mine.tracks, theirs.tracks);
        assert_eq!(mine.columns, theirs.columns);
        assert_eq!(mine.duration, theirs.duration);
        // The dialogue and camerawork columns come back named S1, S2 and 1, 2:
        // TDTS writes a header for every field whether or not it is used, and
        // those are the application's own defaults, not something this sheet
        // lost or gained.
        assert!(mine.dialogue.is_empty() && mine.camera.is_empty());
    }
}

/// Every tab of a cut is a sheet, the first as much as the last: none of them
/// is history. Reading the ones before the last as earlier revisions of it,
/// as this crate once did, hid every tab but one and dropped them on the way
/// to XDTS.
#[test]
fn every_tab_is_a_sheet() {
    let tab = |name: &str, cell: &str| {
        format!(
            r#"{{"color":0,"direction":"","duration":12,"fields":[{{"fieldId":0,
            "tracks":[{{"frames":[{{"data":[{{"fontColorId":0,"id":0,"values":["{cell}"]}}],
            "frame":0}}],"trackNo":0}}]}}],"name":"{name}","timeTableHeaders":[{{"fieldId":0,
            "names":["A"]}}]}}"#
        )
    };
    let header = r#"{"cut":"7","episode":"3","scene":""}"#;
    let text = format!(
        "{}\r\n{{\"timeSheets\":[{{\"header\":{header},\"timeTables\":[{},{}]}}],\"version\":7}}\r\n",
        tdts::HEADER,
        tab("sheet1", "9"),
        tab("sheet2", "1"),
    );

    let s = tdts::from_str(&text).unwrap();
    assert_eq!(s.cut, "7");
    assert_eq!(s.episode, "3");
    assert_eq!(s.tables.len(), 2, "a tab was not read as a sheet");
    assert_eq!(s.tables[0].name, "sheet1");
    assert_eq!(s.tables[0].tracks[0].value_at(0), Some("9"));
    assert_eq!(s.tables[1].name, "sheet2");
    assert_eq!(s.tables[1].tracks[0].value_at(0), Some("1"));
    // Both tabs go to XDTS, and nothing about them is lost on the way: the
    // episode is, as it always is.
    assert_eq!(
        s.losses(Format::Xdts)
            .into_iter()
            .map(|l| l.kind)
            .collect::<Vec<_>>(),
        [LossKind::Episode]
    );
    let xdts = x::from_str(&x::to_string(&s, &WriteOptions::default())).unwrap();
    assert_eq!(xdts.tables.len(), 2, "a tab was not written to XDTS");
}

/// The cuts of a file — the cut and its 兼用カット — are its `timeSheets`, and
/// each is a sheet with its own tabs: a file saved by the application with
/// three cuts, the last of them with three tabs, is read as three sheets and
/// written back as the same file.
#[test]
fn cuts_and_tabs_saved_by_the_application() {
    let text = fixture("tabs_v10.tdts");
    let cuts = tdts::cuts_from_str(&text).unwrap();
    let read: Vec<Vec<(&str, Option<&str>)>> = cuts
        .iter()
        .map(|c| {
            c.tables
                .iter()
                .map(|t| (t.name.as_str(), t.tracks[0].value_at(0)))
                .collect()
        })
        .collect();
    assert_eq!(
        read,
        [
            vec![("sheet1", Some("1"))],
            vec![("sheet1", Some("5"))],
            vec![
                ("sheet1", Some("7")),
                ("sheet2", Some("9")),
                ("sheet3", Some("9")),
            ],
        ]
    );
    // The third tab was started from the second and then given a 10 at frame
    // 7; the second has no such thing.
    assert_eq!(cuts[2].tables[2].tracks[0].value_at(6), Some("10"));
    assert_eq!(cuts[2].tables[1].tracks[0].value_at(6), Some("9"));

    let again = tdts::cuts_to_string(&cuts, &WriteOptions::default());
    assert_eq!(shape_of(&again), [1, 1, 3]);
    assert_eq!(again, text, "the cuts and tabs did not survive this crate");

    // A cut is a sheet like any other: the third goes to XDTS with all three
    // of its tabs.
    let xdts = x::from_str(&x::to_string(&cuts[2], &WriteOptions::default())).unwrap();
    assert_eq!(xdts.tables.len(), 3);
}

/// Each cut has its own header. A file saved by the application with cut 12
/// and a 兼用カット numbered 13, episode 7, comes back with both, and the first
/// cut — saved with no cells — comes back with no `fields`, as it was.
#[test]
fn each_cut_keeps_its_own_cut_number() {
    let text = fixture("cuts_v10.tdts");
    let cuts = tdts::cuts_from_str(&text).unwrap();
    let headers: Vec<(&str, &str, &str)> = cuts
        .iter()
        .map(|c| (c.scene.as_str(), c.cut.as_str(), c.episode.as_str()))
        .collect();
    assert_eq!(headers, [("1", "12", ""), ("1", "13", "7")]);
    assert!(cuts[0].tables[0].tracks.is_empty());
    assert_eq!(cuts[1].tables[0].tracks[0].value_at(0), Some("5"));
    assert_eq!(
        tdts::cuts_to_string(&cuts, &WriteOptions::default()),
        text,
        "a cut's header or an empty sheet did not survive this crate"
    );
}

/// A file of several cuts is not one sheet. Asked for one, the reader says
/// how many there are rather than return the first and drop the rest; this
/// is what reading a file without knowing its format does with it too.
#[test]
fn several_cuts_are_not_read_as_one_sheet() {
    let text = fixture("cuts_v10.tdts");
    assert!(matches!(tdts::from_str(&text), Err(Error::Cuts(2))));
    assert!(matches!(xdts::from_str(&text), Err(Error::Cuts(2))));
    assert!(matches!(
        xdts::from_bytes(text.as_bytes()),
        Err(Error::Cuts(2))
    ));
    // A file of one cut reads as it always has.
    assert!(tdts::from_str(&fixture("saved_v10.tdts")).is_ok());
}

/// Cuts written together are one file, a `timeSheet` each, in order.
#[test]
fn cuts_are_written_as_one_file() {
    let first = sample();
    let mut second = sample();
    second.cut = "13".into();
    second.tables[0].name = String::new();
    let text = tdts::cuts_to_string(&[first, second], &WriteOptions::default());
    assert_eq!(shape_of(&text), [1, 1]);
    let back = tdts::cuts_from_str(&text).unwrap();
    assert_eq!(back[0].cut, "12");
    assert_eq!(back[1].cut, "13");
    // A sheet with no name of its own is named for its place in its cut.
    assert_eq!(back[1].tables[0].name, "sheet1");
}

/// A cut number that is not four digits is still that cut number. Writing
/// `112` for `C-112`, or nothing at all for a five digit number, loses what
/// someone wrote on the sheet to satisfy a pattern that a JSON Schema
/// `pattern` does not even enforce — it is a search, so `C-112` matches it.
#[test]
fn a_cut_number_is_not_rewritten() {
    for raw in ["C-112", "12345", "no.3", "カット"] {
        let s = Sheet {
            cut: raw.into(),
            scene: raw.into(),
            tables: sample().tables,
            ..Sheet::default()
        };
        let o = WriteOptions::default();
        assert_eq!(x::from_str(&x::to_string(&s, &o)).unwrap().cut, raw);
        assert_eq!(tdts::from_str(&tdts::to_string(&s, &o)).unwrap().cut, raw);
        // The two writers used to disagree about the same value: TDTS passed
        // it through while XDTS reduced it.
        assert_eq!(
            x::from_str(&x::to_string(&s, &o)).unwrap().scene,
            tdts::from_str(&tdts::to_string(&s, &o)).unwrap().scene
        );
    }
    // And the reduction is still available to whoever wants it.
    assert_eq!(x::header_number("C-112"), "112");
}

/// TDTS has two cell columns. Where the other one has the cells, that is
/// where they are read from, and that is where they go back.
#[test]
fn cells_in_the_other_column_are_found() {
    let sheet = format!(
        "{}
{{\"timeSheets\":[{{\"header\":{{\"cut\":\"1\",\"episode\":\"\",\"scene\":\"\"}},\"timeTables\":[{{\"color\":0,\"direction\":\"\",\"duration\":4,\"fields\":[{{\"fieldId\":0,\"tracks\":[]}},{{\"fieldId\":4,\"tracks\":[{{\"frames\":[{{\"data\":[{{\"fontColorId\":1,\"id\":0,\"values\":[\"7\"]}}],\"frame\":0}}],\"trackNo\":0}}]}}],\"name\":\"sheet1\",\"timeTableHeaders\":[{{\"fieldId\":0,\"names\":[]}},{{\"fieldId\":4,\"names\":[\"A\"]}}]}}]}}],\"version\":7}}
",
        tdts::HEADER
    );

    let s = tdts::from_str(&sheet).unwrap();
    let t = &s.tables[0];
    assert_eq!(t.cell_field, FIELD_CELL_ALT, "the other column was ignored");
    assert_eq!(t.tracks[0].value_at(0), Some("7"));
    assert_eq!(
        t.columns,
        ["A"],
        "the column name came from the wrong field"
    );

    // And back into field 4, with field 0 left as the empty column it is.
    let again = tdts::to_string(&s, &WriteOptions::default());
    let back = tdts::from_str(&again).unwrap();
    assert_eq!(back.tables[0].cell_field, FIELD_CELL_ALT);
    assert_eq!(back.tables[0].tracks, t.tracks);
    assert_eq!(back.tables[0].columns, t.columns);

    // A sheet of this crate's own making uses field 0, as the real one does.
    let mine = tdts::to_string(&sample(), &WriteOptions::default());
    assert_eq!(tdts::from_str(&mine).unwrap().tables[0].cell_field, 0);
}

/// A TDTS sheet with cells in both cell columns: the cells shown, field 4,
/// are read, and field 0 — the ACTION column, someone's work — is not
/// thrown away for it. Nor is a field this crate has no model for at all.
const BOTH_CELL_COLUMNS: &str = r#"toeiDigitalTimeSheet Save Data
{"timeSheets":[{"header":{"cut":"1"},"timeTables":[{"duration":6,"name":"sheet1",
"timeTableHeaders":[{"fieldId":0,"names":["ACT"]},{"fieldId":1,"names":["N"]},{"fieldId":4,"names":["CEL"]}],
"fields":[
 {"fieldId":0,"tracks":[{"trackNo":0,"frames":[{"frame":0,"data":[{"id":0,"values":["A1"]}]},{"frame":3,"data":[{"id":0,"values":["A2"]}]}]}]},
 {"fieldId":1,"tracks":[{"trackNo":0,"frames":[{"frame":2,"data":[{"id":0,"values":["note"]}]}]}]},
 {"fieldId":4,"tracks":[{"trackNo":0,"frames":[{"frame":0,"data":[{"id":0,"values":["1"]}]}]}]}
]}]}],"version":10}
"#;

#[test]
fn the_cell_column_not_read_is_kept() {
    let s = tdts::from_str(BOTH_CELL_COLUMNS).unwrap();
    let t = &s.tables[0];
    assert_eq!(t.cell_field, FIELD_CELL_ALT);
    assert_eq!(t.columns, ["CEL"]);
    assert_eq!(t.tracks[0].value_at(0), Some("1"));
    let kept: Vec<_> = t
        .extra_fields
        .iter()
        .map(|f| f.get("fieldId").and_then(|i| i.as_index()))
        .collect();
    assert_eq!(kept, [Some(0), Some(1)]);

    // Saved again, everything is still there, and it stays there however
    // often the sheet is saved. (The first save also fills out the form the
    // writer always writes, which is why it is the second that is compared.)
    let again = tdts::to_string(&s, &WriteOptions::default());
    for want in [
        "\"A1\"", "\"A2\"", "\"note\"", "\"ACT\"", "\"N\"", "\"CEL\"",
    ] {
        assert!(again.contains(want), "{want} was lost:\n{again}");
    }
    let once = tdts::from_str(&again).unwrap();
    assert_eq!(once.tables[0].extra_fields, t.extra_fields);
    assert_eq!(once.tables[0].extra_headers, t.extra_headers);
    assert_eq!(tdts::to_string(&once, &WriteOptions::default()), again);

    // In `fieldId` order, as the headers are.
    let v = json::parse(again.split_once('\n').unwrap().1).unwrap();
    let ids = |key: &str| -> Vec<u32> {
        v.get("timeSheets").unwrap().as_array().unwrap()[0]
            .get("timeTables")
            .unwrap()
            .as_array()
            .unwrap()[0]
            .get(key)
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f.get("fieldId").unwrap().as_index().unwrap())
            .collect()
    };
    assert_eq!(ids("fields"), [0, 1, 4]);
    assert_eq!(ids("timeTableHeaders"), [0, 1, 2, 3, 4, 5]);
}

/// What one format kept is not written into another: the ACTION column of
/// a TDTS sheet has no place in XDTS, which gets the cells that were shown.
#[test]
fn a_kept_field_stays_in_its_own_format() {
    let s = tdts::from_str(BOTH_CELL_COLUMNS).unwrap();
    let out = x::to_string(&s, &WriteOptions::default());
    for gone in ["A1", "note", "ACT"] {
        assert!(!out.contains(gone), "{gone} leaked into XDTS:\n{out}");
    }
    let back = x::from_str(&out).unwrap();
    assert_eq!(back.tables[0].tracks[0].value_at(0), Some("1"));
    assert!(back.tables[0].extra_fields.is_empty());
}

/// A saved sheet's headers for the fields this crate has no model for are
/// the application's defaults, and are not carried about as the sheet's own.
/// One that is not the default is: `synthetic_v7.tdts` names field 4 with
/// nothing, where the writer would say `a` to `g`.
#[test]
fn only_a_header_that_says_something_is_kept() {
    let saved = tdts::from_str(&fixture("saved_v10.tdts")).unwrap();
    assert!(saved.tables[0].extra_headers.is_empty());
    assert!(saved.tables[0].extra_fields.is_empty());

    let seven = tdts::from_str(&fixture("synthetic_v7.tdts")).unwrap();
    assert_eq!(seven.tables[0].extra_headers.len(), 1);
    let again = tdts::to_string(&seven, &WriteOptions::default());
    assert_eq!(tdts::from_str(&again).unwrap(), seven);
    assert!(
        !again.contains("\"g\""),
        "field 4's empty names were rewritten"
    );
}

/// XDTS has no field 4, so a file that has one is not read as though it
/// were TDTS: the cells are field 0's, and field 4 is a field this crate
/// does not know, kept for the next XDTS writer and nobody else.
#[test]
fn xdts_keeps_a_field_it_does_not_know() {
    let text = r#"exchangeDigitalTimeSheet Save Data
{"version":5,"header":{"cut":"1","scene":"1"},"timeTables":[{"name":"t","duration":4,
"timeTableHeaders":[{"fieldId":0,"names":["A"]},{"fieldId":7,"names":["X"]}],
"fields":[{"fieldId":0,"tracks":[{"trackNo":0,"frames":[{"frame":0,"data":[{"id":0,"values":["1"]}]}]}]},
{"fieldId":4,"tracks":[{"trackNo":0,"frames":[{"frame":0,"data":[{"id":0,"values":["9"]}]}]}]},
{"fieldId":7,"tracks":[{"trackNo":0,"frames":[{"frame":1,"data":[{"id":0,"values":["?"]}]}]}]}]}]}
"#;
    let s = x::from_str(text).unwrap();
    let t = &s.tables[0];
    assert_eq!(t.cell_field, 0);
    assert_eq!(t.tracks[0].value_at(0), Some("1"));
    assert_eq!(t.extra_fields.len(), 2);
    assert_eq!(t.extra_headers.len(), 1);

    let again = x::to_string(&s, &WriteOptions::default());
    assert_eq!(x::from_str(&again).unwrap(), s);
    assert!(!tdts::to_string(&s, &WriteOptions::default()).contains("\"X\""));
}

/// The colour a cell is written in, and the sheet's own colour, are the
/// application's and are given back to it.
#[test]
fn the_colours_survive() {
    let mut s = sample();
    s.tables[0].color = 2;
    s.tables[0].tracks[0].frames[0].1 = Cell {
        value: "1".into(),
        options: Vec::new(),
        font_color: 3,
    };

    let back = tdts::from_str(&tdts::to_string(&s, &WriteOptions::default())).unwrap();
    assert_eq!(back.tables[0].color, 2);
    assert_eq!(back.tables[0].tracks[0].at(0).unwrap().font_color, 3);
    // A cell with no colour of its own is the first colour, which is black.
    assert_eq!(back.tables[0].tracks[0].at(2).unwrap().font_color, 0);

    // XDTS has no colours and does not pretend to: the cell survives, the
    // colour does not.
    let x_back = x::from_str(&x::to_string(&s, &WriteOptions::default())).unwrap();
    assert_eq!(x_back.tables[0].tracks[0].value_at(0), Some("1"));
    assert_eq!(x_back.tables[0].tracks[0].at(0).unwrap().font_color, 0);
}

/// The whole point, in one test: a sheet the application saved, read into
/// this crate's model and written back out, is the same file. Not the same
/// cells — the same bytes, keys and layout and line endings and all.
///
/// Anything this crate cannot hold fails this, which is how the written
/// direction, the sheet name, the colours and the dummy frame counts came to
/// be in the model at all.
#[test]
fn a_saved_sheet_is_written_back_byte_for_byte() {
    let text = fixture("saved_v10.tdts");
    let sheet = tdts::from_str(&text).expect("the fixture reads");
    let again = tdts::to_string(&sheet, &WriteOptions::default());
    assert_eq!(again, text, "a saved sheet did not survive this crate");
}

/// The keys of an XDTS file go in the order the application exports them,
/// which is not alphabetical and not the order the specification lists the
/// properties in: `timeTables`, `version`, `header`, with the contents of a
/// field, a header entry or a frame before the number that identifies it,
/// but `trackNo` before `frames`.
///
/// The witness is `csp_5_1_5_camera.xdts`, which CLIP STUDIO PAINT EX 5.1.5
/// exported, camerawork field and all.
#[test]
fn xdts_keys_are_in_the_order_the_files_have_them() {
    let mine = order_of(&x::to_string(
        &sample_with_camera(),
        &WriteOptions::default(),
    ));
    let theirs = order_of(&fixture("csp_5_1_5_camera.xdts"));
    for (path, keys) in &theirs {
        let ours = mine
            .iter()
            .find(|(p, _)| p == path)
            .map(|(_, k)| k.clone())
            .unwrap_or_default();
        // `operatorName` is this crate's own and no file has it.
        let ours: Vec<&String> = ours.iter().filter(|k| *k != "operatorName").collect();
        let keys: Vec<&String> = keys.iter().collect();
        assert_eq!(ours, keys, "the keys of {path} are in another order");
    }
}

/// And the whole file, byte for byte, not just the order of the keys.
///
/// This is the XDTS half of what `saved_v10.tdts` does for TDTS: a sheet
/// built in this crate's model, with what was put on the timeline in CLIP
/// STUDIO PAINT EX 5.1.5, is written as the file the application exported
/// from it, `csp_5_1_5_nocamera.xdts`. (`tests/csp_5_1_5.rs` does the same
/// for all three of its files by reading them and writing them back.)
#[test]
fn xdts_is_written_the_way_clip_studio_paint_writes_it() {
    let cells = |a: &[(usize, &str)]| Track {
        frames: a.iter().map(|(f, v)| (*f, (*v).into())).collect(),
    };
    let sheet = Sheet {
        cut: "1".into(),
        scene: "1".into(),
        tables: vec![TimeTable {
            name: "タイムライン1".into(),
            duration: 24,
            columns: vec!["アニメーションフォルダー".into(), "フォルダー 1".into()],
            tracks: vec![
                cells(&[
                    (0, "1"),
                    (6, "2"),
                    (8, xdts::TICK_1),
                    (12, xdts::NULL_CELL),
                    (14, "1"),
                    (16, "1"),
                    (18, "3"),
                    (20, xdts::TICK_2),
                    (24, xdts::NULL_CELL),
                ]),
                cells(&[
                    (0, xdts::NULL_CELL),
                    (6, "1"),
                    (12, "2"),
                    (24, xdts::NULL_CELL),
                ]),
            ],
            ..TimeTable::default()
        }],
        ..Sheet::default()
    };
    assert_eq!(
        x::to_string(&sheet, &WriteOptions::default()),
        fixture("csp_5_1_5_nocamera.xdts"),
        "this is not what CLIP STUDIO PAINT EX would have written"
    );
}

/// A sheet whose keys are in another order, with an indent and a space after
/// the colon, is still read, and written again it is the same sheet in this
/// crate's layout. Tools that assemble XDTS do write it that way.
#[test]
fn a_sheet_in_another_key_order_and_layout_is_still_read() {
    let text = r#"exchangeDigitalTimeSheet Save Data
{
  "version": 5,
  "header": {
    "cut": "7",
    "scene": "2"
  },
  "timeTables": [
    {
      "name": "タイムライン1",
      "duration": 48,
      "timeTableHeaders": [
        {
          "fieldId": 0,
          "names": [
            "A",
            "Amask"
          ]
        }
      ],
      "fields": [
        {
          "fieldId": 0,
          "tracks": [
            {
              "trackNo": 0,
              "frames": [
                {
                  "frame": 0,
                  "data": [
                    {
                      "id": 0,
                      "values": [
                        "1"
                      ]
                    }
                  ]
                },
                {
                  "frame": 12,
                  "data": [
                    {
                      "id": 0,
                      "values": [
                        "3"
                      ]
                    }
                  ]
                }
              ]
            },
            {
              "trackNo": 1,
              "frames": [
                {
                  "frame": 0,
                  "data": [
                    {
                      "id": 0,
                      "values": [
                        "SYMBOL_NULL_CELL"
                      ]
                    }
                  ]
                }
              ]
            }
          ]
        }
      ]
    }
  ]
}
"#;
    let s = x::from_str(text).expect("xdts");
    assert_eq!((s.cut.as_str(), s.scene.as_str()), ("7", "2"));
    let t = &s.tables[0];
    assert_eq!(t.name, "タイムライン1");
    assert_eq!(t.duration, 48);
    assert_eq!(t.columns, ["A", "Amask"]);
    assert_eq!(t.tracks.len(), 2);
    assert_eq!(t.tracks[0].value_at(12).unwrap(), "3");
    let again = x::from_str(&x::to_string(&s, &WriteOptions::default())).unwrap();
    assert_eq!(again.tables, s.tables);
}

/// TDTS puts its keys the other way round, and that is not a guess either:
/// the saved sheet this crate is checked against has them alphabetically,
/// `fieldId` before `tracks` and `frames` before `trackNo`.
#[test]
fn tdts_keys_are_in_its_own_order() {
    let mine = order_of(&tdts::to_string(&sample(), &WriteOptions::default()));
    let saved = order_of(&fixture("saved_v10.tdts"));
    for (path, keys) in &saved {
        let ours = mine.iter().find(|(p, _)| p == path).map(|(_, k)| k);
        assert_eq!(ours, Some(keys), "the keys of {path} are in another order");
    }
}

/// The work slip is a form someone fills in: the memo, who worked on the
/// cut, and how many sheets they drew. Writing it back blank throws away
/// work that was recorded about work.
#[test]
fn the_work_slip_is_not_blanked() {
    let mut s = sample();
    s.work_slip = WorkSlip {
        memo: "リテイク分".into(),
        processes: vec![Process {
            chief: "作監".into(),
            free: "特効".into(),
            free_role: "役職".into(),
            ..Process::default()
        }],
        works: vec![Work {
            enable: true,
            tracks: vec![
                WorkTrack {
                    artist: "原画A".into(),
                    sheets: 42,
                },
                WorkTrack {
                    artist: "原画B".into(),
                    sheets: 7,
                },
            ],
        }],
        ..WorkSlip::default()
    };
    s.show_head_dummy = true;
    s.font_colors = vec![[1, 2, 3], [4, 5, 6]];

    let text = tdts::to_string(&s, &WriteOptions::default());
    assert!(text.contains("リテイク分"), "the memo was dropped");
    assert!(text.contains("原画A"), "an artist was dropped");
    assert!(
        text.contains("\"numberOfSheets\": 42"),
        "a sheet count was dropped"
    );
    assert!(
        text.contains("\"showHeadDummy\": true"),
        "showHeadDummy was reset"
    );

    let back = tdts::from_str(&text).unwrap();
    assert_eq!(back.work_slip.memo, "リテイク分");
    assert_eq!(back.work_slip.processes[0].chief, "作監");
    assert_eq!(back.work_slip.processes[0].free_role, "役職");
    assert_eq!(back.work_slip.works[0].tracks[0].artist, "原画A");
    assert_eq!(back.work_slip.works[0].tracks[0].sheets, 42);
    assert!(back.work_slip.works[0].enable);
    assert!(back.show_head_dummy);
    assert_eq!(back.font_colors[..2], [[1, 2, 3], [4, 5, 6]]);

    // The rest of the form is still there, blank, because a file without the
    // whole of it is not the format.
    assert_eq!(back.work_slip.processes.len(), 3);
    assert_eq!(back.work_slip.works.len(), 2);
    assert_eq!(back.work_slip.works[0].tracks.len(), 7);
    assert!(!back.work_slip.works[1].enable);
    assert_eq!(back.work_slip.works[1].tracks.len(), 7);
    assert!(back.work_slip.works[1]
        .tracks
        .iter()
        .all(|t| t == &WorkTrack::default()));
}

/// A sheet with nothing written on the slip says so, and writes the same
/// empty form a saved sheet has.
#[test]
fn an_empty_work_slip_is_still_the_whole_form() {
    assert!(sample().work_slip.is_empty());
    let text = tdts::to_string(&sample(), &WriteOptions::default());
    assert!(text.contains("\"workSlip\""));
    assert!(text.contains("\"numberOfSheets\": 0"));
    let back = tdts::from_str(&text).unwrap();
    assert!(back.work_slip.is_empty(), "an empty slip came back filled");
    // And the usual colours are no colours of this sheet's own.
    assert!(back.font_colors.is_empty());
}

/// A file read as version 7 is written back as 7. Moving it to 10 behind the
/// caller's back is how a file stops opening in the application that wrote
/// it, and nothing shows the keys differ between the two.
#[test]
fn the_version_a_file_was_read_with_is_written_back() {
    let seven = tdts::from_str(&fixture("synthetic_v7.tdts")).unwrap();
    assert_eq!(seven.version, 7);
    assert_eq!(tdts::version(&seven), 7);
    let text = tdts::to_string(&seven, &WriteOptions::default());
    assert!(text.contains("\"version\": 7"), "the version was moved");
    assert_eq!(tdts::from_str(&text).unwrap().version, 7);

    // The saved sheet is 10 and stays 10.
    let ten = tdts::from_str(&fixture("saved_v10.tdts")).unwrap();
    assert_eq!(tdts::version(&ten), 10);

    // A sheet of this crate's own making is 10.
    assert_eq!(sample().version, 0);
    assert_eq!(tdts::version(&sample()), 10);
    assert!(tdts::to_string(&sample(), &WriteOptions::default()).contains("\"version\": 10"));
}

/// Version 5 keeps its time tables at the top level, a shape this crate
/// reads and does not write, so such a file comes back as 10 — an upgrade,
/// and not a `timeSheets` wrapper labelled 5.
#[test]
fn a_version_5_tdts_comes_back_as_10() {
    let body = x::to_value(&sample()).to_pretty();
    let old = format!("{}\n{}\n", tdts::HEADER, body);
    let s = tdts::from_str(&old).unwrap();
    assert_eq!(s.version, 5, "the version was not read");
    let text = tdts::to_string(&s, &WriteOptions::default());
    assert!(text.contains("\"version\": 10"), "a wrapper was labelled 5");
    assert!(text.contains("\"timeSheets\": ["));
}

/// A frame is a whole number from zero up, and a number that is not one is
/// not read as one. `1e30 as usize` is `usize::MAX`: a duration like that,
/// handed back as a real one, is a loop that does not end in whoever reads
/// the sheet next.
#[test]
fn a_number_that_cannot_be_a_frame_is_not_one() {
    let text = format!(
        "{}\n{}",
        x::HEADER,
        r#"{"timeTables":[{"duration":1e30,"fields":[{"tracks":[{"trackNo":0,"frames":[
            {"data":[{"id":0,"values":["1"]}],"frame":0},
            {"data":[{"id":0,"values":["2"]}],"frame":1.5},
            {"data":[{"id":0,"values":["3"]}],"frame":-1},
            {"data":[{"id":0,"values":["4"]}],"frame":1e30},
            {"data":[{"id":0,"values":["5"]}],"frame":6}
        ]}],"fieldId":0}],"name":"a","timeTableHeaders":[{"names":["A"],"fieldId":0}]}],"version":5}"#
    );
    let s = x::from_str(&text).unwrap();
    let t = &s.tables[0];
    // The three that are not frames are gone; the two that are, are there.
    assert_eq!(
        t.tracks[0]
            .frames
            .iter()
            .map(|(f, _)| *f)
            .collect::<Vec<_>>(),
        [0, 6]
    );
    // And the duration that is not one falls back to the last real frame.
    assert_eq!(t.duration, 6);
}

/// A line of dialogue or a camera move is written in a colour, as a cell is,
/// and comes back in it. It used to come back black, which no test saw
/// because the saved sheet this crate is checked against has no dialogue.
#[test]
fn a_coloured_line_keeps_its_colour() {
    let mut s = sample_with_camera();
    s.tables[0].dialogue.tracks[0].frames[0].1.font_color = 2;
    s.tables[0].camera.tracks[0].frames[1].1.font_color = 5;

    let back = tdts::from_str(&tdts::to_string(&s, &WriteOptions::default())).unwrap();
    let t = &back.tables[0];
    assert_eq!(
        t.dialogue.tracks[0].instruction_at(0).unwrap().font_color,
        2
    );
    assert_eq!(t.dialogue.tracks[0].at(0).unwrap(), ["A", "おはよう"]);
    assert_eq!(t.camera.tracks[0].instruction_at(11).unwrap().font_color, 5);
    // One with no colour of its own is still the first colour.
    assert_eq!(t.camera.tracks[0].instruction_at(0).unwrap().font_color, 0);
    assert_eq!(t.dialogue, s.tables[0].dialogue);
    assert_eq!(t.camera, s.tables[0].camera);

    // XDTS has no colours: the line survives, the colour does not.
    let x_back = x::from_str(&x::to_string(&s, &WriteOptions::default())).unwrap();
    assert_eq!(
        x_back.tables[0].dialogue.tracks[0].at(0).unwrap(),
        ["A", "おはよう"]
    );
    assert_eq!(
        x_back.tables[0].dialogue.tracks[0]
            .instruction_at(0)
            .unwrap()
            .font_color,
        0
    );
}

/// Insert `key: value` into the object at `path` (a list of object keys and
/// array indexes, as strings) of a parsed document.
fn insert_at(v: &mut json::Value, path: &[&str], key: &str, value: json::Value) {
    let mut at = v;
    for step in path {
        at = match at {
            json::Value::Object(m) => &mut m.iter_mut().find(|(k, _)| k == step).unwrap().1,
            json::Value::Array(a) => &mut a[step.parse::<usize>().unwrap()],
            _ => panic!("no {step}"),
        };
    }
    match at {
        json::Value::Object(m) => {
            m.push((key.into(), value));
            // TDTS keys are in alphabetical order at every level.
            m.sort_by(|a, b| a.0.cmp(&b.0));
        }
        _ => panic!("not an object"),
    }
}

/// A saved sheet with keys in it this crate has never heard of — at the top,
/// in a sheet, in the header, in the work slip, in a time table, and inside
/// `free` — comes back byte for byte, every one of them where the
/// application would have put it.
///
/// This is the test for the whole kind of mistake this crate kept making:
/// the direction, the name, the colours, the dummy frames and the work slip
/// were each a key it did not know, dropped on the way through, until each
/// was found and given a place. A key not found yet is now kept anyway.
#[test]
fn keys_this_crate_does_not_know_come_back_where_they_were() {
    let text = fixture("saved_v10.tdts");
    let mut v = json::parse(text.split_once('\n').unwrap().1).unwrap();
    let tag = |s: &str| json::Value::String(s.into());
    insert_at(&mut v, &[], "appVersion", tag("3.8.0"));
    insert_at(
        &mut v,
        &["timeSheets", "0"],
        "locked",
        json::Value::Bool(true),
    );
    insert_at(
        &mut v,
        &["timeSheets", "0", "free"],
        "note",
        tag("free is kept with what is in it"),
    );
    insert_at(&mut v, &["timeSheets", "0", "header"], "title", tag("夢"));
    insert_at(
        &mut v,
        &["timeSheets", "0", "header", "workSlip"],
        "stamp",
        tag("済"),
    );
    insert_at(
        &mut v,
        &["timeSheets", "0", "timeTables", "0"],
        "books",
        json::Value::Array(vec![json::Value::obj()
            .with("fieldId", 0u32)
            .with("tracks", json::Value::Array(Vec::new()))]),
    );
    let with_unknowns = format!("{}\n{}\n", tdts::HEADER, v.to_pretty_indent(4));

    let sheet = tdts::from_str(&with_unknowns).unwrap();
    assert_eq!(sheet.extra.len(), 1);
    assert_eq!(sheet.header_extra.len(), 1);
    assert_eq!(sheet.work_slip.extra.len(), 1);
    assert_eq!(sheet.tables[0].extra.len(), 1);
    // `locked`, and `free` because there is something in it now.
    assert_eq!(sheet.cut_extra.len(), 2);

    let again = tdts::to_string(&sheet, &WriteOptions::default());
    assert_eq!(
        again, with_unknowns,
        "a key this crate does not know was lost or moved"
    );
}

/// XDTS keeps them too, at the end of their object, because XDTS's order is
/// not alphabetical and there is nowhere better to put them.
#[test]
fn xdts_keeps_keys_it_does_not_know() {
    let mut text = x::to_string(&sample(), &WriteOptions::default());
    text = text.replacen("\"version\":5", "\"version\":5,\n\"tool\":\"x\"", 1);
    text = text.replacen("\"scene\":\"3\"", "\"scene\":\"3\",\n\"take\":2", 1);
    text = text.replacen(
        "\"name\":\"cut012\"",
        "\"name\":\"cut012\",\n\"rate\":24",
        1,
    );

    let s = x::from_str(&text).unwrap();
    assert_eq!(s.extra[0].0, "tool");
    assert_eq!(s.header_extra[0].0, "take");
    assert_eq!(s.tables[0].extra[0].0, "rate");

    let back = x::from_str(&x::to_string(&s, &WriteOptions::default())).unwrap();
    assert_eq!(back.extra, s.extra);
    assert_eq!(back.header_extra, s.header_extra);
    assert_eq!(back.tables[0].extra, s.tables[0].extra);
}

/// A key kept from one format is not written into the other. `books` from a
/// TDTS file has no business in an XDTS one, and `rate` from an XDTS file
/// none in a TDTS one.
#[test]
fn a_kept_key_stays_in_its_own_format() {
    let seven = tdts::from_str(&fixture("synthetic_v7.tdts")).unwrap();
    assert!(seven.tables[0].extra.iter().any(|(k, _)| k == "books"));
    assert!(!x::to_string(&seven, &WriteOptions::default()).contains("books"));
    // Written back as TDTS, it is still there.
    assert!(tdts::to_string(&seven, &WriteOptions::default()).contains("\"books\""));

    let text = x::to_string(&sample(), &WriteOptions::default()).replacen(
        "\"name\":\"cut012\"",
        "\"name\":\"cut012\",\n\"rate\":24",
        1,
    );
    let s = x::from_str(&text).unwrap();
    assert!(s.tables[0].extra.iter().any(|(k, _)| k == "rate"));
    assert!(!tdts::to_string(&s, &WriteOptions::default()).contains("rate"));
}

/// A key this crate reads but the format being read does not write is kept
/// too. `direction` is a TDTS key; an XDTS file that has one gets it back.
#[test]
fn a_key_the_other_format_models_is_kept_as_well() {
    let text = x::to_string(&sample(), &WriteOptions::default()).replacen(
        "\"name\":\"cut012\"",
        "\"name\":\"cut012\",\n\"direction\":\"PAN\"",
        1,
    );
    let s = x::from_str(&text).unwrap();
    assert_eq!(s.tables[0].direction, "PAN");
    assert!(x::to_string(&s, &WriteOptions::default()).contains("\"direction\":\"PAN\""));
}

/// A version no specification has is read, and read as written. Files
/// saying 11 exist (DiTiS's first releases wrote it); the cells in them are
/// whatever the file says, `×` included.
#[test]
fn an_unknown_version_is_read_as_written() {
    let text = format!(
        "{}\n{{\"timeTables\":[{{\"duration\":4,\"fields\":[{{\"fieldId\":0,\"tracks\":[{{\"frames\":[{{\"data\":[{{\"id\":0,\"values\":[\"1\"]}}],\"frame\":0}},{{\"data\":[{{\"id\":0,\"values\":[\"1\"]}}],\"frame\":2}},{{\"data\":[{{\"id\":0,\"values\":[\"×\"]}}],\"frame\":3}}],\"trackNo\":0}}]}}],\"name\":\"t\",\"timeTableHeaders\":[{{\"fieldId\":0,\"names\":[\"A\"]}}]}}],\"version\":11}}",
        x::HEADER
    );
    let s = x::from_str(&text).unwrap();
    let values: Vec<_> = s.tables[0].tracks[0]
        .frames
        .iter()
        .map(|(f, c)| (*f, c.value.as_str()))
        .collect();
    assert_eq!(values, [(0, "1"), (2, "1"), (3, "×")]);
}

/// What a `timeSheets[]` entry has beside its header and its sheets belongs
/// to the cut, each cut its own, and stays with it however its sheets are
/// reordered or removed.
#[test]
fn a_cuts_own_keys_stay_with_the_cut() {
    let mut v = json::parse(fixture("cuts_v10.tdts").split_once('\n').unwrap().1).unwrap();
    if let json::Value::Object(root) = &mut v {
        for (k, cuts) in root.iter_mut() {
            let (true, json::Value::Array(cuts)) = (k == "timeSheets", cuts) else {
                continue;
            };
            for (i, cut) in cuts.iter_mut().enumerate() {
                if let json::Value::Object(m) = cut {
                    m.push(("locked".into(), json::Value::from(i as i64)));
                    m.sort_by(|a, b| a.0.cmp(&b.0));
                }
            }
        }
    }
    let text = format!("{}\n{}\n", tdts::HEADER, v.to_pretty_indent(4));
    let mut cuts = tdts::cuts_from_str(&text).unwrap();
    let locked = |s: &Sheet| {
        s.cut_extra
            .iter()
            .find(|(k, _)| k == "locked")
            .map(|(_, v)| v.to_text())
    };
    assert_eq!(locked(&cuts[0]).as_deref(), Some("0"));
    assert_eq!(locked(&cuts[1]).as_deref(), Some("1"));
    assert_eq!(tdts::cuts_to_string(&cuts, &WriteOptions::default()), text);

    // A cut with its sheets taken away still has its keys.
    cuts[1].tables.clear();
    let again =
        tdts::cuts_from_str(&tdts::cuts_to_string(&cuts, &WriteOptions::default())).unwrap();
    assert_eq!(locked(&again[1]).as_deref(), Some("1"));
}

/// `cuts_from_bytes` reads every cut of any format: a TDTS file of several
/// cuts as several sheets, which `from_bytes` refuses, and any other file as
/// the one sheet `from_bytes` reads.
#[test]
fn every_cut_of_any_file_is_read() {
    let several = fixture("cuts_v10.tdts");
    assert!(matches!(
        xdts::from_bytes(several.as_bytes()),
        Err(xdts::Error::Cuts(2))
    ));
    let cuts = xdts::cuts_from_bytes(several.as_bytes()).unwrap();
    let numbers: Vec<_> = cuts.iter().map(|c| c.cut.as_str()).collect();
    assert_eq!(numbers, ["12", "13"]);

    for name in [
        "csp_5_1_5_camera.xdts",
        "saved_v10.tdts",
        "synthetic.tnz",
        "ditis_new.ditis",
        "remaptria_sjis.sts",
    ] {
        let bytes =
            std::fs::read(format!("{}/tests/data/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap();
        assert_eq!(
            xdts::cuts_from_bytes(&bytes).unwrap(),
            [xdts::from_bytes(&bytes).unwrap()],
            "{name}"
        );
    }
}

/// 東映デジタルタイムシート v3.8.0 saves `"version": 11`, a `free` that is an
/// empty array where v2.45.0 saved an empty object, and the books placed
/// between the ACTION columns as `books`: a sheet it saved with two books in
/// it, and one with nothing in it, are read and written back byte for byte.
#[test]
fn books_saved_by_version_3_8_0() {
    for name in ["books_v11.tdts", "empty_v11.tdts"] {
        let text = fixture(name);
        let s = tdts::from_str(&text).unwrap();
        assert_eq!(s.version, 11, "{name}");
        assert_eq!(tdts::version(&s), 11, "{name}");
        assert_eq!(
            tdts::to_string(&s, &WriteOptions::default()),
            text,
            "{name} did not survive this crate"
        );
    }

    // Each book is a track of field 0's books: the names stacked at one
    // place, and how many ACTION columns stand to the left of it.
    let s = tdts::from_str(&fixture("books_v11.tdts")).unwrap();
    let books = s.tables[0]
        .extra
        .iter()
        .find(|(k, _)| k == "books")
        .map(|(_, v)| v.clone())
        .expect("the books were not kept");
    let books = books.as_array().unwrap();
    assert_eq!(books.len(), 1);
    assert_eq!(books[0].get("fieldId").and_then(|f| f.as_index()), Some(0));
    let tracks: Vec<(Vec<String>, u32)> = books[0]
        .get("tracks")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|t| {
            (
                t.get("texts")
                    .unwrap()
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(json::Value::to_text)
                    .collect(),
                t.get("trackNo").unwrap().as_index().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        tracks,
        [
            (vec!["BOOK1".to_string()], 1),
            (vec!["BG".to_string(), "BOOK2".to_string()], 2),
        ]
    );

    // A sheet with no book has no `books` at all.
    let empty = fixture("empty_v11.tdts");
    assert!(!empty.contains("books"));
}

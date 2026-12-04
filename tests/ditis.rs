//! DiTiS's own file.
//!
//! Both fixtures were written by DiTiS's own code — `buildDitisJson` from
//! `js/fileOperations.js`, run under Node — so they are the application's
//! output, not an imitation of it (see NOTICE). `ditis_new.ditis` is a sheet
//! as `createNewSheet` makes it, then edited; `ditis_imported.ditis` is an
//! XDTS sheet brought in by `importExchangeTimesheet`, which is the sheet
//! DiTiS keeps its source document in.

use xdts::{ditis, Format, Sheet, TimeTable, Track, WriteOptions, NULL_CELL, TICK_1};

const NEW: &str = include_str!("data/ditis_new.ditis");
const IMPORTED: &str = include_str!("data/ditis_imported.ditis");

fn values(t: &Track) -> Vec<(usize, &str)> {
    t.frames
        .iter()
        .map(|(f, c)| (*f, c.value.as_str()))
        .collect()
}

#[test]
fn a_new_sheet_reads_as_its_changes_and_writes_back_byte_for_byte() {
    let s = ditis::from_str(NEW).unwrap();
    assert_eq!(s.read_from, Some(Format::Ditis));
    let t = &s.tables[0];
    assert_eq!(t.name, "Sheet1");
    assert_eq!(t.duration, 12);
    assert_eq!(t.columns.len(), 26);
    assert_eq!(&t.columns[..2], ["A", "背景"]);

    // The same changes DiTiS's own XDTS export works out of this file.
    assert_eq!(
        values(&t.tracks[0]),
        [
            (0, "1"),
            (3, "2"),
            (5, NULL_CELL),
            (6, TICK_1),
            (8, "3"),
            (10, NULL_CELL),
        ]
    );
    assert_eq!(values(&t.tracks[1]), [(0, "5")]);
    assert!(t.tracks[2].frames.is_empty());

    // fps, the page size, the inserted and disabled rows: kept, in the
    // file's order, with the keys the model has in their places.
    let keys: Vec<_> = t.extra.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(
        keys,
        [
            "name",
            "fps",
            "layers",
            "frames",
            "framePageSize",
            "data",
            "insertedFrames",
            "disabledFrames"
        ]
    );

    assert_eq!(ditis::to_string(&s, &WriteOptions::default()).unwrap(), NEW);
    assert_eq!(xdts::from_str(NEW).unwrap(), s);
}

#[test]
fn an_imported_sheet_writes_back_byte_for_byte() {
    let s = ditis::from_str(IMPORTED).unwrap();
    let t = &s.tables[0];
    assert_eq!(t.duration, 48);
    assert_eq!(
        values(&t.tracks[0]),
        [(0, "1"), (6, "2"), (12, "3"), (24, "4")]
    );
    // DiTiS filled this column with × to the end: it is empty, and it is
    // written back as the × it was.
    assert!(t.tracks[1].frames.is_empty());
    assert!(t.extra.iter().any(|(k, _)| k == "timesheetSource"));

    // `frames` where DiTiS put it, and its × as they were.
    assert_eq!(
        ditis::to_string(&s, &WriteOptions::default()).unwrap(),
        IMPORTED
    );
}

#[test]
fn a_changed_cell_writes_data_from_the_model() {
    let mut s = ditis::from_str(NEW).unwrap();
    s.tables[0].tracks[1].frames = vec![(0, "7".into()), (6, NULL_CELL.into())];
    s.tables[0].name = "renamed".into();
    let text = ditis::to_string(&s, &WriteOptions::default()).unwrap();
    let back = ditis::from_str(&text).unwrap();
    assert_eq!(back.tables[0].name, "renamed");
    assert_eq!(back.tables[0].tracks, s.tables[0].tracks);
    // The rest of the sheet is as it was, keys and order and all.
    let keys = |s: &Sheet| {
        s.tables[0]
            .extra
            .iter()
            .map(|(k, _)| k.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(keys(&back), keys(&s));
}

#[test]
fn a_sheet_from_elsewhere_is_written_as_a_new_ditis_sheet() {
    let s = Sheet {
        tables: vec![TimeTable {
            duration: 4,
            columns: vec!["A".into(), "B".into()],
            tracks: vec![Track {
                frames: vec![(0, "1".into()), (2, NULL_CELL.into())],
            }],
            ..TimeTable::default()
        }],
        ..Sheet::default()
    };
    let text = ditis::to_string(&s, &WriteOptions { pretty: false }).unwrap();
    assert_eq!(
        text,
        r#"{"version":"1.0","sheets":[{"name":"Sheet1","fps":24,"layers":["A","B"],"frames":4,"framePageSize":4,"data":[["1","1"]],"insertedFrames":[],"disabledFrames":[]}]}"#
    );

    // Keys another format kept do not leak into a DiTiS file.
    let x = xdts::xdts::from_str(include_str!("data/csp_5_1_5_camera.xdts")).unwrap();
    let text = ditis::to_string(&x, &WriteOptions::default()).unwrap();
    assert!(text.contains("\"fps\": 24"));
    assert_eq!(ditis::from_str(&text).unwrap().tables.len(), x.tables.len());
}

#[test]
fn an_older_file_with_layers_by_id_reads() {
    let s = ditis::from_str(
        r#"{"version":"1.0","sheets":[{"name":"old","frames":3,
            "layers":[{"id":"L1","name":"A"},{"id":"L2","name":"B"}],
            "data":{"1":{"L1":"1","L2":"2"},"2":{"L1":"1"},"3":{"L1":"3","L2":"2"}}}]}"#,
    )
    .unwrap();
    let t = &s.tables[0];
    assert_eq!(t.columns, ["A", "B"]);
    assert_eq!(values(&t.tracks[0]), [(0, "1"), (2, "3")]);
    assert_eq!(values(&t.tracks[1]), [(0, "2"), (1, NULL_CELL), (2, "2")]);
}

#[test]
fn what_is_not_a_ditis_file_is_an_error() {
    assert!(ditis::from_str("[]").is_err());
    assert!(ditis::from_str(r#"{"sheets":[]}"#).is_err());
    assert!(ditis::from_str(r#"{"sheets":[{"name":"x"}]}"#).is_err());
}

/// A scene's frame rate reaches DiTiS. It used to be written as 24 whatever
/// the scene said, because the rate was not read.
#[test]
fn a_scenes_frame_rate_reaches_ditis() {
    let scene = include_str!("data/synthetic.tnz");
    assert_eq!(
        xdts::tnz::from_str(scene).unwrap().tables[0].fps,
        Some(24.0)
    );
    let thirty = scene.replacen(
        "<fps>\n          24 \n        </fps>",
        "<fps>\n          30 \n        </fps>",
        1,
    );
    assert_ne!(thirty, scene, "the fixture's <fps> moved");
    let sheet = xdts::tnz::from_str(&thirty).unwrap();
    assert_eq!(sheet.tables[0].fps, Some(30.0));
    let out = ditis::to_string(&sheet, &WriteOptions::default()).unwrap();
    assert!(out.contains("\"fps\": 30"), "{out}");
    assert_eq!(ditis::from_str(&out).unwrap().tables[0].fps, Some(30.0));
}

/// A DiTiS sheet's rate is the model's: read, changed, and written back in
/// its place, the rest of the file as it was. A sheet from a format with no
/// rate gets DiTiS's own 24.
#[test]
fn a_ditis_frame_rate_is_read_and_written() {
    let mut s = ditis::from_str(NEW).unwrap();
    assert_eq!(s.tables[0].fps, Some(24.0));
    s.tables[0].fps = Some(29.97);
    let out = ditis::to_string(&s, &WriteOptions::default()).unwrap();
    assert_eq!(out, NEW.replacen("\"fps\": 24", "\"fps\": 29.97", 1));

    let csp = xdts::xdts::from_str(include_str!("data/csp_5_1_5_camera.xdts")).unwrap();
    assert_eq!(csp.tables[0].fps, None);
    let out = ditis::to_string(&csp, &WriteOptions::default()).unwrap();
    assert!(out.contains("\"fps\": 24"), "{out}");
}

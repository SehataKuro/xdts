//! The p1 extension's marks, held beside the drawing they are on.
//!
//! A tool that tells keys, in-between references and in-between
//! instructions apart — CLIP STUDIO PAINT's in-between labels against the
//! cells newly given on a frame, say — writes them as
//! [`OPTION_KEYFRAME`], [`OPTION_REFERENCEFRAME`] and [`TICK_1`]. Deciding
//! which is which is that tool's business; holding what it decided, on the
//! right drawing on the right frame, through a file and back, is this
//! crate's, and is what is checked here.

use xdts::{
    ditis, json, tdts, xdts as x, Cell, Field, Format, LossKind, Sheet, TimeTable, Track,
    ValueTrack, WriteOptions, CEL_MARK_1, CEL_MARK_2, HYPHEN, NULL_CELL, OPTION_KEYFRAME,
    OPTION_REFERENCEFRAME, TICK_1,
};

fn sheet_of(frames: Vec<(usize, Cell)>) -> Sheet {
    Sheet {
        cut: "1".into(),
        scene: "1".into(),
        tables: vec![TimeTable {
            name: "t".into(),
            duration: 12,
            columns: vec!["A".into()],
            tracks: vec![Track { frames }],
            ..TimeTable::default()
        }],
        ..Sheet::default()
    }
}

fn key(v: &str) -> Cell {
    Cell::marked(v, [OPTION_KEYFRAME])
}

fn reference(v: &str) -> Cell {
    Cell::marked(v, [OPTION_REFERENCEFRAME])
}

fn xdts_round_trip(s: &Sheet) -> Sheet {
    x::from_str(&x::to_string(s, &WriteOptions::default())).unwrap()
}

fn frames(s: &Sheet) -> &[(usize, Cell)] {
    &s.tables[0].tracks[0].frames
}

/// The same drawing number is a key on one frame and a reference on
/// another: two change points with the same value and different marks, and
/// neither swallows the other.
#[test]
fn one_drawing_can_carry_different_marks() {
    let s = sheet_of(vec![
        (0, key("1")),
        (4, reference("1")),
        (8, NULL_CELL.into()),
    ]);
    let back = xdts_round_trip(&s);
    assert_eq!(frames(&back), frames(&s));
    assert!(frames(&back)[0].1.has(OPTION_KEYFRAME));
    assert!(frames(&back)[1].1.has(OPTION_REFERENCEFRAME));
}

/// A drawing given again where it is already showing is a cell given anew,
/// and stays one: it is not folded into the hold before it.
#[test]
fn a_drawing_given_again_is_kept_as_given() {
    let s = sheet_of(vec![(0, "1".into()), (3, "1".into()), (6, "2".into())]);
    let back = xdts_round_trip(&s);
    assert_eq!(frames(&back).len(), 3);
    let tdts_back = tdts::from_str(&tdts::to_string(&s, &WriteOptions::default())).unwrap();
    assert_eq!(frames(&tdts_back), frames(&s));

    // DiTiS stores a value on every frame and cannot tell the two apart; the
    // report says so, and only for a sheet that has one.
    let losses = s.losses(Format::Ditis);
    let repeated: Vec<_> = losses
        .iter()
        .filter(|l| l.kind == LossKind::Repeated)
        .collect();
    assert_eq!(repeated.len(), 1);
    assert_eq!(repeated[0].frame, Some(3));
    let plain = sheet_of(vec![(0, "1".into()), (6, "2".into())]);
    assert!(!plain
        .losses(Format::Ditis)
        .iter()
        .any(|l| l.kind == LossKind::Repeated));
}

/// A reference, then an in-between instruction on the very next frame: the
/// mark stays on the drawing's frame, and ○ on the frame after it.
#[test]
fn a_reference_then_an_in_between() {
    let s = sheet_of(vec![
        (0, key("1")),
        (3, reference("5")),
        (4, TICK_1.into()),
        (5, key("9")),
    ]);
    let back = xdts_round_trip(&s);
    assert_eq!(frames(&back), frames(&s));
    assert_eq!(back.tables[0].tracks[0].value_at(4), Some(TICK_1));
    assert!(back.tables[0].tracks[0]
        .at(3)
        .unwrap()
        .has(OPTION_REFERENCEFRAME));
    assert!(back.tables[0].tracks[0].at(4).unwrap().options.is_empty());
}

/// Marks either side of an empty cell belong to the drawings, not to the
/// empty cell between them.
#[test]
fn marks_around_an_empty_cell() {
    let s = sheet_of(vec![
        (0, key("1")),
        (2, NULL_CELL.into()),
        (4, key("1")),
        (6, NULL_CELL.into()),
        (7, reference("2")),
    ]);
    let back = xdts_round_trip(&s);
    assert_eq!(frames(&back), frames(&s));
    for (f, cell) in frames(&back) {
        assert_eq!(
            cell.value == NULL_CELL,
            cell.options.is_empty(),
            "frame {f}"
        );
    }
}

/// A mark makes a sheet p1, and a camera position goes in beside it under
/// version 5, as CLIP STUDIO PAINT EX 5.1.5 writes a position. The two are
/// unrelated and a sheet can have both.
#[test]
fn a_camera_position_and_p1_together() {
    let mut s = sheet_of(vec![(0, key("1"))]);
    s.tables[0].camera = Field {
        columns: vec!["1".into()],
        tracks: vec![ValueTrack {
            frames: vec![(0, ["PAN", "0", "0", "100", "0", "0", "0"].into())],
        }],
    };
    let text = x::to_string(&s, &WriteOptions::default());
    let v = json::parse(text.split_once('\n').unwrap().1).unwrap();
    assert_eq!(v.get("version").and_then(|n| n.as_index()), Some(5));
    assert_eq!(v.get("subversion").map(|n| n.to_text()), Some("p1".into()));
    let back = x::from_str(&text).unwrap();
    assert_eq!(frames(&back), frames(&s));
    assert_eq!(back.tables[0].camera, s.tables[0].camera);
}

/// An option this crate does not know is a string like the others, and
/// comes back as it went in.
#[test]
fn an_unknown_option_is_kept() {
    let s = sheet_of(vec![(
        0,
        Cell::marked("1", ["OPTION_SOMETHING_ELSE", OPTION_KEYFRAME]),
    )]);
    let back = xdts_round_trip(&s);
    assert_eq!(
        frames(&back)[0].1.options,
        ["OPTION_SOMETHING_ELSE", OPTION_KEYFRAME]
    );
}

/// The marks only add: a reader that knows neither spelling of them —
/// dropping p1's `options` and `subversion`, and the cell marks of `id` 1 —
/// reads the same drawings on the same frames.
#[test]
fn a_reader_without_the_marks_reads_the_same_drawings() {
    let s = sheet_of(vec![
        (0, key("1")),
        (3, reference("2")),
        (5, TICK_1.into()),
        (6, HYPHEN.into()),
        (8, NULL_CELL.into()),
    ]);
    let text = x::to_string(&s, &WriteOptions::default());
    let mut v = json::parse(text.split_once('\n').unwrap().1).unwrap();
    strip(&mut v);
    let plain = x::from_value(&v).unwrap();
    let values = |s: &Sheet| -> Vec<(usize, String)> {
        frames(s)
            .iter()
            .map(|(f, c)| (*f, c.value.clone()))
            .collect()
    };
    assert_eq!(values(&plain), values(&s));
    assert!(frames(&plain).iter().all(|(_, c)| c.options.is_empty()));

    fn strip(v: &mut json::Value) {
        match v {
            json::Value::Object(m) => {
                m.retain(|(k, _)| k != "options" && k != "subversion");
                m.iter_mut().for_each(|(_, v)| strip(v));
            }
            json::Value::Array(a) => {
                a.retain(|x| x.get("id").and_then(|i| i.as_index()) != Some(1));
                a.iter_mut().for_each(strip);
            }
            _ => {}
        }
    }
}

/// A reader of the 2026-12-01 specification alone — which has the cell
/// marks of `id` 1 and not p1 — finds the same marks on the same drawings.
#[test]
fn a_reader_of_the_official_marks_alone_reads_them() {
    let s = sheet_of(vec![(0, key("1")), (3, reference("2")), (6, "3".into())]);
    let text = x::to_string(&s, &WriteOptions::default());
    let mut v = json::parse(text.split_once('\n').unwrap().1).unwrap();
    strip_p1(&mut v);
    assert!(!json::Value::to_compact(&v).contains("OPTION_"));
    assert_eq!(frames(&x::from_value(&v).unwrap()), frames(&s));

    fn strip_p1(v: &mut json::Value) {
        match v {
            json::Value::Object(m) => {
                m.retain(|(k, _)| k != "options" && k != "subversion");
                m.iter_mut().for_each(|(_, v)| strip_p1(v));
            }
            json::Value::Array(a) => a.iter_mut().for_each(strip_p1),
            _ => {}
        }
    }
}

/// A marked cell is written as the specification has it: its instruction,
/// then one item of `id` 1 for each mark.
#[test]
fn a_marked_cell_is_written_with_its_official_marks() {
    let s = sheet_of(vec![(0, key("1")), (3, reference("2")), (6, "3".into())]);
    let text = x::to_string(&s, &WriteOptions::default());
    let v = json::parse(text.split_once('\n').unwrap().1).unwrap();
    let frames = v.get("timeTables").unwrap().as_array().unwrap()[0]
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
        .unwrap()
        .to_vec();
    let items = |i: usize| -> Vec<(u32, String)> {
        frames[i]
            .get("data")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .map(|d| {
                (
                    d.get("id").unwrap().as_index().unwrap(),
                    d.get("values").unwrap().as_array().unwrap()[0].to_text(),
                )
            })
            .collect()
    };
    assert_eq!(
        items(0),
        [(0, "1".to_string()), (1, CEL_MARK_1.to_string())]
    );
    assert_eq!(
        items(1),
        [(0, "2".to_string()), (1, CEL_MARK_2.to_string())]
    );
    assert_eq!(items(2), [(0, "3".to_string())]);
}

/// A mark the specification does not define is not a mark: 東映デジタル
/// タイムシート v3.8.0 keeps an imported `CEL_MARK_1` as `CEL_M`, cut to five
/// characters, and that is read as the drawing alone.
#[test]
fn an_undefined_mark_is_not_read_as_one() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/incoming/tdts/v3.8.0/marks_export_action.xdts"
    ))
    .unwrap();
    let s = x::from_str(&text).unwrap();
    let values: Vec<_> = frames(&s)
        .iter()
        .map(|(f, c)| (*f, c.value.as_str(), c.options.len()))
        .collect();
    assert_eq!(
        values,
        [(0, "1", 0), (6, "2", 0), (12, "3", 0), (18, "4", 0)]
    );
}

/// TDTS and DiTiS have no place for the marks: the drawings go through
/// without them, and the report says which column lost them, from where.
#[test]
fn a_format_without_p1_keeps_the_drawings_and_says_what_it_dropped() {
    let s = sheet_of(vec![(0, "1".into()), (3, reference("2")), (6, key("3"))]);
    for to in [Format::Tdts, Format::Ditis] {
        let marks: Vec<_> = s
            .losses(to)
            .into_iter()
            .filter(|l| l.kind == LossKind::Marks)
            .collect();
        assert_eq!(marks.len(), 1, "{to:?}");
        assert_eq!((marks[0].column, marks[0].frame), (Some(0), Some(3)));
    }
    let back = tdts::from_str(&tdts::to_string(&s, &WriteOptions::default())).unwrap();
    let values: Vec<_> = frames(&back)
        .iter()
        .map(|(f, c)| (*f, c.value.as_str()))
        .collect();
    assert_eq!(values, [(0, "1"), (3, "2"), (6, "3")]);
    let back = ditis::from_str(&ditis::to_string(&s, &WriteOptions::default()).unwrap()).unwrap();
    assert_eq!(back.tables[0].tracks[0].value_at(7), Some("3"));
}

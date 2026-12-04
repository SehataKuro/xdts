//! What a sheet would lose in another format, said before it is written.

use xdts::{
    ditis, sts, tdts, xdts as x, Cell, Field, Format, Instruction, Loss, LossKind, Sheet,
    TimeTable, Track, ValueTrack, WorkSlip, WriteOptions, OPTION_KEYFRAME, TICK_1,
};

const ALL: [Format; 4] = [Format::Xdts, Format::Tdts, Format::Ditis, Format::Sts];

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!("{}/tests/data/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn kinds(losses: &[Loss]) -> Vec<LossKind> {
    losses.iter().map(|l| l.kind.clone()).collect()
}

/// Whether the writer for `to` takes this sheet.
fn writes(sheet: &Sheet, to: Format) -> bool {
    let opts = WriteOptions::default();
    match to {
        Format::Xdts => {
            x::to_string(sheet, &opts);
            true
        }
        Format::Tdts => {
            tdts::to_string(sheet, &opts);
            true
        }
        Format::Ditis => ditis::to_string(sheet, &opts).is_ok(),
        Format::Sts => sts::to_bytes(sheet).is_ok(),
        _ => unreachable!(),
    }
}

/// A sheet with a little of everything any one format holds.
fn everything() -> Sheet {
    let cells = Track {
        frames: vec![
            (0, Cell::marked("1", [OPTION_KEYFRAME])),
            (2, TICK_1.into()),
            (
                4,
                Cell {
                    value: "a0001".into(),
                    options: vec![],
                    font_color: 2,
                },
            ),
        ],
    };
    let table = TimeTable {
        name: "cut012".into(),
        duration: 12,
        columns: vec!["A".into()],
        tracks: vec![cells],
        dialogue: Field {
            columns: vec!["S1".into()],
            tracks: vec![ValueTrack {
                frames: vec![(1, ["A", "おはよう"].into())],
            }],
        },
        camera: Field {
            columns: vec!["1".into()],
            tracks: vec![ValueTrack {
                frames: vec![(
                    0,
                    Instruction {
                        values: vec!["PAN".into()],
                        font_color: 1,
                    },
                )],
            }],
        },
        direction: "◇PAN A→B".into(),
        color: 1,
        head_dummy: 24,
        ..TimeTable::default()
    };
    Sheet {
        cut: "12".into(),
        scene: "3".into(),
        episode: "7".into(),
        operator: "nobody".into(),
        work_slip: WorkSlip {
            memo: "memo".into(),
            ..WorkSlip::default()
        },
        tables: vec![table],
        ..Sheet::default()
    }
}

#[test]
fn each_format_loses_what_it_has_no_place_for() {
    let s = everything();
    use LossKind::*;
    assert_eq!(
        kinds(&s.losses(Format::Xdts)),
        [
            Episode,
            WorkSlip,
            Direction,
            SheetColor,
            DummyFrames,
            TextColors
        ]
    );
    assert_eq!(kinds(&s.losses(Format::Tdts)), [Marks]);
    assert_eq!(
        kinds(&s.losses(Format::Ditis)),
        [
            Cut,
            Scene,
            Operator,
            Episode,
            WorkSlip,
            Direction,
            SheetColor,
            DummyFrames,
            Dialogue,
            Camera,
            TextColors,
            Marks,
        ]
    );
    let sts = s.losses(Format::Sts);
    assert!(kinds(&sts).contains(&InBetweens));
    assert!(kinds(&sts).contains(&Name));
    let refused: Vec<_> = sts.iter().filter(|l| l.refused).collect();
    assert_eq!(refused.len(), 1);
    assert_eq!(refused[0].kind, Drawing("a0001".into()));
    assert_eq!((refused[0].column, refused[0].frame), (Some(0), Some(4)));
    assert_eq!(
        refused[0].to_string(),
        "sheet 1 \"cut012\", column 1 \"A\", frame 5: STS holds drawing numbers from 1 to 65535, not \"a0001\""
    );
}

/// Only what the sheet holds: a sheet of nothing but cells loses nothing in
/// any format that holds cells.
#[test]
fn a_sheet_of_plain_cells_loses_nothing() {
    let s = Sheet {
        tables: vec![TimeTable {
            duration: 6,
            columns: vec!["A".into()],
            tracks: vec![Track {
                frames: vec![(0, "1".into()), (3, "2".into())],
            }],
            ..TimeTable::default()
        }],
        ..Sheet::default()
    };
    for to in ALL {
        assert_eq!(s.losses(to), [], "{to:?}");
    }
}

/// A sheet read from a file loses nothing written back to that format.
#[test]
fn nothing_is_lost_going_home() {
    for (name, home) in [
        ("csp_5_1_5_camera2.xdts", Format::Xdts),
        ("synthetic_v5.xdts", Format::Xdts),
        ("saved_v10.tdts", Format::Tdts),
        ("synthetic_v7.tdts", Format::Tdts),
        ("ditis_new.ditis", Format::Ditis),
        ("ditis_imported.ditis", Format::Ditis),
    ] {
        let s = xdts::from_str(&fixture(name)).unwrap();
        assert_eq!(s.losses(home), [], "{name}");
    }
}

/// What was kept for one format is named when it goes to another, by key:
/// DiTiS's `timesheetSource`, say. The model's own keys are not among them,
/// the frame rate included, which has a place in the model now.
#[test]
fn a_formats_own_keys_are_named() {
    let s = ditis::from_str(&fixture("ditis_imported.ditis")).unwrap();
    let keys = s
        .losses(Format::Xdts)
        .into_iter()
        .find_map(|l| match l.kind {
            LossKind::Keys(k) if l.table == Some(0) => Some(k),
            _ => None,
        })
        .unwrap();
    assert!(keys.contains(&"timesheetSource".to_string()), "{keys:?}");
    assert!(!keys.contains(&"data".to_string()), "{keys:?}");
    assert!(!keys.contains(&"fps".to_string()), "{keys:?}");

    let seven = tdts::from_str(&fixture("synthetic_v7.tdts")).unwrap();
    assert!(seven
        .losses(Format::Xdts)
        .iter()
        .any(|l| matches!(&l.kind, LossKind::Keys(k) if k.contains(&"books".to_string()))));
}

/// The report says a write will be refused exactly when the writer refuses
/// it, over a few thousand sheets built to hit each refusal and miss it.
#[test]
fn a_refusal_in_the_report_is_a_refusal_from_the_writer() {
    let values = [
        "1",
        "2",
        "65535",
        "65536",
        "0",
        "a1",
        "",
        "SYMBOL_NULL_CELL",
        "SYMBOL_HYPHEN",
        TICK_1,
    ];
    let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % n as u64) as usize
    };
    for _ in 0..3000 {
        // The two at STS's limit are long to write, and only need to be met
        // now and then.
        let duration = match next(40) {
            0 => 65535,
            1 => 65536,
            n => [0, 1, 5, 8][n % 4],
        };
        let tables = (0..[1, 1, 1, 0, 2][next(5)])
            .map(|_| {
                let columns = next(4);
                TimeTable {
                    duration,
                    columns: (0..columns)
                        .map(|c| {
                            if next(20) == 0 {
                                "x".repeat(256)
                            } else {
                                format!("C{c}")
                            }
                        })
                        .collect(),
                    tracks: (0..columns)
                        .map(|_| Track {
                            frames: (0..next(5))
                                .map(|_| (next(10), values[next(values.len())].into()))
                                .collect(),
                        })
                        .collect(),
                    ..TimeTable::default()
                }
            })
            .collect();
        let sheet = Sheet {
            tables,
            ..Sheet::default()
        };
        for to in ALL {
            let refused = sheet.losses(to).iter().any(|l| l.refused);
            assert_eq!(refused, !writes(&sheet, to), "{to:?}: {sheet:?}");
        }
    }
}

/// The frame rate is lost only where it is not 24: XDTS, TDTS and STS have
/// no frame rate, and are read as 24.
#[test]
fn a_frame_rate_other_than_24_is_lost_where_there_is_no_place_for_it() {
    let at = |fps: Option<f64>| Sheet {
        tables: vec![TimeTable {
            duration: 6,
            fps,
            ..TimeTable::default()
        }],
        ..Sheet::default()
    };
    let fps = |s: &Sheet, to: Format| -> Vec<LossKind> {
        s.losses(to)
            .into_iter()
            .map(|l| l.kind)
            .filter(|k| matches!(k, LossKind::Fps(_)))
            .collect()
    };
    for to in [Format::Xdts, Format::Tdts, Format::Sts] {
        assert_eq!(
            fps(&at(Some(30.0)), to),
            [LossKind::Fps("30".into())],
            "{to:?}"
        );
        assert_eq!(
            fps(&at(Some(29.97)), to),
            [LossKind::Fps("29.97".into())],
            "{to:?}"
        );
        assert!(fps(&at(Some(24.0)), to).is_empty(), "{to:?}");
        assert!(fps(&at(None), to).is_empty(), "{to:?}");
    }
    assert!(fps(&at(Some(30.0)), Format::Ditis).is_empty());
}

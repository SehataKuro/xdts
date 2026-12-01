//! Three sheets CLIP STUDIO PAINT EX 5.1.5 exported, read as it wrote them.
//!
//! `tests/data/csp_5_1_5_*.xdts` are the application's own files, unchanged:
//! one invented canvas (24 frames, two cell folders and a 2D camera folder)
//! exported three ways. They are the first files here that the application
//! wrote with a camera in them, and the first with in-between marks, an
//! empty stretch in the middle of a column, and a cell given again on the
//! frame it already holds. See NOTICE for how they were made.
//!
//! * `camera`: the camera folder shown, with a range label `PAN` over frames
//!   12–17 and keys at frames 0 and 12
//! * `nocamera`: the same canvas with the camera folder hidden
//! * `camera2`: `camera` with a second range label, `FIX`, over frames 0–11
//!
//! What they say about the format, beyond what the other fixtures do: the
//! camera field holds a value only on frames inside a range label, and on
//! every one of those frames, with the camera interpolated between keys; and
//! this version writes `"version": 5` even when the camera position is in
//! the file, where the 2022 specification has 10 for that.
//!
//! They are also the XDTS writer's reference: each is written back byte for
//! byte, keys, layout and all.

use xdts::{xdts as x, Format, Sheet, WriteOptions, HYPHEN, NULL_CELL, TICK_1, TICK_2};

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!("tests/data/{name}")).expect("fixture missing")
}

fn read(name: &str) -> Sheet {
    x::from_str(&fixture(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

const ALL: [&str; 3] = [
    "csp_5_1_5_camera.xdts",
    "csp_5_1_5_nocamera.xdts",
    "csp_5_1_5_camera2.xdts",
];

/// The change points of a cell column, as `(frame, value)`.
fn changes(s: &Sheet, track: usize) -> Vec<(usize, String)> {
    s.tables[0].tracks[track]
        .frames
        .iter()
        .map(|(f, c)| (*f, c.value.clone()))
        .collect()
}

fn pairs(list: &[(usize, &str)]) -> Vec<(usize, String)> {
    list.iter().map(|(f, v)| (*f, v.to_string())).collect()
}

/// The cells come out as they were put on the timeline, all three times:
/// the camera does not touch field 0.
///
/// Column A has the in-between marks where the cell number would be (○ on 8,
/// ● on 20), an empty stretch at 12–13 that is a `SYMBOL_NULL_CELL` and
/// nothing else, and cell 1 given again on 16 while 1 is already showing,
/// which the application writes as a change point of its own. Column B
/// starts empty. Both columns close at frame 24, one past the end.
#[test]
fn the_cells_are_what_was_put_on_the_timeline() {
    for name in ALL {
        let s = read(name);
        assert_eq!((s.cut.as_str(), s.scene.as_str()), ("1", "1"), "{name}");
        assert_eq!(s.tables.len(), 1, "{name}");
        let t = &s.tables[0];
        assert_eq!(t.name, "タイムライン1", "{name}");
        assert_eq!(t.duration, 24, "{name}");
        // The layer is called フォルダー1; the file has a space in it.
        assert_eq!(
            t.columns,
            ["アニメーションフォルダー", "フォルダー 1"],
            "{name}"
        );
        assert_eq!(
            changes(&s, 0),
            pairs(&[
                (0, "1"),
                (6, "2"),
                (8, TICK_1),
                (12, NULL_CELL),
                (14, "1"),
                (16, "1"),
                (18, "3"),
                (20, TICK_2),
                (24, NULL_CELL),
            ]),
            "{name}"
        );
        assert_eq!(
            changes(&s, 1),
            pairs(&[(0, NULL_CELL), (6, "1"), (12, "2"), (24, NULL_CELL)]),
            "{name}"
        );
        assert!(t.dialogue.is_empty(), "{name}");
        assert!(t.extra_fields.is_empty() && t.extra.is_empty(), "{name}");
    }
}

/// With the camera folder hidden there is no field 5 at all, not an empty
/// one, and no header for it either.
#[test]
fn a_hidden_camera_leaves_no_field() {
    let s = read("csp_5_1_5_nocamera.xdts");
    assert!(s.tables[0].camera.is_empty());
    assert!(s.tables[0].camera.columns.is_empty());
    assert!(!fixture("csp_5_1_5_nocamera.xdts").contains("\"fieldId\":5"));
}

/// The camerawork field is one track, named after the camera folder, and it
/// holds a value only inside the range label: frames 12–17, where `PAN` is.
/// The key at frame 0 is not in the file, because no label covers it.
///
/// Each value is the label, then the six numbers the 2022 specification
/// lists — position X and Y, magnification, rotation, centre X and Y — as
/// strings with one decimal. The label is on the first frame of its range
/// and `SYMBOL_HYPHEN` is on the rest.
#[test]
fn the_camera_is_written_only_where_a_label_is() {
    let s = read("csp_5_1_5_camera.xdts");
    let cam = &s.tables[0].camera;
    assert_eq!(cam.columns, ["カメラ 1"]);
    assert_eq!(cam.tracks.len(), 1);
    let frames = &cam.tracks[0].frames;
    assert_eq!(
        frames.iter().map(|(f, _)| *f).collect::<Vec<_>>(),
        (12..=17).collect::<Vec<_>>()
    );
    let at_key = ["260.0", "174.0", "120.0", "15.0", "160.0", "120.0"];
    for (f, i) in frames {
        let label = if *f == 12 { "PAN" } else { HYPHEN };
        assert_eq!(i.values[0], label, "frame {f}");
        // From 12 the camera holds still, so every frame has the key's values.
        assert_eq!(i.values[1..], at_key, "frame {f}");
    }
}

/// With a label over frames 0–11 as well, every labelled frame has a value,
/// and the frames between the keys have the camera where it is on that
/// frame, not the key's values: the application writes the interpolation
/// out. The camera eases in and out, so the steps are not equal.
#[test]
fn inside_a_label_every_frame_has_the_camera_where_it_is() {
    let s = read("csp_5_1_5_camera2.xdts");
    let track = &s.tables[0].camera.tracks[0];
    assert_eq!(
        track.frames.iter().map(|(f, _)| *f).collect::<Vec<_>>(),
        (0..=17).collect::<Vec<_>>()
    );
    let at = |f: usize| track.at(f).unwrap().to_vec();
    assert_eq!(
        at(0),
        ["FIX", "232.0", "174.0", "100.0", "0.0", "160.0", "120.0"]
    );
    assert_eq!(
        at(6),
        [HYPHEN, "246.0", "174.0", "110.0", "7.5", "160.0", "120.0"]
    );
    assert_eq!(
        at(12),
        ["PAN", "260.0", "174.0", "120.0", "15.0", "160.0", "120.0"]
    );
    let x: Vec<f64> = (0..=12).map(|f| at(f)[1].parse().unwrap()).collect();
    assert!(x.windows(2).all(|w| w[0] < w[1]), "{x:?}");
    let steps: Vec<f64> = x.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(steps[0] < steps[5] && steps[11] < steps[5], "{steps:?}");
}

/// The application says version 5 with the camera position in the file,
/// where the 2022 specification gives the position to version 10. This
/// crate writes 5 too, so that a sheet from here says what one from the
/// application says.
#[test]
fn the_application_writes_version_5_with_a_camera_position() {
    for name in ["csp_5_1_5_camera.xdts", "csp_5_1_5_camera2.xdts"] {
        let v = xdts::json::parse(fixture(name).split_once('\n').unwrap().1).unwrap();
        assert_eq!(
            v.get("version").and_then(|n| n.as_f64()),
            Some(5.0),
            "{name}"
        );
        let s = read(name);
        assert!(s.tables[0].camera.has_extra_values(), "{name}");
        assert_eq!(x::version(&s), 5, "{name}");
    }
}

/// Read and written again, each file is the file the application exported:
/// the same bytes, with the keys in its order, one to a line, no indent, no
/// space after a colon and no newline at the end.
#[test]
fn each_file_is_written_back_byte_for_byte() {
    for name in ALL {
        assert_eq!(
            x::to_string(&read(name), &WriteOptions::default()),
            fixture(name),
            "{name} is not what CLIP STUDIO PAINT EX wrote"
        );
    }
}

/// None of it is lost: written back as XDTS and read again, each sheet is
/// the sheet it was, and nothing is reported lost on the way.
#[test]
fn each_sheet_survives_being_written_again() {
    for name in ALL {
        let s = read(name);
        assert_eq!(s.read_from, Some(Format::Xdts), "{name}");
        assert_eq!(s.losses(Format::Xdts), [], "{name}");
        for pretty in [false, true] {
            let text = x::to_string(&s, &WriteOptions { pretty });
            let again = x::from_str(&text).unwrap();
            assert_eq!(again.tables, s.tables, "{name}, pretty {pretty}");
            assert_eq!(
                (again.cut, again.scene),
                (s.cut.clone(), s.scene.clone()),
                "{name}"
            );
        }
    }
}

/// Found by the header line, like any XDTS.
#[test]
fn the_files_are_recognised_as_xdts() {
    for name in ALL {
        let s = xdts::from_str(&fixture(name)).unwrap();
        assert_eq!(s.read_from, Some(Format::Xdts), "{name}");
    }
}

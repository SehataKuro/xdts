//! Files from outside are read without the process falling over.
//!
//! Each of these is a file of a few hundred bytes that once made this crate
//! try to hold billions of frames, or overflow, or walk every frame of a
//! sheet that holds next to nothing. A refusal is an `Err`; what is never
//! acceptable is an abort, a panic or a hang, because a converter fed one
//! bad file should be able to say so and go on to the next.

use std::time::{Duration, Instant};

use xdts::{ditis, tdts, xdts as x, Error, WriteOptions, MAX_FRAMES};

/// Long enough for a debug build on a slow runner, far short of what
/// walking a billion frames takes.
const QUICK: Duration = Duration::from_secs(10);

fn quickly<T>(what: &str, f: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let out = f();
    assert!(start.elapsed() < QUICK, "{what} took {:?}", start.elapsed());
    out
}

fn xdts_with(duration: &str, frame: &str, tracks: usize) -> String {
    let track = |n: usize| {
        format!(
            r#"{{"trackNo":{n},"frames":[{{"frame":{frame},"data":[{{"id":0,"values":["1"]}}]}}]}}"#
        )
    };
    let tracks: Vec<String> = (0..tracks).map(track).collect();
    format!(
        "{}\n{{\"version\":5,\"header\":{{\"cut\":\"1\",\"scene\":\"1\"}},\"timeTables\":[{{\"name\":\"t\",\"duration\":{duration},\"timeTableHeaders\":[{{\"fieldId\":0,\"names\":[]}}],\"fields\":[{{\"fieldId\":0,\"tracks\":[{}]}}]}}]}}\n",
        x::HEADER,
        tracks.join(",")
    )
}

fn is_parse(r: Result<xdts::Sheet, Error>) -> bool {
    matches!(r, Err(Error::Parse(_)))
}

/// Four billion frames is a number a file can say, not a sheet.
#[test]
fn a_huge_duration_is_refused() {
    let text = xdts_with("4000000000", "0", 2);
    assert!(is_parse(x::from_str(&text)));
    let tdts_text = text.replacen(x::HEADER, tdts::HEADER, 1);
    assert!(is_parse(tdts::from_str(&tdts_text)));
}

#[test]
fn a_frame_past_the_limit_is_refused() {
    let text = xdts_with("10", &(MAX_FRAMES + 1).to_string(), 1);
    assert!(is_parse(x::from_str(&text)));
    // At the limit is still a sheet.
    let text = xdts_with("10", &MAX_FRAMES.to_string(), 1);
    assert_eq!(x::from_str(&text).unwrap().tables[0].duration, 10);
}

/// The longest sheet there is, a few thousand columns wide: a small file,
/// and DiTiS would store a value on every frame of every column. That is a
/// refusal, not an attempt.
#[test]
fn a_sheet_too_big_for_ditis_is_refused_not_attempted() {
    let text = xdts_with(&MAX_FRAMES.to_string(), "0", 3000);
    let sheet = x::from_str(&text).unwrap();
    let r = quickly("the DiTiS writer", || {
        ditis::to_string(&sheet, &WriteOptions::default())
    });
    assert!(matches!(r, Err(Error::Unsupported(_))), "{r:?}");
    // The exchange formats hold the same sheet as its changes, and write it.
    let out = quickly("the XDTS writer", || {
        x::to_string(&sheet, &WriteOptions::default())
    });
    assert_eq!(x::from_str(&out).unwrap().tables[0].tracks.len(), 3000);
}

#[test]
fn a_ditis_sheet_claiming_billions_of_frames_is_refused() {
    let text = r#"{"version":"1.0","sheets":[{"name":"S","frames":4000000000,"layers":["A"],"data":[["1"]]}]}"#;
    assert!(is_parse(ditis::from_str(text)));
}

fn scene(cells: &str) -> String {
    format!(
        r#"<tnz framecount="12" version="71.0">
  <levelSet><levels><level id='1'>A <path>"A.tlv"</path></level></levels></levelSet>
  <xsheet><columns><levelColumn id='2'><cells>{cells}</cells></levelColumn></columns></xsheet>
</tnz>"#
    )
}

/// `row count level frame increment`: a count of four billion is a run of
/// four billion rows, refused before it is laid out a row at a time.
#[test]
fn a_huge_run_of_cells_in_a_scene_is_refused() {
    let text = scene("<cell>0 4000000000 <level id='1'/> 1 1</cell>");
    assert!(is_parse(quickly("the scene reader", || {
        xdts::tnz::from_str(&text)
    })));
    let text = scene(&format!(
        "<cell>{} 2 <level id='1'/> 1 1</cell>",
        usize::MAX
    ));
    assert!(xdts::tnz::from_str(&text).is_err());
}

/// An increment that runs the frame number past what a number holds is a
/// cell that cannot be read, not a panic.
#[test]
fn a_frame_number_that_overflows_is_refused() {
    let text = scene(&format!("<cell>0 3 <level id='1'/> 1 {}</cell>", i64::MAX));
    assert!(is_parse(xdts::tnz::from_str(&text)));
}

#[test]
fn a_scene_claiming_billions_of_frames_is_refused() {
    let text = scene("<cell>0 1 <level id='1'/> 1 0</cell>").replacen(
        "framecount=\"12\"",
        "framecount=\"4000000000\"",
        1,
    );
    assert!(is_parse(xdts::tnz::from_str(&text)));
}

/// Cut short anywhere, a file is an error and not a panic.
#[test]
fn a_file_cut_short_anywhere_is_an_error_not_a_panic() {
    for name in [
        "csp_v5.xdts",
        "csp_5_1_5_camera.xdts",
        "csp_5_1_5_camera2.xdts",
        "saved_v10.tdts",
        "synthetic_v7.tdts",
        "synthetic_v5.xdts",
        "synthetic.tnz",
        "ditis_imported.ditis",
        "ditis_new.ditis",
    ] {
        let text =
            std::fs::read(format!("{}/tests/data/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap();
        // Every byte of the head and the tail, where the structure opens
        // and closes, and two thousand cuts through the middle: every one
        // of them is a whole parse, and every byte of a 40 KB file is a
        // minute of a debug build.
        let step = (text.len() / 2000).max(1);
        let ends = (0..text.len().min(256))
            .chain((0..text.len()).step_by(step))
            .chain(text.len().saturating_sub(256)..text.len());
        for end in ends {
            let _ = xdts::from_bytes(&text[..end]);
        }
    }
}

/// Nor does any single byte changed, in a binary file whose header says how
/// much follows.
#[test]
fn a_damaged_sts_is_an_error_not_a_panic() {
    let mut sheet = x::from_str(&xdts_with("24", "0", 3)).unwrap();
    sheet.tables[0].columns = vec!["A".into(), "B".into(), "C".into()];
    let good = xdts::sts::to_bytes(&sheet).unwrap();
    for at in 0..good.len() {
        for byte in [0x00, 0x7f, 0x80, 0xff] {
            let mut bad = good.clone();
            bad[at] = byte;
            let _ = xdts::from_bytes(&bad);
        }
    }
}

/// Change points the format does not expect — two on one frame, out of
/// order, negative, past the end of the sheet — are read without a panic,
/// and every writer takes what was read.
#[test]
fn odd_change_points_go_through_every_writer() {
    let frames = [
        (5, "2"),
        (0, "1"),
        (5, "3"),
        (-1, "9"),
        (40, "4"),
        (2, "SYMBOL_HYPHEN"),
    ];
    let frames: Vec<String> = frames
        .iter()
        .map(|(f, v)| format!(r#"{{"frame":{f},"data":[{{"id":0,"values":["{v}"]}}]}}"#))
        .collect();
    let text = format!(
        "{}\n{{\"version\":5,\"timeTables\":[{{\"name\":\"t\",\"duration\":12,\"timeTableHeaders\":[{{\"fieldId\":0,\"names\":[\"A\"]}}],\"fields\":[{{\"fieldId\":0,\"tracks\":[{{\"trackNo\":0,\"frames\":[{}]}},{{\"trackNo\":0,\"frames\":[]}}]}}]}}]}}\n",
        x::HEADER,
        frames.join(",")
    );
    let sheet = x::from_str(&text).unwrap();
    let t = &sheet.tables[0];
    // In frame order, the negative one dropped, nothing invented.
    let at: Vec<usize> = t.tracks[0].frames.iter().map(|(f, _)| *f).collect();
    assert_eq!(at, [0, 2, 5, 5, 40]);
    let opts = WriteOptions::default();
    let _ = x::to_string(&sheet, &opts);
    let _ = tdts::to_string(&sheet, &opts);
    let _ = ditis::to_string(&sheet, &opts).unwrap();
    let _ = xdts::sts::to_bytes(&sheet);
}

/// JSON nested past what the reader allows is an error, at any depth a file
/// can reach, not a stack overflow.
#[test]
fn deep_nesting_is_an_error_not_a_crash() {
    for depth in [129, 10_000, 1_000_000] {
        let text = format!("{}\n{}{}", x::HEADER, "[".repeat(depth), "]".repeat(depth));
        assert!(x::from_str(&text).is_err());
        let ditis = format!("{}{}", "{\"a\":".repeat(depth), "}".repeat(depth));
        assert!(ditis::from_str(&ditis).is_err());
    }
}

/// A scene nested deeper than any OpenToonz writes is an error, not a stack
/// overflow when the tree is walked or dropped.
#[test]
fn a_deeply_nested_scene_is_an_error_not_a_crash() {
    for depth in [2_000, 200_000] {
        let text = format!("<tnz>{}{}</tnz>", "<a>".repeat(depth), "</a>".repeat(depth));
        assert!(is_parse(xdts::tnz::from_str(&text)));
    }
    // Deep but within reason is still read.
    let text = format!(
        "<tnz framecount=\"1\"><xsheet></xsheet>{}{}</tnz>",
        "<a>".repeat(500),
        "</a>".repeat(500)
    );
    assert!(xdts::tnz::from_str(&text).is_ok());
}

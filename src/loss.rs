//! What writing a sheet in another format would leave behind.
//!
//! Every format here holds things the others do not: TDTS a work slip and
//! several cuts to a file, XDTS the dialogue and the camera, DiTiS a frame rate,
//! none of them all of each other's. A writer leaves out what its format has
//! no place for — that is the format, not a fault — and refuses only what it
//! could not write without writing something else in its place (see
//! [`Error::Unsupported`](crate::Error::Unsupported)).
//!
//! [`Sheet::losses`] says which of those this particular sheet would run
//! into, before anything is written: only what the sheet actually holds,
//! not everything the format lacks. A sheet with no dialogue loses no
//! dialogue in STS.
//!
//! ```
//! use xdts::{Format, Sheet, TimeTable};
//!
//! let sheet = Sheet {
//!     episode: "7".into(),
//!     tables: vec![TimeTable { duration: 24, ..TimeTable::default() }],
//!     ..Sheet::default()
//! };
//! let losses = sheet.losses(Format::Xdts);
//! assert_eq!(losses.len(), 1);
//! assert!(!losses[0].refused, "the episode is left out, and the sheet written");
//! assert_eq!(
//!     losses[0].to_string(),
//!     "XDTS has no place for the episode; left out"
//! );
//!
//! // Nothing is lost going back to a format that holds it all.
//! assert!(sheet.losses(Format::Tdts).is_empty());
//! ```
//!
//! A caller that would rather not write a sheet at all than write part of
//! it — a strict converter — refuses where the list is not empty; one that
//! only has to know whether the write will fail looks for
//! [`Loss::refused`].
//!
//! This is checked against the writers themselves: for each format, a
//! report with a refusal in it is exactly a write that fails.

use std::fmt;

use crate::{
    ditis, json::Value, sts, Format, Sheet, TimeTable, Track, HYPHEN, NULL_CELL, TICK_1, TICK_2,
};

/// One kind of thing a sheet holds that a format has no place for.
///
/// More kinds may be added without that being a breaking change, so a
/// `match` on it needs a `_` arm.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LossKind {
    /// [`Sheet::cut`].
    Cut,
    /// [`Sheet::scene`].
    Scene,
    /// [`Sheet::episode`].
    Episode,
    /// [`Sheet::operator`].
    Operator,
    /// [`TimeTable::name`].
    Name,
    /// [`TimeTable::direction`], the written direction above the columns.
    Direction,
    /// [`TimeTable::color`], the sheet's own colour.
    SheetColor,
    /// [`TimeTable::head_dummy`], [`TimeTable::foot_dummy`] or
    /// [`Sheet::show_head_dummy`].
    DummyFrames,
    /// The colour cells or instructions are written in, or the sheet's own
    /// list of them ([`Sheet::font_colors`]).
    TextColors,
    /// [`Sheet::work_slip`], the work slip.
    WorkSlip,
    /// [`TimeTable::cut_index`]: the sheets are split between this many cuts
    /// (a TDTS cut and its 兼用カット). They are all written, as the sheets of
    /// one cut.
    Cuts(usize),
    /// The dialogue field.
    Dialogue,
    /// The camerawork field.
    Camera,
    /// The p1 extension's marks on a cell ([`crate::OPTION_KEYFRAME`],
    /// [`crate::OPTION_REFERENCEFRAME`]).
    Marks,
    /// ○ or ● ([`TICK_1`], [`TICK_2`]), which STS has no symbol for: the
    /// frame goes on showing the drawing before it.
    InBetweens,
    /// A value given again where it is already showing — a drawing
    /// specified anew, not held — which a format that stores the value on
    /// every frame (DiTiS, STS) cannot tell from the drawing held.
    Repeated,
    /// Keys the format the sheet was read from had, that this crate keeps
    /// only for that format ([`Sheet::extra`], [`TimeTable::extra`] and the
    /// like), by name. DiTiS's `fps` is one.
    Keys(Vec<String>),
    /// Fields the file had that this crate keeps only for the format it was
    /// read from ([`TimeTable::extra_fields`]), by `fieldId`.
    Fields(Vec<String>),
    /// Refused: the format holds one time table, and the sheet has this
    /// many.
    Tables(usize),
    /// Refused: more columns than the format holds.
    Columns(usize),
    /// Refused: a column name longer than the format holds.
    ColumnName(String),
    /// Refused: a sheet length the format cannot say.
    Duration(usize),
    /// Refused: a cell value the format has no way to write, such as `a0001`
    /// in STS, which holds numbers.
    Drawing(String),
    /// Refused: writing the sheet would take this many values, past
    /// [`ditis::MAX_CELLS`].
    TooBig(usize),
}

/// Something a sheet holds that writing it in a format would leave out or
/// refuse, and where it is.
///
/// `table`, `column` and `frame` say where, as far as that means anything
/// for the kind: the work slip is the sheet's and has no column. They count
/// from zero, as the model does; [`Display`](fmt::Display) counts from one,
/// as a person reading a sheet does.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Loss {
    /// What.
    pub kind: LossKind,
    /// The format being written.
    pub to: Format,
    /// Which of [`Sheet::tables`], for what belongs to one.
    pub table: Option<usize>,
    /// Which column of the cell field, for what is in one. For the dialogue
    /// and camerawork fields, which are lost whole, none.
    pub column: Option<usize>,
    /// The first frame it is on, for what is on frames.
    pub frame: Option<usize>,
    /// Whether the writer refuses the sheet for it ([`Error::Unsupported`]),
    /// rather than writing the rest without it.
    ///
    /// [`Error::Unsupported`]: crate::Error::Unsupported
    pub refused: bool,
    /// The sheet's name and the column's, for the message.
    table_name: String,
    column_name: String,
}

fn format_name(f: Format) -> &'static str {
    match f {
        Format::Xdts => "XDTS",
        Format::Tdts => "TDTS",
        Format::Ditis => "DiTiS",
        Format::Sts => "STS",
    }
}

impl fmt::Display for Loss {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut place = Vec::new();
        if let Some(t) = self.table {
            place.push(if self.table_name.is_empty() {
                format!("sheet {}", t + 1)
            } else {
                format!("sheet {} {:?}", t + 1, self.table_name)
            });
        }
        if let Some(c) = self.column {
            place.push(if self.column_name.is_empty() {
                format!("column {}", c + 1)
            } else {
                format!("column {} {:?}", c + 1, self.column_name)
            });
        }
        if let Some(fr) = self.frame {
            place.push(format!("frame {}", fr + 1));
        }
        if !place.is_empty() {
            write!(f, "{}: ", place.join(", "))?;
        }
        let to = format_name(self.to);
        let what = match &self.kind {
            LossKind::Cut => "the cut number".to_string(),
            LossKind::Scene => "the scene number".to_string(),
            LossKind::Episode => "the episode".to_string(),
            LossKind::Operator => "the operator's name".to_string(),
            LossKind::Name => "the sheet's name".to_string(),
            LossKind::Direction => "the written direction".to_string(),
            LossKind::SheetColor => "the sheet's colour".to_string(),
            LossKind::DummyFrames => "the dummy frames".to_string(),
            LossKind::TextColors => "the text colours".to_string(),
            LossKind::WorkSlip => "the work slip".to_string(),
            LossKind::Cuts(n) => format!("the split of the sheets into {n} cuts"),
            LossKind::Dialogue => "the dialogue".to_string(),
            LossKind::Camera => "the camerawork".to_string(),
            LossKind::Marks => "the key and reference marks (p1)".to_string(),
            LossKind::InBetweens => "the in-between marks ○ ●".to_string(),
            LossKind::Repeated => "a value given again where it was already showing".to_string(),
            LossKind::Keys(k) => format!("the keys kept from the file ({})", k.join(", ")),
            LossKind::Fields(ids) => {
                format!("the fields kept from the file (fieldId {})", ids.join(", "))
            }
            LossKind::Tables(n) => {
                return write!(f, "{to} holds one time table, and this sheet has {n}")
            }
            LossKind::Columns(n) => {
                return write!(f, "{to} holds up to 255 columns, and this sheet has {n}")
            }
            LossKind::ColumnName(n) => {
                return write!(
                    f,
                    "{to} holds column names up to 255 bytes, and this one is {}",
                    n.len()
                )
            }
            LossKind::Duration(n) => {
                return write!(f, "{to} holds 1 to 65535 frames, and this sheet has {n}")
            }
            LossKind::Drawing(v) => {
                return write!(f, "{to} holds drawing numbers from 1 to 65535, not {v:?}")
            }
            LossKind::TooBig(n) => {
                return write!(
                f,
                "{to} stores a value on every frame, and this sheet would take {n}, more than {}",
                ditis::MAX_CELLS
            )
            }
        };
        write!(f, "{to} has no place for {what}; left out")
    }
}

/// Where a loss is, and what to call it there.
#[derive(Clone, Copy, Default)]
struct At<'a> {
    table: Option<(usize, &'a TimeTable)>,
    column: Option<usize>,
    frame: Option<usize>,
}

struct Report {
    to: Format,
    out: Vec<Loss>,
}

impl Report {
    fn add(&mut self, kind: LossKind, at: At<'_>, refused: bool) {
        let (table, table_name, column_name) = match at.table {
            Some((i, t)) => (
                Some(i),
                t.name.clone(),
                at.column
                    .and_then(|c| t.columns.get(c))
                    .cloned()
                    .unwrap_or_default(),
            ),
            None => (None, String::new(), String::new()),
        };
        self.out.push(Loss {
            kind,
            to: self.to,
            table,
            column: at.column,
            frame: at.frame,
            refused,
            table_name,
            column_name,
        });
    }

    fn lose(&mut self, kind: LossKind, at: At<'_>) {
        self.add(kind, at, false);
    }

    fn refuse(&mut self, kind: LossKind, at: At<'_>) {
        self.add(kind, at, true);
    }
}

/// The keys of an [`crate::Extra`], less those a format's own writer fills
/// from the model when it writes the sheet back.
fn key_names(extra: &[(String, Value)], modelled: &[&str]) -> Vec<String> {
    extra
        .iter()
        .map(|(k, _)| k.clone())
        .filter(|k| !modelled.contains(&k.as_str()))
        .collect()
}

/// The keys of a DiTiS sheet that are the model's, kept in `extra` only for
/// their order.
const DITIS_MODELLED: &[&str] = &["name", "frames", "layers", "data"];

impl Sheet {
    /// What writing this sheet as `to` would leave out or refuse; empty if
    /// nothing. See [the module](crate::loss).
    pub fn losses(&self, to: Format) -> Vec<Loss> {
        let mut r = Report {
            to,
            out: Vec::new(),
        };
        let sheet = At::default();
        let has_header = matches!(to, Format::Xdts | Format::Tdts);
        let is = |f: Format| to == f;

        if !has_header {
            if !self.cut.is_empty() {
                r.lose(LossKind::Cut, sheet);
            }
            if !self.scene.is_empty() {
                r.lose(LossKind::Scene, sheet);
            }
            if !self.operator.is_empty() {
                r.lose(LossKind::Operator, sheet);
            }
        }
        if !is(Format::Tdts) {
            if !self.episode.is_empty() {
                r.lose(LossKind::Episode, sheet);
            }
            if !self.work_slip.is_empty() {
                r.lose(LossKind::WorkSlip, sheet);
            }
            if !self.font_colors.is_empty() {
                r.lose(LossKind::TextColors, sheet);
            }
            if self.show_head_dummy {
                r.lose(LossKind::DummyFrames, sheet);
            }
            let cuts = cut_count(self);
            if cuts > 1 {
                r.lose(LossKind::Cuts(cuts), sheet);
            }
        }

        // What was kept for the format the sheet came from goes nowhere else.
        let foreign = self.read_from.filter(|&f| f != to);
        if let Some(from) = foreign {
            let modelled: &[&str] = if from == Format::Ditis {
                &["version"]
            } else {
                &[]
            };
            let mut keys = key_names(&self.extra, modelled);
            keys.extend(key_names(&self.header_extra, &[]));
            keys.extend(key_names(&self.work_slip.extra, &[]));
            if !keys.is_empty() {
                r.lose(LossKind::Keys(keys), sheet);
            }
        }

        if is(Format::Sts) && self.tables.len() != 1 {
            r.refuse(LossKind::Tables(self.tables.len()), sheet);
        }
        if is(Format::Ditis) {
            let n = ditis::values_to_write(self);
            if n > ditis::MAX_CELLS {
                r.refuse(LossKind::TooBig(n), sheet);
            }
        }

        for (i, t) in self.tables.iter().enumerate() {
            table_losses(&mut r, i, t, foreign);
        }
        r.out
    }
}

/// How many cuts the sheets are split into, as the TDTS writer splits them:
/// a new one wherever [`TimeTable::cut_index`] changes from the sheet before.
pub(crate) fn cut_count(sheet: &Sheet) -> usize {
    let mut n = 0;
    let mut last = None;
    for t in &sheet.tables {
        if last != Some(t.cut_index) {
            n += 1;
            last = Some(t.cut_index);
        }
    }
    n
}

fn table_losses(r: &mut Report, i: usize, t: &TimeTable, foreign: Option<Format>) {
    let to = r.to;
    let here = At {
        table: Some((i, t)),
        ..At::default()
    };
    let column = |c: usize, frame: usize| At {
        table: Some((i, t)),
        column: Some(c),
        frame: Some(frame),
    };

    if to == Format::Sts && !t.name.is_empty() {
        r.lose(LossKind::Name, here);
    }
    if to != Format::Tdts {
        if !t.direction.is_empty() {
            r.lose(LossKind::Direction, here);
        }
        if t.color != 0 {
            r.lose(LossKind::SheetColor, here);
        }
        if t.head_dummy != 0 || t.foot_dummy != 0 {
            r.lose(LossKind::DummyFrames, here);
        }
    }
    let fields_kept = matches!(to, Format::Xdts | Format::Tdts);
    if !fields_kept {
        if !t.dialogue.is_empty() {
            r.lose(LossKind::Dialogue, here);
        }
        if !t.camera.is_empty() {
            r.lose(LossKind::Camera, here);
        }
    }

    // Colours: a cell's, or a line's or a camera move's where those are
    // written at all. Reported once, where it is first met.
    if to != Format::Tdts {
        let cell = t.tracks.iter().enumerate().find_map(|(c, tr)| {
            tr.frames
                .iter()
                .find(|(_, cell)| cell.font_color != 0)
                .map(|(f, _)| column(c, *f))
        });
        let instruction = || {
            [&t.dialogue, &t.camera].iter().find_map(|field| {
                field
                    .tracks
                    .iter()
                    .flat_map(|tr| &tr.frames)
                    .find(|(_, i)| i.font_color != 0)
                    .map(|(f, _)| At {
                        frame: Some(*f),
                        ..here
                    })
            })
        };
        if let Some(at) = cell.or_else(|| fields_kept.then(instruction).flatten()) {
            r.lose(LossKind::TextColors, at);
        }
    }

    for (c, track) in t.tracks.iter().enumerate() {
        if to != Format::Xdts {
            if let Some((f, _)) = track
                .frames
                .iter()
                .find(|(_, cell)| !cell.options.is_empty())
            {
                r.lose(LossKind::Marks, column(c, *f));
            }
        }
        if to == Format::Sts {
            if let Some((f, _)) = track
                .frames
                .iter()
                .find(|(_, cell)| cell.value == TICK_1 || cell.value == TICK_2)
            {
                r.lose(LossKind::InBetweens, column(c, *f));
            }
        }
        if matches!(to, Format::Ditis | Format::Sts) {
            if let Some(f) = repeated(track, t.duration) {
                r.lose(LossKind::Repeated, column(c, f));
            }
        }
    }

    if let Some(from) = foreign {
        let modelled = if from == Format::Ditis {
            DITIS_MODELLED
        } else {
            &[]
        };
        let mut keys = key_names(&t.extra, modelled);
        keys.extend(key_names(&t.sheet_extra, &[]));
        if !keys.is_empty() {
            r.lose(LossKind::Keys(keys), here);
        }
        if !t.extra_fields.is_empty() || !t.extra_headers.is_empty() {
            let mut ids: Vec<String> = t
                .extra_fields
                .iter()
                .chain(&t.extra_headers)
                .map(|f| f.get("fieldId").map(Value::to_text).unwrap_or_default())
                .collect();
            ids.dedup();
            r.lose(LossKind::Fields(ids), here);
        }
    }

    if to == Format::Sts {
        sts_refusals(r, i, t);
    }
}

/// The first frame inside the sheet where a column is given the drawing or
/// in-between mark it is already showing. A hyphen goes on with what is
/// showing and is not a value of its own. An empty cell given again is not
/// counted: a column opening on × is how exchange sheets start one, and
/// DiTiS holds × and nothing as the same.
fn repeated(track: &Track, duration: usize) -> Option<usize> {
    let mut showing = NULL_CELL;
    let mut frames: Vec<&(usize, crate::Cell)> = track.frames.iter().collect();
    frames.sort_by_key(|(f, _)| *f);
    for (f, cell) in frames {
        if *f >= duration {
            break;
        }
        let v = cell.value.as_str();
        if v == HYPHEN {
            continue;
        }
        if v == showing && v != NULL_CELL && !v.is_empty() {
            return Some(*f);
        }
        showing = v;
    }
    None
}

/// What `sts::to_bytes` refuses, checked the way it checks: the length, the
/// number of columns, each column's values in the order it reaches them, and
/// each name.
fn sts_refusals(r: &mut Report, i: usize, t: &TimeTable) {
    let here = At {
        table: Some((i, t)),
        ..At::default()
    };
    if t.duration == 0 || t.duration > u16::MAX as usize {
        r.refuse(LossKind::Duration(t.duration), here);
    }
    let columns = t.columns.len().max(t.tracks.len());
    if columns > u8::MAX as usize {
        r.refuse(LossKind::Columns(columns), here);
    }
    let empty = Track::default();
    for c in 0..columns {
        let track = t.tracks.get(c).unwrap_or(&empty);
        // The writer applies a change once it reaches the change's frame,
        // in list order: one listed after a later frame waits for it, and
        // nothing past the end is reached at all.
        let mut reached = 0;
        for (f, cell) in &track.frames {
            reached = reached.max(*f);
            if reached >= t.duration {
                break;
            }
            let v = cell.value.as_str();
            if ![NULL_CELL, HYPHEN, TICK_1, TICK_2].contains(&v) && sts::drawing_number(v).is_none()
            {
                r.refuse(
                    LossKind::Drawing(v.to_string()),
                    At {
                        table: Some((i, t)),
                        column: Some(c),
                        frame: Some(*f),
                    },
                );
                break;
            }
        }
        if let Some(name) = t.columns.get(c).filter(|n| n.len() > u8::MAX as usize) {
            r.refuse(
                LossKind::ColumnName(name.clone()),
                At {
                    table: Some((i, t)),
                    column: Some(c),
                    frame: None,
                },
            );
        }
    }
}

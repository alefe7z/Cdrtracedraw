//! The drawing's own colours and styles that open again.
//!
//! The writer has no record yet for the document palette and the names
//! its colours go by, the spot inks of the drawing, the colour styles,
//! the object styles, the comments, the time spent or the page setup
//! (bleed, margins, grid, rulers). A file of version 14 or later (a ZIP package)
//! carries them in a member of its own, [`MEMBER`]. The reader gives
//! them back to the drawing it read, where the file does not give them
//! itself: a document palette the file holds wins, and an ink the file
//! names keeps its own entry. Other readers leave the member alone.

use serde::{Deserialize, Serialize};
use tracedraw_core::{
    document::{
        ColorStyle, Comment, GridSettings, Ink, Metadata, ObjectStyle, PageMargins, PaletteName, RulerSettings,
        TimeTracker,
    },
    Color, Document,
};

/// The package member holding them.
pub const MEMBER: &str = "tracedraw/document.json";

/// The most the member may inflate to when read: an object style can
/// hold a picture fill.
pub(crate) const MAX_MEMBER: u64 = 16 << 20;

/// The layout of [`MEMBER`]; a reader skips a member of a later one.
const FORMAT: u32 = 1;

/// What the member holds.
#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct KeptDocument {
    #[serde(default)]
    format: u32,
    #[serde(default)]
    pub palette: Vec<Color>,
    #[serde(default)]
    pub palette_names: Vec<PaletteName>,
    #[serde(default)]
    pub inks: Vec<Ink>,
    #[serde(default)]
    pub color_styles: Vec<ColorStyle>,
    #[serde(default)]
    pub object_styles: Vec<ObjectStyle>,
    /// The comments, each with the number of its page from 0.
    #[serde(default)]
    pub comments: Vec<(usize, Comment)>,
    #[serde(default)]
    pub data: Vec<(String, String)>,
    #[serde(default)]
    pub time_tracker: TimeTracker,
    #[serde(default)]
    pub setup: Option<Setup>,
}

/// The settings of the drawing the file has no record for here.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Setup {
    bleed: f64,
    margins: Option<PageMargins>,
    grid: GridSettings,
    rulers: RulerSettings,
    page_spacing: Option<f64>,
    fill_open_curves: bool,
    no_auto_inflate: bool,
    multipage_pages: String,
}

impl Setup {
    fn of(m: &Metadata) -> Setup {
        Setup {
            bleed: m.bleed,
            margins: m.margins,
            grid: m.grid.clone(),
            rulers: m.rulers.clone(),
            page_spacing: m.page_spacing,
            fill_open_curves: m.fill_open_curves,
            no_auto_inflate: m.no_auto_inflate,
            multipage_pages: m.multipage_pages.clone(),
        }
    }

    /// Give each setting to `m` where the file read left the usual one.
    fn put(self, m: &mut Metadata) {
        fn set<T: PartialEq>(v: &mut T, usual: T, kept: T) {
            if *v == usual {
                *v = kept;
            }
        }
        let usual = Setup::of(&Metadata::default());
        if self.bleed.is_finite() && self.bleed >= 0.0 {
            set(&mut m.bleed, usual.bleed, self.bleed);
        }
        set(&mut m.margins, usual.margins, self.margins);
        set(&mut m.grid, usual.grid, self.grid);
        set(&mut m.rulers, usual.rulers, self.rulers);
        set(&mut m.page_spacing, usual.page_spacing, self.page_spacing);
        set(&mut m.fill_open_curves, usual.fill_open_curves, self.fill_open_curves);
        set(&mut m.no_auto_inflate, usual.no_auto_inflate, self.no_auto_inflate);
        set(&mut m.multipage_pages, usual.multipage_pages, self.multipage_pages);
    }
}

/// The member's bytes for `doc`; none when it has none of these.
pub(crate) fn encode(doc: &Document) -> Option<Vec<u8>> {
    let setup = Setup::of(&doc.metadata);
    let setup = (setup != Setup::of(&Metadata::default())).then_some(setup);
    if setup.is_none()
        && doc.comments.is_empty()
        && doc.data.is_empty()
        && doc.time_tracker == TimeTracker::default()
        && doc.palette.is_empty()
        && doc.inks.is_empty()
        && doc.color_styles.is_empty()
        && doc.object_styles.is_empty()
    {
        return None;
    }
    serde_json::to_vec(&KeptDocument {
        format: FORMAT,
        palette: doc.palette.clone(),
        palette_names: doc.palette_names.clone(),
        inks: doc.inks.clone(),
        color_styles: doc.color_styles.clone(),
        object_styles: doc.object_styles.clone(),
        comments: doc
            .comments
            .iter()
            .filter_map(|c| Some((doc.pages.iter().position(|p| p.id == c.page)?, c.clone())))
            .collect(),
        data: doc.data.clone(),
        time_tracker: doc.time_tracker.clone(),
        setup,
    })
    .ok()
}

/// What a member's bytes hold; nothing when it is damaged or of a later
/// layout (with a warning in the log).
pub(crate) fn decode(bytes: &[u8]) -> Option<KeptDocument> {
    match serde_json::from_slice::<KeptDocument>(bytes) {
        Ok(m) if m.format == FORMAT => Some(m),
        Ok(m) => {
            log::warn!("{MEMBER} of layout {}; left out", m.format);
            None
        }
        Err(e) => {
            log::warn!("{MEMBER} unreadable ({e}); left out");
            None
        }
    }
}

/// Give `doc` what `kept` holds where the file read gave none: the
/// palette with its names, the colour and object styles, and each ink
/// whose id the drawing does not have yet.
pub(crate) fn restore(doc: &mut Document, kept: KeptDocument) {
    if doc.palette.is_empty() {
        doc.palette = kept.palette;
        doc.palette_names = kept.palette_names;
    }
    for ink in kept.inks {
        if !doc.inks.iter().any(|i| i.id == ink.id) {
            doc.inks.push(ink);
        }
    }
    if doc.color_styles.is_empty() {
        doc.color_styles = kept.color_styles;
    }
    if doc.object_styles.is_empty() {
        doc.object_styles = kept.object_styles;
    }
    if doc.comments.is_empty() {
        for (page, mut c) in kept.comments {
            if let Some(p) = doc.pages.get(page) {
                c.page = p.id;
                doc.comments.push(c);
            }
        }
    }
    for (k, v) in kept.data {
        if !doc.data.iter().any(|(have, _)| *have == k) {
            doc.data.push((k, v));
        }
    }
    if doc.time_tracker == TimeTracker::default() {
        doc.time_tracker = kept.time_tracker;
    }
    if let Some(s) = kept.setup {
        s.put(&mut doc.metadata);
    }
}

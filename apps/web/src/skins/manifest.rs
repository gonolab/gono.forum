//! `skin.toml`, the skin manifest (docs/skins.md, "The manifest"). Read from TOML in a skin directory and from JSON
//! in a skin pack and in `gonof_common_skin.manifest`; both come into [`Manifest`] and are stored as its normalized
//! JSON.
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Map;

use crate::css_check::{Finding, Problem, Severity, Trust};

/// The version of the skin contract this core reads.
pub const CONTRACT: u32 = 1;

/// The one value `base` takes: the built-in default skin (docs/skins.md, "What a manifest leaves out").
pub const BASE_DEFAULT: &str = "default";

/// A skin manifest as pages use it: what it leaves out of `[frame]`, `[layout]` and `[behaviors]` is filled in, from
/// the core defaults, or with `base = "default"` from the built-in default skin as this core has it. It is stored as
/// written ([`RawManifest`]): a manifest without `base` in its normalized form (every value it gets, as before `base`
/// existed, so its bytes and content hash stay the same), one with `base` with only what it writes, so the default
/// skin's choices are taken again each time it is read.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(from = "RawManifest", into = "RawManifest")]
pub struct Manifest {
    pub contract: u32,
    pub id: String,
    pub version: String,
    /// By language tag; English is required.
    pub name: BTreeMap<String, String>,
    pub description: BTreeMap<String, String>,
    pub author: String,
    pub license: String,
    /// The oldest Gono Forum version the skin works with; empty for any.
    pub min_forum: String,
    /// `Some("default")`: what the manifest leaves out comes from the built-in default skin ([`BASE_DEFAULT`]).
    pub base: Option<String>,
    pub palettes: PaletteList,
    /// The frame with what the manifest leaves out filled in.
    pub frame: Frame,
    /// The modules with what the manifest leaves out filled in.
    pub behaviors: Behaviors,
    /// The skin's default layout: places with their blocks, in the format of a layout document's `places`
    /// (docs/skins.md, "Places and blocks"), checked as strictly as a saved document; with `base`, the default skin's
    /// places that the manifest leaves out are among them.
    pub layout: Option<serde_json::Value>,
    /// What the manifest writes of the three.
    written: Written,
}

/// Two manifests are the same skin when they are stored the same.
impl PartialEq for Manifest {
    fn eq(&self, other: &Self) -> bool {
        self.to_json() == other.to_json()
    }
}

impl Eq for Manifest {}

/// What a manifest writes of `[frame]`, `[behaviors]` and `[layout]`.
#[derive(Clone, Debug, Default)]
struct Written {
    frame: RawFrame,
    behaviors: RawBehaviors,
    layout: Option<serde_json::Value>,
}

/// The manifest as written in `skin.toml`, a pack and `gonof_common_skin.manifest`.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawManifest {
    contract: u32,
    id: String,
    version: String,
    name: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    description: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    author: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    license: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    min_forum: String,
    /// Left out of the stored form while absent, so manifests written before it keep their bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    base: Option<String>,
    palettes: PaletteList,
    #[serde(default, skip_serializing_if = "RawFrame::is_empty")]
    frame: RawFrame,
    #[serde(default, skip_serializing_if = "RawBehaviors::is_empty")]
    behaviors: RawBehaviors,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    layout: Option<serde_json::Value>,
}

/// `[frame]` as written: each key the manifest leaves out is `None`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawFrame {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    nav: Option<Nav>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    header_boards: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    masthead_height: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    avatar_shape: Option<AvatarShape>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    page_head: Option<PageHead>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    home: Option<HomeView>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    header: Option<Header>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    thread_side_nav: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    phone_header: Option<PhoneHeader>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    thread_participants: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    thread_actions_foot: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    like_heart: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    side_foot: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    colophon_column: Option<bool>,
}

impl RawFrame {
    fn is_empty(&self) -> bool {
        serde_json::to_value(self).is_ok_and(|value| value.as_object().is_some_and(Map::is_empty))
    }

    /// Every key of `frame`.
    fn full(frame: &Frame) -> Self {
        Self {
            nav: Some(frame.nav),
            header_boards: Some(frame.header_boards),
            masthead_height: frame.masthead_height.clone(),
            avatar_shape: Some(frame.avatar_shape),
            page_head: Some(frame.page_head),
            home: Some(frame.home),
            header: Some(frame.header),
            thread_side_nav: Some(frame.thread_side_nav),
            phone_header: Some(frame.phone_header),
            thread_participants: Some(frame.thread_participants),
            thread_actions_foot: Some(frame.thread_actions_foot),
            like_heart: Some(frame.like_heart),
            side_foot: Some(frame.side_foot),
            colophon_column: Some(frame.colophon_column),
        }
    }

    /// The normalized form of a manifest without `base`: `nav`, `header_boards` and `avatar_shape` always, the other
    /// keys only where they are not the core default, as they were stored before `base` existed.
    fn normalized(frame: &Frame) -> Self {
        let core = Frame::default();
        let mut raw = Self::full(frame);
        if frame.page_head == core.page_head {
            raw.page_head = None;
        }
        if frame.home == core.home {
            raw.home = None;
        }
        if frame.header == core.header {
            raw.header = None;
        }
        if frame.phone_header == core.phone_header {
            raw.phone_header = None;
        }
        for (value, default) in [
            (&mut raw.thread_side_nav, core.thread_side_nav),
            (&mut raw.thread_participants, core.thread_participants),
            (&mut raw.thread_actions_foot, core.thread_actions_foot),
            (&mut raw.like_heart, core.like_heart),
            (&mut raw.side_foot, core.side_foot),
            (&mut raw.colophon_column, core.colophon_column),
        ] {
            if *value == Some(default) {
                *value = None;
            }
        }
        raw
    }

    /// The frame with each key this one leaves out taken from `below`.
    fn over(&self, below: &Frame) -> Frame {
        Frame {
            nav: self.nav.unwrap_or(below.nav),
            header_boards: self.header_boards.unwrap_or(below.header_boards),
            masthead_height: self
                .masthead_height
                .clone()
                .or_else(|| below.masthead_height.clone()),
            avatar_shape: self.avatar_shape.unwrap_or(below.avatar_shape),
            page_head: self.page_head.unwrap_or(below.page_head),
            home: self.home.unwrap_or(below.home),
            header: self.header.unwrap_or(below.header),
            thread_side_nav: self.thread_side_nav.unwrap_or(below.thread_side_nav),
            phone_header: self.phone_header.unwrap_or(below.phone_header),
            thread_participants: self
                .thread_participants
                .unwrap_or(below.thread_participants),
            thread_actions_foot: self
                .thread_actions_foot
                .unwrap_or(below.thread_actions_foot),
            like_heart: self.like_heart.unwrap_or(below.like_heart),
            side_foot: self.side_foot.unwrap_or(below.side_foot),
            colophon_column: self.colophon_column.unwrap_or(below.colophon_column),
        }
    }
}

/// `[behaviors]` as written: `enabled` is `None` when the manifest leaves it out.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawBehaviors {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    enabled: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    options: BTreeMap<String, BTreeMap<String, String>>,
}

impl RawBehaviors {
    fn is_empty(&self) -> bool {
        self.enabled.is_none() && self.options.is_empty()
    }
}

impl From<RawManifest> for Manifest {
    fn from(raw: RawManifest) -> Self {
        let below = match raw.base.as_deref() {
            Some(BASE_DEFAULT) if raw.id != super::DEFAULT_ID => default_skin_manifest(),
            _ => None,
        };
        Self::resolve(raw, below.as_ref())
    }
}

impl From<Manifest> for RawManifest {
    fn from(manifest: Manifest) -> Self {
        let (frame, behaviors, layout) = if manifest.base.is_some() {
            let written = manifest.written;
            (written.frame, written.behaviors, written.layout)
        } else {
            (
                RawFrame::normalized(&manifest.frame),
                RawBehaviors {
                    enabled: Some(manifest.behaviors.enabled),
                    options: manifest.behaviors.options,
                },
                manifest.layout,
            )
        };
        Self {
            contract: manifest.contract,
            id: manifest.id,
            version: manifest.version,
            name: manifest.name,
            description: manifest.description,
            author: manifest.author,
            license: manifest.license,
            min_forum: manifest.min_forum,
            base: manifest.base,
            palettes: manifest.palettes,
            frame,
            behaviors,
            layout,
        }
    }
}

/// The built-in default skin's manifest as this core has it (`skin.toml` in the source tree in a source build, the
/// copy compiled in otherwise), read without a base of its own; `None`, logged, should it not read.
fn default_skin_manifest() -> Option<Manifest> {
    let text = super::default_manifest_text()?;
    match toml::from_str::<RawManifest>(&text) {
        Ok(raw) => Some(Manifest::resolve(raw, None)),
        Err(error) => {
            tracing::error!(%error, "the default skin's manifest does not read; skins based on it get the core defaults");
            None
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PaletteList {
    /// The palette used unless another is chosen: `palettes/<default>.json`.
    pub default: String,
    #[serde(default)]
    pub variants: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Nav {
    Top,
    Side,
}

/// Where the page head's blocks go (docs/skins.md, "Page head banner"): the top of the main column, a band across
/// the page under the header (beside side navigation, across the main column), or a band that beside side navigation
/// spans the side column too.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PageHead {
    #[default]
    Column,
    Banner,
    Wide,
}

/// The header's layout (docs/skins.md, "Frame"): the standard one, a compact one whose search is a button that
/// opens the search field in a panel and whose guest buttons put sign-up first, or the rail, which on wide screens
/// stands the compact header's tools in a rail at the end edge of the window, shows the side navigation as a rail
/// at the start edge and leaves the brand at the top of the page without sticking. Compact and rail need side
/// navigation without the header's boards, so the header has no board navigation for `router/nav_fit.rs` to fit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Header {
    #[default]
    Standard,
    Compact,
    Rail,
}

/// The header on phones (docs/skins.md, "Frame"): the brand as on wider screens, or the page's title in its place,
/// with a new-thread button at the end, the search as a button that opens it in a panel, and the visitor's sign-in
/// buttons left to the drawer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PhoneHeader {
    #[default]
    Brand,
    Title,
}

/// What page 1 of the home page opens with (docs/skins.md, "Board directory home"): the thread list alone, or the
/// board directory above it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HomeView {
    #[default]
    Threads,
    Boards,
}

impl HomeView {
    pub const ALL: [Self; 2] = [Self::Threads, Self::Boards];

    pub fn name(self) -> &'static str {
        match self {
            Self::Threads => "threads",
            Self::Boards => "boards",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|view| view.name() == name)
    }
}

/// Who decides the avatar shape (docs/skins.md, "Frame"): a fixed shape, or the site default and each member's
/// choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AvatarShape {
    Circle,
    Rounded,
    Square,
    Member,
}

impl AvatarShape {
    /// The value of `<html data-avatar-shape>`; rounded is the default look and has none.
    pub fn attribute(self) -> Option<&'static str> {
        match self {
            Self::Circle => Some("circle"),
            Self::Square => Some("square"),
            Self::Rounded | Self::Member => None,
        }
    }
}

/// The frame a skin chooses (docs/skins.md, "Frame"), every key filled in; [`Frame::default`] is the core default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    pub nav: Nav,
    pub header_boards: bool,
    /// The declared header height (`--masthead-h`), such as `52px`; `None` keeps the core's.
    pub masthead_height: Option<String>,
    pub avatar_shape: AvatarShape,
    pub page_head: PageHead,
    /// The skin's default for the home page; a layout document may choose otherwise.
    pub home: HomeView,
    /// The header's layout.
    pub header: Header,
    /// Thread pages show the side navigation (docs/skins.md, "Side navigation"); `false` leaves it out there, so the
    /// thread and its aside take the page width and the header's drawer holds the navigation at every width.
    pub thread_side_nav: bool,
    /// The header on phones.
    pub phone_header: PhoneHeader,
    /// The thread summary also names the thread's likes, how many members posted in it and the most active of them
    /// (docs/skins.md, "Optional elements"), which costs thread pages one more statement (docs/queries.md, "Thread
    /// page").
    pub thread_participants: bool,
    /// The thread's tools (reply, follow, move and share) sit after the floors, before the thread foot, instead of in
    /// the thread head (docs/skins.md, "Frame").
    pub thread_actions_foot: bool,
    /// The like control draws a heart instead of a raised thumb.
    pub like_heart: bool,
    /// The side column ends with a foot: a "More" menu that holds the footer's links, which the footer then leaves
    /// out, and the theme switch, which the header then leaves out (docs/skins.md, "Side navigation"). Only with side
    /// navigation outside the rail header.
    pub side_foot: bool,
    /// The footer, "Built on Gono Forum" with it, ends the main column beside the side column instead of spanning the
    /// page under both (docs/skins.md, "Built on Gono Forum"). Only with side navigation.
    pub colophon_column: bool,
}

impl Frame {
    /// The value of `<html data-nav>`.
    pub fn nav_attribute(&self) -> &'static str {
        match self.nav {
            Nav::Top => "top",
            Nav::Side => "side",
        }
    }
}

impl Default for Frame {
    fn default() -> Self {
        Self {
            nav: Nav::Top,
            header_boards: true,
            masthead_height: None,
            avatar_shape: AvatarShape::Member,
            page_head: PageHead::Column,
            home: HomeView::Threads,
            header: Header::Standard,
            thread_side_nav: true,
            phone_header: PhoneHeader::Brand,
            thread_participants: false,
            thread_actions_foot: false,
            like_heart: false,
            side_foot: false,
            colophon_column: false,
        }
    }
}

/// The built-in behavior modules a skin may turn on (docs/skins.md, "Behavior modules"): scripts compiled into the
/// binary, `static/js/behaviors/<name>.js`.
pub const BEHAVIORS: &[&str] = &[
    "timeline",
    "progress",
    "autohide-header",
    "docked-composer",
    "side-nav-toggle",
    "post-tools-menu",
    "rail-expand",
    "online-status",
    "infinite-scroll",
    "list-menus",
    "inline-replies",
    "hero-dismiss",
    "share",
    "likers",
    "repliers",
    "search-suggest",
    "notification-menu",
    "side-sections",
    "header-title",
    "quote-selection",
    "shortcuts",
    "new-threads",
    "floor-position",
    "like-count",
    "user-card",
    "account-notifications",
    "short-dates",
    "post-menu",
    "head-menus",
    "code-copy",
    "image-viewer",
    "last-visit",
];

/// The options behavior modules take in `[behaviors.options.<module>]` (docs/skins.md, "Behavior modules"): the
/// module, the option and the values it allows, the default first. A page writes the options of its modules into
/// `<meta name="gonof-behavior-options">`, where the module reads them.
pub const BEHAVIOR_OPTIONS: &[(&str, &str, &[&str])] = &[
    // When the docked reply box opens the editor's live preview by itself: never, on screens wider than 900px (for a
    // skin that lays the preview beside the field there), or always.
    ("docked-composer", "preview", &["off", "wide", "on"]),
];

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Behaviors {
    #[serde(default)]
    pub enabled: Vec<String>,
    /// Options of enabled modules by module name, each a table of option and value ([`BEHAVIOR_OPTIONS`]). Left out
    /// of the stored form while empty, so manifests written before it keep their bytes.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub options: BTreeMap<String, BTreeMap<String, String>>,
}

impl Behaviors {
    /// The options of the modules in `enabled` as the page's `<meta name="gonof-behavior-options">` writes them,
    /// `{"<module>": {"<option>": "<value>"}}`; `None` without any.
    pub fn options_json(&self, enabled: &[String]) -> Option<String> {
        let options: BTreeMap<&String, &BTreeMap<String, String>> = self
            .options
            .iter()
            .filter(|(module, values)| enabled.contains(module) && !values.is_empty())
            .collect();
        (!options.is_empty())
            .then(|| serde_json::to_string(&options).expect("options always serialize"))
    }
}

/// A key or place the built-in default skin writes and a manifest leaves out ([`Manifest::left_out`]): what the skin gets
/// there and what the default skin chooses, both as `skin.toml` would write them (block ids for a place).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftOut {
    pub key: String,
    pub gets: String,
    pub default_skin: String,
}

/// `^[a-z][a-z0-9-]{1,31}$`: it is a directory name, a URL segment and the value of `data-skin`.
pub fn valid_id(id: &str) -> bool {
    let bytes = id.as_bytes();
    (2..=32).contains(&bytes.len())
        && bytes[0].is_ascii_lowercase()
        && bytes
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
}

/// `major.minor.patch`; a pre-release suffix after `-` (letters, digits, dots and hyphens) is allowed and ignored
/// when comparing. The version is written into the comment at the top of the compiled stylesheet, so nothing else may
/// appear in it.
pub fn parse_version(version: &str) -> Option<[u64; 3]> {
    if version.is_empty() || version.len() > 32 {
        return None;
    }
    let (core, suffix) = version.split_once('-').unwrap_or((version, ""));
    if !suffix
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
        || (version.contains('-') && suffix.is_empty())
    {
        return None;
    }
    let mut parts = core.split('.');
    let mut numbers = [0_u64; 3];
    for number in &mut numbers {
        let part = parts.next()?;
        if part.is_empty() || part.len() > 9 || !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        *number = part.parse().ok()?;
    }
    parts.next().is_none().then_some(numbers)
}

fn valid_tag(tag: &str) -> bool {
    let mut parts = tag.split('-');
    let first = parts.next().unwrap_or("");
    tag.len() <= 16
        && (2..=3).contains(&first.len())
        && first.bytes().all(|b| b.is_ascii_alphabetic())
        && parts.all(|part| {
            (2..=8).contains(&part.len()) && part.bytes().all(|b| b.is_ascii_alphanumeric())
        })
}

fn plain(text: &str, max: usize) -> bool {
    !text.trim().is_empty() && text.chars().count() <= max && !text.chars().any(char::is_control)
}

impl Manifest {
    /// Reads `skin.toml`; the error is the one finding that says why it cannot be read.
    pub fn from_toml(text: &str) -> Result<Self, Vec<Finding>> {
        toml::from_str(text).map_err(|error| {
            vec![finding(
                Severity::Error,
                Problem::ManifestSyntax {
                    detail: error.message().to_owned(),
                },
            )]
        })
    }

    /// The manifest as pages use it: what `raw` leaves out of the frame, the modules and the places, from `below` (the
    /// default skin's manifest, for a manifest with `base`) or the core defaults. Written module options stay; the
    /// options `below` gives modules the manifest still turns on come along.
    fn resolve(raw: RawManifest, below: Option<&Manifest>) -> Self {
        let core = Frame::default();
        let frame = raw.frame.over(below.map_or(&core, |below| &below.frame));
        let enabled = raw
            .behaviors
            .enabled
            .clone()
            .or_else(|| below.map(|below| below.behaviors.enabled.clone()))
            .unwrap_or_default();
        let mut options: BTreeMap<String, BTreeMap<String, String>> = below
            .map(|below| {
                below
                    .behaviors
                    .options
                    .iter()
                    .filter(|(module, _)| enabled.contains(module))
                    .map(|(module, values)| (module.clone(), values.clone()))
                    .collect()
            })
            .unwrap_or_default();
        options.extend(raw.behaviors.options.clone());
        // Place by place: a place the manifest writes, even empty, replaces the one below.
        let layout = match (
            below
                .and_then(Manifest::places_value)
                .and_then(serde_json::Value::as_object),
            &raw.layout,
        ) {
            (Some(below), None | Some(serde_json::Value::Null)) => {
                Some(serde_json::Value::Object(below.clone()))
            }
            (Some(below), Some(serde_json::Value::Object(own))) => {
                let mut places = below.clone();
                for (place, blocks) in own {
                    places.insert(place.clone(), blocks.clone());
                }
                Some(serde_json::Value::Object(places))
            }
            _ => raw.layout.clone(),
        };
        Self {
            contract: raw.contract,
            id: raw.id,
            version: raw.version,
            name: raw.name,
            description: raw.description,
            author: raw.author,
            license: raw.license,
            min_forum: raw.min_forum,
            base: raw.base,
            palettes: raw.palettes,
            frame,
            behaviors: Behaviors { enabled, options },
            layout,
            written: Written {
                frame: raw.frame,
                behaviors: raw.behaviors,
                layout: raw.layout,
            },
        }
    }

    /// What the built-in default skin writes in its `[frame]`, `[layout]` and `[behaviors]` that this manifest leaves
    /// out, with what this skin gets there: the default skin's choice under `base = "default"`, the core default
    /// otherwise (docs/skins.md, "What a manifest leaves out"). `skin check` lists them.
    pub fn left_out(&self) -> Vec<LeftOut> {
        let Some(default) = default_skin_manifest() else {
            return Vec::new();
        };
        if self.id == super::DEFAULT_ID && self.base.is_none() {
            return Vec::new();
        }
        let mut out = Vec::new();
        let object = |frame: &RawFrame| match serde_json::to_value(frame) {
            Ok(serde_json::Value::Object(map)) => map,
            _ => Map::new(),
        };
        let theirs = object(&default.written.frame);
        let ours = object(&self.written.frame);
        let gets = object(&RawFrame::full(&self.frame));
        for (key, value) in &theirs {
            if !ours.contains_key(key) {
                out.push(LeftOut {
                    key: format!("frame.{key}"),
                    gets: gets
                        .get(key)
                        .map_or_else(|| "none".into(), ToString::to_string),
                    default_skin: value.to_string(),
                });
            }
        }
        let ids = |blocks: Option<&serde_json::Value>| {
            let ids: Vec<&str> = blocks
                .and_then(serde_json::Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|block| block.get("id").and_then(serde_json::Value::as_str))
                .collect();
            if ids.is_empty() {
                "none".to_owned()
            } else {
                ids.join(", ")
            }
        };
        let written_places = self
            .written
            .layout
            .as_ref()
            .and_then(serde_json::Value::as_object);
        let core = crate::layout::core_default().json();
        for (place, blocks) in default
            .written
            .layout
            .as_ref()
            .and_then(serde_json::Value::as_object)
            .into_iter()
            .flatten()
        {
            if written_places.is_some_and(|own| own.contains_key(place)) {
                continue;
            }
            let gets = match self.places_value() {
                Some(layout) if layout.get(place).is_some() => layout.get(place),
                _ => core.get(place),
            };
            out.push(LeftOut {
                key: format!("layout \"{place}\""),
                gets: ids(gets),
                default_skin: ids(Some(blocks)),
            });
        }
        if let Some(enabled) = &default.written.behaviors.enabled
            && self.written.behaviors.enabled.is_none()
        {
            let list = |names: &[String]| {
                if names.is_empty() {
                    "none".to_owned()
                } else {
                    names.join(", ")
                }
            };
            out.push(LeftOut {
                key: "behaviors.enabled".into(),
                gets: list(&self.behaviors.enabled),
                default_skin: list(enabled),
            });
        }
        out
    }

    /// The `[layout]` places when the manifest has any; absent and empty are no layout.
    pub fn places_value(&self) -> Option<&serde_json::Value> {
        self.layout.as_ref().filter(|layout| {
            !(layout.is_null() || layout.as_object().is_some_and(|o| o.is_empty()))
        })
    }

    /// The skin's default layout as pages read it (skipping what no longer passes); `None` without one.
    pub fn places(&self) -> Option<crate::layout::Places> {
        self.places_value()
            .map(|layout| crate::layout::Places::read(layout, &format!("skin {}", self.id)))
    }

    /// The normalized form stored in `gonof_common_skin.manifest` and in a pack.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("a manifest always serializes")
    }

    /// The name in `lang`, else English.
    pub fn name_in(&self, lang: crate::i18n::Lang) -> &str {
        self.name
            .get(lang.tag())
            .or_else(|| self.name.get("en"))
            .map_or(self.id.as_str(), String::as_str)
    }

    pub fn description_in(&self, lang: crate::i18n::Lang) -> &str {
        self.description
            .get(lang.tag())
            .or_else(|| self.description.get("en"))
            .map_or("", String::as_str)
    }

    /// Every palette the manifest names, the default first.
    pub fn palette_names(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.palettes.default.as_str())
            .chain(self.palettes.variants.iter().map(String::as_str))
    }

    /// The manifest's own rules. `trust` decides how the rules that are not about safety count.
    pub fn check(&self, trust: Trust) -> Vec<Finding> {
        let mut findings = Vec::new();
        let mut error = |problem| findings.push(finding(Severity::Error, problem));
        if self.contract != CONTRACT {
            error(Problem::ManifestContract {
                found: self.contract.to_string(),
            });
        }
        if !valid_id(&self.id) {
            error(Problem::ManifestId {
                value: self.id.chars().take(40).collect(),
            });
        }
        if parse_version(&self.version).is_none() {
            error(Problem::ManifestVersion {
                field: "version".into(),
            });
        }
        for (field, texts, max, required) in [
            ("name", &self.name, 60, true),
            ("description", &self.description, 300, false),
        ] {
            if (required || !texts.is_empty()) && !texts.contains_key("en") {
                error(Problem::ManifestName {
                    field: field.into(),
                });
            }
            if texts.len() > 32
                || texts
                    .iter()
                    .any(|(tag, text)| !valid_tag(tag) || !plain(text, max))
            {
                error(Problem::ManifestText {
                    field: field.into(),
                });
            }
        }
        for (field, text, max) in [
            ("author", &self.author, 100),
            ("license", &self.license, 64),
        ] {
            if !text.is_empty() && !plain(text, max) {
                error(Problem::ManifestText {
                    field: field.into(),
                });
            }
        }
        if !self.min_forum.is_empty() {
            match parse_version(&self.min_forum) {
                None => error(Problem::ManifestVersion {
                    field: "min_forum".into(),
                }),
                Some(needed) if parse_version(crate::VERSION).is_some_and(|ours| ours < needed) => {
                    error(Problem::ManifestMinForum {
                        version: self.min_forum.clone(),
                    });
                }
                Some(_) => {}
            }
        }
        // Only the built-in default skin can be a base, and not of itself.
        if let Some(base) = &self.base
            && (base != BASE_DEFAULT || self.id == super::DEFAULT_ID)
        {
            error(Problem::ManifestValue {
                field: "base".into(),
            });
        }
        let names: Vec<&str> = self.palette_names().collect();
        if names.len() > 9
            || names.iter().any(|name| !super::palette::valid_name(name))
            || (1..names.len()).any(|i| names[..i].contains(&names[i]))
        {
            error(Problem::ManifestValue {
                field: "palettes".into(),
            });
        }
        // Side navigation shows the blocks of `side.nav`, so the skin's own layout must give it some; the header's
        // board navigation may only be left out when the side navigation takes its place (docs/skins.md, "Frame").
        if self.frame.nav == Nav::Side
            && !self
                .places_value()
                .and_then(|layout| layout.get(crate::layout::Place::SideNav.name()))
                .and_then(serde_json::Value::as_array)
                .is_some_and(|blocks| !blocks.is_empty())
        {
            error(Problem::ManifestSideNav);
        }
        if !self.frame.header_boards && self.frame.nav != Nav::Side {
            error(Problem::ManifestValue {
                field: "frame.header_boards".into(),
            });
        }
        if self.frame.header != Header::Standard && self.frame.header_boards {
            error(Problem::ManifestValue {
                field: "frame.header".into(),
            });
        }
        // Thread pages may leave out the side navigation only where the drawer can take its place at every width:
        // side navigation without the header's boards (router/nav_fit.rs fitted those with the drawer toggle only
        // below 1100px), and not under the rail header, whose start rail is the side navigation.
        if !self.frame.thread_side_nav
            && (self.frame.nav != Nav::Side
                || self.frame.header_boards
                || self.frame.header == Header::Rail)
        {
            error(Problem::ManifestValue {
                field: "frame.thread_side_nav".into(),
            });
        }
        // The side column's foot needs a side column with room for words: not the top navigation, nor the rail.
        if self.frame.side_foot
            && (self.frame.nav != Nav::Side || self.frame.header == Header::Rail)
        {
            error(Problem::ManifestValue {
                field: "frame.side_foot".into(),
            });
        }
        // The footer in the main column needs a side column beside it.
        if self.frame.colophon_column && self.frame.nav != Nav::Side {
            error(Problem::ManifestValue {
                field: "frame.colophon_column".into(),
            });
        }
        if let Some(height) = &self.frame.masthead_height {
            let valid = height
                .strip_suffix("px")
                .and_then(|number| number.parse::<u32>().ok())
                .is_some_and(|number| (40..=120).contains(&number) && height.len() <= 6);
            if !valid {
                error(Problem::ManifestValue {
                    field: "frame.masthead_height".into(),
                });
            }
        }
        // Only the modules this core has; a name from a newer core is not supported here.
        let enabled = &self.behaviors.enabled;
        if enabled
            .iter()
            .any(|name| !BEHAVIORS.contains(&name.as_str()))
        {
            error(Problem::ManifestUnsupported {
                field: "behaviors.enabled".into(),
            });
        } else if (1..enabled.len()).any(|i| enabled[..i].contains(&enabled[i])) {
            error(Problem::ManifestValue {
                field: "behaviors.enabled".into(),
            });
        }
        // Options only for modules the skin turns on, only those the module takes, and only their values.
        for (module, values) in &self.behaviors.options {
            if !enabled.contains(module) {
                error(Problem::ManifestValue {
                    field: format!(
                        "behaviors.options.{}",
                        module.chars().take(40).collect::<String>()
                    ),
                });
                continue;
            }
            for (option, value) in values {
                match BEHAVIOR_OPTIONS
                    .iter()
                    .find(|(name, known, _)| name == module && known == option)
                {
                    None => error(Problem::ManifestUnsupported {
                        field: format!(
                            "behaviors.options.{module}.{}",
                            option.chars().take(40).collect::<String>()
                        ),
                    }),
                    Some((_, _, allowed)) if !allowed.contains(&value.as_str()) => {
                        error(Problem::ManifestValue {
                            field: format!("behaviors.options.{module}.{option}"),
                        });
                    }
                    Some(_) => {}
                }
            }
        }
        if let Some(layout) = self.places_value()
            && let Err(problem) = crate::layout::Places::parse(layout)
        {
            error(Problem::ManifestLayout {
                path: problem.path,
                problem: problem.problem.code().into(),
            });
        }
        // A built-in skin writes only English here; its names are messages (`super::builtin_text`), which must exist.
        if trust == Trust::Builtin {
            for (field, texts) in [("name", &self.name), ("description", &self.description)] {
                if texts.keys().any(|tag| tag != "en") {
                    findings.push(finding(
                        Severity::Error,
                        Problem::ManifestBuiltinText {
                            field: field.into(),
                        },
                    ));
                }
            }
            if super::builtin_text(&self.id, crate::i18n::Lang::default()).is_none() {
                findings.push(finding(
                    Severity::Error,
                    Problem::ManifestBuiltinMessages {
                        id: self.id.clone(),
                    },
                ));
            }
        }
        // A built-in skin keeps the header the core measured (docs/styles.md, "Header navigation widths").
        if self.frame.masthead_height.is_some() {
            findings.push(finding(
                trust.style(),
                Problem::MastheadSize {
                    property: "frame.masthead_height".into(),
                },
            ));
        }
        findings
    }
}

fn finding(severity: Severity, problem: Problem) -> Finding {
    Finding {
        file: "skin.toml".into(),
        line: None,
        severity,
        problem,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEDGER: &str = r#"
contract = 1
id = "ledger"
version = "1.2.0"
name = { en = "Ledger", fr = "Registre" }
description = { en = "Flat surfaces separated by rules" }
author = "Someone"
license = "MIT"
min_forum = "0.1.0"

[palettes]
default = "main"
variants = ["contrast"]

[frame]
avatar_shape = "circle"
"#;

    #[test]
    fn a_manifest_reads_and_normalizes() {
        let manifest = Manifest::from_toml(LEDGER).unwrap();
        assert_eq!(manifest.check(Trust::External), []);
        assert_eq!(manifest.frame.avatar_shape, AvatarShape::Circle);
        assert_eq!(manifest.frame.nav, Nav::Top);
        assert_eq!(
            manifest.palette_names().collect::<Vec<_>>(),
            ["main", "contrast"]
        );
        let json = manifest.to_json();
        assert_eq!(
            json,
            r#"{"contract":1,"id":"ledger","version":"1.2.0","name":{"en":"Ledger","fr":"Registre"},"description":{"en":"Flat surfaces separated by rules"},"author":"Someone","license":"MIT","min_forum":"0.1.0","palettes":{"default":"main","variants":["contrast"]},"frame":{"nav":"top","header_boards":true,"avatar_shape":"circle"},"behaviors":{"enabled":[]}}"#
        );
        assert_eq!(serde_json::from_str::<Manifest>(&json).unwrap(), manifest);
    }

    #[test]
    fn module_options_are_stored_and_written_for_the_page() {
        let text = "contract = 1\nid = \"ruled\"\nversion = \"1.0.0\"\nname = { en = \"Ruled\" }\n[palettes]\ndefault = \"main\"\n[behaviors]\nenabled = [\"timeline\", \"docked-composer\"]\n[behaviors.options.docked-composer]\npreview = \"wide\"\n";
        let manifest = Manifest::from_toml(text).unwrap();
        assert_eq!(
            manifest.check(Trust::Builtin).len(),
            1,
            "only the missing built-in messages"
        );
        let json = manifest.to_json();
        assert!(
            json.ends_with(r#""behaviors":{"enabled":["timeline","docked-composer"],"options":{"docked-composer":{"preview":"wide"}}}}"#),
            "{json}"
        );
        assert_eq!(serde_json::from_str::<Manifest>(&json).unwrap(), manifest);
        let enabled = manifest.behaviors.enabled.clone();
        assert_eq!(
            manifest.behaviors.options_json(&enabled).as_deref(),
            Some(r#"{"docked-composer":{"preview":"wide"}}"#)
        );
        // A page that loads no modules writes none.
        assert_eq!(manifest.behaviors.options_json(&[]), None);
        assert_eq!(Behaviors::default().options_json(&enabled), None);
    }

    /// The problems of a manifest checked as an external skin (the built-in rules are tested on their own below).
    fn problems(text: &str) -> Vec<Problem> {
        match Manifest::from_toml(text) {
            Ok(manifest) => manifest
                .check(Trust::External)
                .into_iter()
                .map(|f| f.problem)
                .collect(),
            Err(findings) => findings.into_iter().map(|f| f.problem).collect(),
        }
    }

    #[test]
    fn invalid_manifests_say_why() {
        let base = "contract = 1\nid = \"ruled\"\nversion = \"1.0.0\"\nname = { en = \"Ruled\" }\n[palettes]\ndefault = \"main\"\n";
        assert_eq!(problems(base), []);
        assert!(matches!(
            problems(&base.replace("contract = 1", "contract = 2"))[..],
            [Problem::ManifestContract { .. }]
        ));
        assert!(matches!(
            problems(&base.replace("\"ruled\"", "\"Ruled\""))[..],
            [Problem::ManifestId { .. }]
        ));
        assert!(matches!(
            problems(&base.replace("1.0.0", "one"))[..],
            [Problem::ManifestVersion { .. }]
        ));
        assert!(matches!(
            problems(&base.replace("en = \"Ruled\"", "fr = \"Registre\""))[..],
            [Problem::ManifestName { .. }]
        ));
        assert!(matches!(
            problems(&base.replacen("[palettes]", "min_forum = \"99.0.0\"\n[palettes]", 1))[..],
            [Problem::ManifestMinForum { .. }]
        ));
        // Side navigation needs blocks in side.nav; the header boards may only be left out under it.
        assert!(matches!(
            problems(&format!("{base}[frame]\nnav = \"side\"\n"))[..],
            [Problem::ManifestSideNav]
        ));
        let side_nav = "[layout]\n\"side.nav\" = [{ id = \"boards\", source = \"nav-boards\" }]\n";
        assert_eq!(
            problems(&format!(
                "{base}[frame]\nnav = \"side\"\nheader_boards = false\n{side_nav}"
            )),
            []
        );
        assert!(matches!(
            problems(&format!(
                "{base}[frame]\nnav = \"side\"\n[layout]\n\"side.nav\" = []\n"
            ))[..],
            [Problem::ManifestSideNav]
        ));
        assert!(matches!(
            &problems(&format!("{base}[frame]\nheader_boards = false\n"))[..],
            [Problem::ManifestValue { field }] if field == "frame.header_boards"
        ));
        // The compact header only beside side navigation without the header's boards, and stored only when chosen.
        let compact = Manifest::from_toml(&format!(
            "{base}[frame]\nnav = \"side\"\nheader_boards = false\nheader = \"compact\"\n{side_nav}"
        ))
        .unwrap();
        assert_eq!(compact.check(Trust::External), []);
        assert!(compact.to_json().contains(r#""header":"compact""#));
        // The rail header under the same condition.
        let rail = Manifest::from_toml(&format!(
            "{base}[frame]\nnav = \"side\"\nheader_boards = false\nheader = \"rail\"\n{side_nav}"
        ))
        .unwrap();
        assert_eq!(rail.check(Trust::External), []);
        assert!(rail.to_json().contains(r#""header":"rail""#));
        assert!(matches!(
            &problems(&format!(
                "{base}[frame]\nnav = \"side\"\nheader = \"rail\"\n{side_nav}"
            ))[..],
            [Problem::ManifestValue { field }] if field == "frame.header"
        ));
        assert!(matches!(
            &problems(&format!(
                "{base}[frame]\nnav = \"side\"\nheader = \"compact\"\n{side_nav}"
            ))[..],
            [Problem::ManifestValue { field }] if field == "frame.header"
        ));
        assert!(
            !Manifest::from_toml(base)
                .unwrap()
                .to_json()
                .contains("header\"")
        );
        // The page head and the home page keep the stored form of manifests that leave them at their defaults.
        let framed = Manifest::from_toml(&format!(
            "{base}[frame]\npage_head = \"banner\"\nhome = \"boards\"\n"
        ))
        .unwrap();
        assert_eq!(framed.check(Trust::External), []);
        assert!(
            framed
                .to_json()
                .contains(r#""page_head":"banner","home":"boards""#)
        );
        assert!(
            !Manifest::from_toml(base)
                .unwrap()
                .to_json()
                .contains("home")
        );
        assert!(matches!(
            problems(&format!("{base}[frame]\nhome = \"gallery\"\n"))[..],
            [Problem::ManifestSyntax { .. }]
        ));
        // The wide band is stored by name; thread pages without the side navigation need it without the header's
        // boards, and not under the rail header.
        let wide = Manifest::from_toml(&format!(
            "{base}[frame]\nnav = \"side\"\nheader_boards = false\npage_head = \"wide\"\nthread_side_nav = false\n{side_nav}"
        ))
        .unwrap();
        assert_eq!(wide.check(Trust::External), []);
        let stored = wide.to_json();
        assert!(stored.contains(r#""page_head":"wide""#), "{stored}");
        let phone =
            Manifest::from_toml(&format!("{base}[frame]\nphone_header = \"title\"\n")).unwrap();
        assert_eq!(phone.check(Trust::External), []);
        assert!(phone.to_json().contains(r#""phone_header":"title""#));
        assert!(
            !Manifest::from_toml(base)
                .unwrap()
                .to_json()
                .contains("phone_header")
        );
        assert!(stored.contains(r#""thread_side_nav":false"#), "{stored}");
        assert!(
            !Manifest::from_toml(base)
                .unwrap()
                .to_json()
                .contains("thread_side_nav")
        );
        for frame in [
            "thread_side_nav = false\n".to_owned(),
            format!("nav = \"side\"\nthread_side_nav = false\n{side_nav}"),
            format!(
                "nav = \"side\"\nheader_boards = false\nheader = \"rail\"\nthread_side_nav = false\n{side_nav}"
            ),
        ] {
            assert!(
                matches!(
                    &problems(&format!("{base}[frame]\n{frame}"))[..],
                    [Problem::ManifestValue { field }] if field == "frame.thread_side_nav"
                ),
                "{frame}"
            );
        }
        // The thread's tools at its foot, the heart, the side column's foot and the footer in the main column are
        // stored only when on; the foot needs a side column outside the rail header, the footer a side column.
        let footed = Manifest::from_toml(&format!(
            "{base}[frame]\nnav = \"side\"\nheader_boards = false\nthread_actions_foot = true\nlike_heart = true\nside_foot = true\ncolophon_column = true\n{side_nav}"
        ))
        .unwrap();
        assert_eq!(footed.check(Trust::External), []);
        let stored = footed.to_json();
        for field in [
            r#""thread_actions_foot":true"#,
            r#""like_heart":true"#,
            r#""side_foot":true"#,
            r#""colophon_column":true"#,
        ] {
            assert!(stored.contains(field), "{stored}");
        }
        let plain = Manifest::from_toml(base).unwrap().to_json();
        for field in [
            "thread_actions_foot",
            "like_heart",
            "side_foot",
            "colophon_column",
        ] {
            assert!(!plain.contains(field), "{plain}");
        }
        for frame in [
            "side_foot = true\n".to_owned(),
            format!(
                "nav = \"side\"\nheader_boards = false\nheader = \"rail\"\nside_foot = true\n{side_nav}"
            ),
        ] {
            assert!(
                matches!(
                    &problems(&format!("{base}[frame]\n{frame}"))[..],
                    [Problem::ManifestValue { field }] if field == "frame.side_foot"
                ),
                "{frame}"
            );
        }
        assert!(
            matches!(
                &problems(&format!("{base}[frame]\ncolophon_column = true\n"))[..],
                [Problem::ManifestValue { field }] if field == "frame.colophon_column"
            ),
            "the footer in the main column without side navigation"
        );
        // Behavior modules: only built-in ones, each once.
        assert_eq!(
            problems(&format!(
                "{base}[behaviors]\nenabled = [\"timeline\", \"progress\"]\n"
            )),
            []
        );
        assert!(matches!(
            problems(&format!("{base}[behaviors]\nenabled = [\"confetti\"]\n"))[..],
            [Problem::ManifestUnsupported { .. }]
        ));
        assert!(matches!(
            problems(&format!(
                "{base}[behaviors]\nenabled = [\"timeline\", \"timeline\"]\n"
            ))[..],
            [Problem::ManifestValue { .. }]
        ));
        // Module options: only for an enabled module, only the options it takes, only their values.
        let composer = format!("{base}[behaviors]\nenabled = [\"docked-composer\"]\n");
        assert_eq!(
            problems(&format!(
                "{composer}[behaviors.options.docked-composer]\npreview = \"wide\"\n"
            )),
            []
        );
        assert!(matches!(
            &problems(&format!(
                "{base}[behaviors.options.docked-composer]\npreview = \"wide\"\n"
            ))[..],
            [Problem::ManifestValue { field }] if field == "behaviors.options.docked-composer"
        ));
        assert!(matches!(
            &problems(&format!(
                "{composer}[behaviors.options.docked-composer]\nsize = \"large\"\n"
            ))[..],
            [Problem::ManifestUnsupported { field }] if field == "behaviors.options.docked-composer.size"
        ));
        assert!(matches!(
            &problems(&format!(
                "{composer}[behaviors.options.docked-composer]\npreview = \"sometimes\"\n"
            ))[..],
            [Problem::ManifestValue { field }] if field == "behaviors.options.docked-composer.preview"
        ));
        assert!(
            Manifest::from_toml(&format!(
                "{composer}[behaviors.options.docked-composer]\npreview = 1\n"
            ))
            .is_err(),
            "option values are words"
        );
        assert!(matches!(
            &problems(&format!("{base}[layout]\nhome = 1\n"))[..],
            [Problem::ManifestLayout { path, problem }] if path == "places.home" && problem == "unknown"
        ));
        assert!(
            problems(&format!(
                "{base}[layout]\n\"footer\" = [{{ id = \"note\", source = \"markdown\", body = {{ en = \"Hello\" }} }}]\n"
            ))
            .is_empty(),
            "a valid layout passes"
        );
        assert!(matches!(
            problems(&format!("{base}color = \"red\"\n"))[..],
            [Problem::ManifestSyntax { .. }]
        ));
        // Built-in skins write only English and need messages for their id; external skins write any language.
        let builtin = |text: &str| {
            Manifest::from_toml(text)
                .unwrap()
                .check(Trust::Builtin)
                .into_iter()
                .map(|f| f.problem)
                .collect::<Vec<_>>()
        };
        let default = base.replace("\"ruled\"", "\"default\"");
        assert_eq!(builtin(&default), []);
        assert!(matches!(
            builtin(&default.replace("en = \"Ruled\"", "en = \"Ruled\", fr = \"Registre\""))[..],
            [Problem::ManifestBuiltinText { .. }]
        ));
        assert!(matches!(
            builtin(base)[..],
            [Problem::ManifestBuiltinMessages { .. }]
        ));
        let external = Manifest::from_toml(
            &base.replace("en = \"Ruled\"", "en = \"Ruled\", fr = \"Registre\""),
        )
        .unwrap();
        assert_eq!(external.check(Trust::External), []);
        // A declared header height is a style rule: it blocks built-in skins and warns for the others.
        let manifest =
            Manifest::from_toml(&format!("{base}[frame]\nmasthead_height = \"52px\"\n")).unwrap();
        let severity = |trust| {
            manifest
                .check(trust)
                .into_iter()
                .find(|f| matches!(f.problem, Problem::MastheadSize { .. }))
                .map(|f| f.severity)
        };
        assert_eq!(severity(Trust::Builtin), Some(Severity::Error));
        assert_eq!(severity(Trust::External), Some(Severity::Warning));
    }

    const BASED: &str = "contract = 1\nid = \"based\"\nversion = \"1.0.0\"\nname = { en = \"Based\" }\nbase = \"default\"\n[palettes]\ndefault = \"main\"\n";

    /// The built-in default skin's manifest, read as a skin of its own.
    fn default_skin() -> Manifest {
        default_skin_manifest().expect("the default skin's manifest reads")
    }

    #[test]
    fn a_manifest_based_on_the_default_skin_takes_what_it_leaves_out() {
        let default = default_skin();
        let based = Manifest::from_toml(BASED).unwrap();
        assert_eq!(based.check(Trust::External), []);
        assert_eq!(based.frame, default.frame);
        assert_eq!(based.frame.nav, Nav::Side);
        assert!(!based.frame.header_boards);
        assert_eq!(based.frame.avatar_shape, AvatarShape::Circle);
        assert_eq!(based.behaviors, default.behaviors);
        assert_eq!(based.behaviors.enabled.len(), 10);
        assert_eq!(based.places_value(), default.places_value());
        // The places it leaves out to the default skin too come from the core default layout.
        let places = based.places().unwrap();
        let (side, origin) =
            crate::layout::resolve(crate::layout::Place::SideNav, None, None, Some(&places));
        assert_eq!((side.len(), origin), (3, crate::layout::Taken::Skin));
        let (aside, origin) =
            crate::layout::resolve(crate::layout::Place::ThreadAside, None, None, Some(&places));
        assert_eq!(
            aside
                .iter()
                .map(|block| block.id.as_str())
                .collect::<Vec<_>>(),
            ["reply", "outline"]
        );
        assert_eq!(origin, crate::layout::Taken::Skin);
        assert_eq!(
            crate::layout::resolve(crate::layout::Place::HomeAside, None, None, Some(&places)).1,
            crate::layout::Taken::Core
        );
        // A site's own place still comes first.
        let site = crate::layout::Places::parse(&serde_json::json!({"thread.aside": []})).unwrap();
        assert_eq!(
            crate::layout::resolve(
                crate::layout::Place::ThreadAside,
                None,
                Some(&site),
                Some(&places)
            ),
            (&[][..], crate::layout::Taken::Site)
        );
        // Stored as written, so it takes the default skin's choices again whenever it is read.
        let json = based.to_json();
        assert_eq!(
            json,
            r#"{"contract":1,"id":"based","version":"1.0.0","name":{"en":"Based"},"base":"default","palettes":{"default":"main","variants":[]}}"#
        );
        let read = serde_json::from_str::<Manifest>(&json).unwrap();
        assert_eq!(read, based);
        assert_eq!(read.frame, default.frame);
        assert_eq!(read.places_value(), default.places_value());
    }

    #[test]
    fn what_a_based_manifest_writes_replaces_the_default_skins_choice() {
        let manifest = Manifest::from_toml(&format!(
            "{BASED}[frame]\nnav = \"top\"\nheader_boards = true\npage_head = \"banner\"\n[layout]\n\"thread.aside\" = []\n\"footer\" = [{{ id = \"note\", source = \"markdown\", body = {{ en = \"Hi\" }} }}]\n[behaviors]\nenabled = [\"timeline\"]\n"
        ))
        .unwrap();
        assert_eq!(manifest.check(Trust::External), []);
        assert_eq!(manifest.frame.nav, Nav::Top);
        assert!(manifest.frame.header_boards);
        assert_eq!(manifest.frame.page_head, PageHead::Banner);
        // Keys it leaves out are still the default skin's.
        assert_eq!(manifest.frame.avatar_shape, AvatarShape::Circle);
        assert_eq!(manifest.behaviors.enabled, ["timeline"]);
        let layout = manifest.places_value().unwrap();
        assert_eq!(layout["thread.aside"], serde_json::json!([]));
        assert_eq!(layout["footer"][0]["id"], "note");
        assert_eq!(layout["side.nav"].as_array().unwrap().len(), 3);
        let json = manifest.to_json();
        assert!(
            json.ends_with(r#""base":"default","palettes":{"default":"main","variants":[]},"frame":{"nav":"top","header_boards":true,"page_head":"banner"},"behaviors":{"enabled":["timeline"]},"layout":{"footer":[{"body":{"en":"Hi"},"id":"note","source":"markdown"}],"thread.aside":[]}}"#),
            "{json}"
        );
        assert_eq!(serde_json::from_str::<Manifest>(&json).unwrap(), manifest);
        // The merged result is checked: the top navigation with the header's boards left out, as the default skin
        // chooses, is refused; so is a block id the default skin's places already use.
        assert!(matches!(
            &problems(&format!("{BASED}[frame]\nnav = \"top\"\n"))[..],
            [Problem::ManifestValue { field }] if field == "frame.header_boards"
        ));
        assert!(matches!(
            &problems(&format!(
                "{BASED}[layout]\n\"home.aside\" = [{{ id = \"reply\", source = \"member-card\" }}]\n"
            ))[..],
            [Problem::ManifestLayout { .. }]
        ));
        // Only the built-in default skin can be a base, and not of itself; a base that cannot be used gives the core
        // defaults.
        let other = BASED.replace("base = \"default\"", "base = \"ledger\"");
        assert!(matches!(
            &problems(&other)[..],
            [Problem::ManifestValue { field }] if field == "base"
        ));
        assert_eq!(Manifest::from_toml(&other).unwrap().frame, Frame::default());
        let itself = BASED.replace("\"based\"", "\"default\"");
        assert!(matches!(
            &problems(&itself)[..],
            [Problem::ManifestValue { field }] if field == "base"
        ));
        assert_eq!(
            Manifest::from_toml(&itself).unwrap().frame,
            Frame::default()
        );
    }

    #[test]
    fn module_options_of_the_base_follow_the_modules_the_skin_keeps() {
        let below = Manifest::from_toml(&format!(
            "{}[behaviors]\nenabled = [\"timeline\", \"docked-composer\"]\n[behaviors.options.docked-composer]\npreview = \"wide\"\n",
            BASED.replace("base = \"default\"\n", "")
        ))
        .unwrap();
        let raw = |text: &str| toml::from_str::<RawManifest>(&format!("{BASED}{text}")).unwrap();
        let inherited = Manifest::resolve(raw(""), Some(&below));
        assert_eq!(inherited.behaviors, below.behaviors);
        let dropped =
            Manifest::resolve(raw("[behaviors]\nenabled = [\"timeline\"]\n"), Some(&below));
        assert!(dropped.behaviors.options.is_empty());
        let own = Manifest::resolve(
            raw("[behaviors.options.docked-composer]\npreview = \"on\"\n"),
            Some(&below),
        );
        assert_eq!(
            own.behaviors
                .options_json(&own.behaviors.enabled)
                .as_deref(),
            Some(r#"{"docked-composer":{"preview":"on"}}"#)
        );
        assert_eq!(own.check(Trust::External), []);
    }

    #[test]
    fn skin_check_lists_what_a_manifest_leaves_out_to_the_core_or_the_default_skin() {
        let plain = Manifest::from_toml(
            "contract = 1\nid = \"ruled\"\nversion = \"1.0.0\"\nname = { en = \"Ruled\" }\n[palettes]\ndefault = \"main\"\n[frame]\navatar_shape = \"circle\"\n",
        )
        .unwrap();
        let left_out = plain.left_out();
        let keys: Vec<&str> = left_out.iter().map(|item| item.key.as_str()).collect();
        assert_eq!(
            keys,
            [
                "frame.header_boards",
                "frame.nav",
                "layout \"side.nav\"",
                "layout \"thread.aside\"",
                "behaviors.enabled"
            ]
        );
        assert_eq!(left_out[1].gets, "\"top\"");
        assert_eq!(left_out[1].default_skin, "\"side\"");
        assert_eq!(left_out[2].gets, "none");
        assert_eq!(left_out[3].gets, "member-card-thread");
        assert_eq!(left_out[3].default_skin, "reply, outline");
        assert_eq!(left_out[4].gets, "none");
        // Based on the default skin, it gets the default skin's choice in each.
        let based =
            Manifest::from_toml(&format!("{BASED}[frame]\navatar_shape = \"square\"\n")).unwrap();
        let left_out = based.left_out();
        assert_eq!(left_out.len(), 5);
        assert!(left_out.iter().all(|item| item.gets == item.default_skin));
        // The default skin and a skin that writes everything leave out nothing.
        assert_eq!(default_skin().left_out(), []);
        let mut full = default_skin();
        full.id = "copy".into();
        assert_eq!(full.left_out(), []);
    }

    #[test]
    fn versions_compare_by_number() {
        assert_eq!(parse_version("0.1.3"), Some([0, 1, 3]));
        assert_eq!(parse_version("0.1.1-dev.1"), Some([0, 1, 1]));
        assert!(parse_version("0.10.0") > parse_version("0.9.9"));
        assert_eq!(parse_version("1.2.3-rc.1"), Some([1, 2, 3]));
        // The version goes into a CSS comment: nothing that could end it.
        for bad in [
            "",
            "1",
            "1.2",
            "1.2.3.4",
            "a.b.c",
            "1..2",
            "-1.0.0",
            "1.0.0-",
            "1.0.0-*/x{}/*",
            "1.0.0 beta",
        ] {
            assert_eq!(parse_version(bad), None, "{bad}");
        }
    }
}

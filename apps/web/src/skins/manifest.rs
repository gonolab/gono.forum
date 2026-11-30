//! `skin.toml`, the skin manifest (docs/skins.md, "The manifest"). Read from TOML in a skin directory and from JSON
//! in a skin pack and in `gonof_common_skin.manifest`; both come into [`Manifest`] and are stored as its normalized
//! JSON.
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::css_check::{Finding, Problem, Severity, Trust};

/// The version of the skin contract this core reads.
pub const CONTRACT: u32 = 1;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub contract: u32,
    pub id: String,
    pub version: String,
    /// By language tag; English is required.
    pub name: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub description: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub author: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub license: String,
    /// The oldest Gono Forum version the skin works with; empty for any.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub min_forum: String,
    pub palettes: PaletteList,
    #[serde(default)]
    pub frame: Frame,
    #[serde(default)]
    pub behaviors: Behaviors,
    /// The skin's default layout: places with their blocks, in the format of a layout document's `places`
    /// (docs/skins.md, "Places and blocks"), checked as strictly as a saved document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<serde_json::Value>,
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

impl PageHead {
    fn is_column(&self) -> bool {
        *self == Self::Column
    }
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

impl Header {
    fn is_standard(&self) -> bool {
        *self == Self::Standard
    }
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

impl PhoneHeader {
    fn is_brand(&self) -> bool {
        *self == Self::Brand
    }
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

    fn is_threads(&self) -> bool {
        *self == Self::Threads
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Frame {
    #[serde(default = "Frame::top")]
    pub nav: Nav,
    #[serde(default = "Frame::yes")]
    pub header_boards: bool,
    /// The declared header height (`--masthead-h`), such as `52px`; `None` keeps the core's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub masthead_height: Option<String>,
    #[serde(default = "Frame::member")]
    pub avatar_shape: AvatarShape,
    /// Left out of the stored form while it is the default, so manifests written before it keep their bytes.
    #[serde(default, skip_serializing_if = "PageHead::is_column")]
    pub page_head: PageHead,
    /// The skin's default for the home page; a layout document may choose otherwise. Left out while it is the
    /// default.
    #[serde(default, skip_serializing_if = "HomeView::is_threads")]
    pub home: HomeView,
    /// The header's layout. Left out while it is the default.
    #[serde(default, skip_serializing_if = "Header::is_standard")]
    pub header: Header,
    /// Thread pages show the side navigation (docs/skins.md, "Side navigation"); `false` leaves it out there, so the
    /// thread and its aside take the page width and the header's drawer holds the navigation at every width. Left out
    /// while it is the default.
    #[serde(default = "Frame::yes", skip_serializing_if = "Frame::is_yes")]
    pub thread_side_nav: bool,
    /// The header on phones. Left out while it is the default.
    #[serde(default, skip_serializing_if = "PhoneHeader::is_brand")]
    pub phone_header: PhoneHeader,
    /// The thread summary also names the thread's likes, how many members posted in it and the most active of them
    /// (docs/skins.md, "Optional elements"), which costs thread pages one more statement (docs/queries.md, "Thread
    /// page"). Left out while it is the default, `false`.
    #[serde(default, skip_serializing_if = "Frame::is_no")]
    pub thread_participants: bool,
    /// The thread's tools (reply, follow, move and share) sit after the floors, before the thread foot, instead of in
    /// the thread head (docs/skins.md, "Frame"). Left out while it is the default, `false`.
    #[serde(default, skip_serializing_if = "Frame::is_no")]
    pub thread_actions_foot: bool,
    /// The like control draws a heart instead of a raised thumb. Left out while it is the default, `false`.
    #[serde(default, skip_serializing_if = "Frame::is_no")]
    pub like_heart: bool,
    /// The side column ends with a foot: a "More" menu that holds the footer's links, which the footer then leaves
    /// out, and the theme switch, which the header then leaves out (docs/skins.md, "Side navigation"). Only with side
    /// navigation outside the rail header. Left out while it is the default, `false`.
    #[serde(default, skip_serializing_if = "Frame::is_no")]
    pub side_foot: bool,
    /// The footer, "Built on Gono Forum" with it, ends the main column beside the side column instead of spanning the
    /// page under both (docs/skins.md, "Built on Gono Forum"). Only with side navigation. Left out while it is the
    /// default, `false`.
    #[serde(default, skip_serializing_if = "Frame::is_no")]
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

    fn top() -> Nav {
        Nav::Top
    }
    fn yes() -> bool {
        true
    }
    fn is_yes(value: &bool) -> bool {
        *value
    }
    fn is_no(value: &bool) -> bool {
        !*value
    }
    fn member() -> AvatarShape {
        AvatarShape::Member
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

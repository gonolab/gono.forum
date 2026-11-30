//! The blocks of a page's places (docs/skins.md, "Places and blocks"): which blocks a page shows, read through the
//! data sources (`router/data_sources.rs`) and rendered by their views (`templates/blocks/<source>/<view>.html`).
//!
//! A block that fails to read (its board was deleted, its thread is gone) is skipped and logged; a page never fails
//! because of a block, except that an unavailable Redis turns the request into a 503 as everywhere else. Every block,
//! shown or skipped, is recorded for the debug panel with its time.
use std::time::Instant;

use askama::Template;
use serde_json::{Map, Value};

use super::data_sources::{self, FetchError, Filters, PageContext};
use super::{AppState, AvatarView, FriendLinksCard, NavigationLink, PageMeta, list_avatar};
use crate::content::Thread;
use crate::data::{
    MAX_BLOCKS_PER_PAGE,
    params::{Days, Params, Sort},
    records::{self, Records},
};
use crate::debug::trace::LayoutSkip;
use crate::layout::{self, Block, Core, Kind, Place};
use crate::organization::ForumRecord;

/// A board page's head, which the board-head block shows (and the search results show without block hooks).
pub(super) struct BoardHead {
    /// The board, written as `data-board` so the board variables reach the head; `None` for search results.
    pub fid: Option<i64>,
    pub heading: String,
    pub icon: String,
    /// The board's glyph, for the optional glyph beside the heading; a board with an uploaded icon shows that.
    pub glyph: Option<&'static crate::organization::glyphs::Glyph>,
    /// The board's thread count and posts today, for the optional counts: `None` where the board statistics have
    /// none (a board anonymous visitors cannot read, statistics turned off for the directory) and for search.
    pub count: Option<crate::content::ForumCount>,
    pub follow: Option<super::social::Control>,
    pub filter: Option<super::forum_filters::Control>,
    pub description: String,
    /// `(uid, name)`: own moderators first, then those inherited from the parent board.
    pub moderators: Vec<(i64, String)>,
    pub guidance: Vec<String>,
}

/// What a page offers its blocks.
pub(super) struct Page<'a> {
    pub kind: layout::Page,
    /// The board of a board page or of a thread page's thread.
    pub board: Option<&'a ForumRecord>,
    pub thread: Option<&'a Thread>,
    /// The head of a board page, taken by its board-head block.
    pub board_head: Option<BoardHead>,
    /// The page shows the friend links (page 1 of the main domain's home page, not search).
    pub friend_links: bool,
    /// The site-wide content version the page's list already read, for the newest members.
    pub list_revision: Option<i64>,
    /// Members the viewer blocked, as the page already read them; `None` reads them only when a data-source block
    /// needs them.
    pub blocked: Option<Vec<i64>>,
    /// The page opens with the board directory (docs/skins.md, "Board directory home"): page 1 of the home page's
    /// bare address when the layout chooses it.
    pub directory: bool,
}

impl Page<'_> {
    /// A page without a board, a thread or a board head: the site's member lists and the member center.
    pub fn other(kind: layout::Page) -> Self {
        Self {
            kind,
            board: None,
            thread: None,
            board_head: None,
            friend_links: false,
            list_revision: None,
            blocked: None,
            directory: false,
        }
    }
}

/// The board directory a home page opens with: the top-level boards the visitor sees, with their counts and latest
/// threads, read through the `boards` data source.
pub(super) struct Directory {
    pub items: Vec<DirectoryItem>,
}

pub(super) struct DirectoryItem {
    pub board: records::BoardRecord,
    /// The avatar of the latest thread's last poster, when the board shows one.
    pub avatar: Option<AvatarView>,
}

/// One block as its view template sees it.
pub(super) struct BlockView {
    pub id: String,
    source: &'static str,
    view: &'static str,
    pub keep: bool,
    pub title: String,
    pub body: Body,
    /// Whether the outer element carries the block hooks; the board head of search results has none.
    hooked: bool,
}

impl BlockView {
    /// ` block block--<source> block--<view>`, appended to the outer element's classes; the dot of a source name
    /// becomes a hyphen (`block--site-stats`), so the class needs no escaping in a selector.
    pub fn hooks(&self) -> String {
        if self.hooked {
            format!(
                " block block--{} block--{}",
                self.source.replace('.', "-"),
                self.view
            )
        } else {
            String::new()
        }
    }

    /// ` data-block="<id>"`; ids are lowercase letters, digits and hyphens, so nothing needs escaping.
    pub fn attribute(&self) -> String {
        if self.hooked {
            format!(" data-block=\"{}\"", self.id)
        } else {
            String::new()
        }
    }

    /// A block's view drawn outside places, without block hooks: the board head of search results.
    pub fn bare(body: Body) -> Self {
        Self {
            id: String::new(),
            source: "",
            view: "",
            keep: false,
            title: String::new(),
            body,
            hooked: false,
        }
    }
}

pub(super) struct SiteOverview {
    pub total: usize,
    pub replies: usize,
    pub contributors: usize,
    pub members: Vec<(String, AvatarView)>,
}

pub(super) struct ThreadsData {
    pub items: Vec<records::ThreadRecord>,
    pub hot: bool,
    /// The hot window in days, for the empty note.
    pub days: i64,
}

pub(super) struct MemberItem {
    pub name: String,
    pub avatar: AvatarView,
    pub note: String,
    pub position: i64,
}

pub(super) struct MemberGroup {
    pub heading: Option<String>,
    pub items: Vec<MemberItem>,
}

pub(super) struct MembersData {
    pub groups: Vec<MemberGroup>,
}

pub(super) struct OutlineLink {
    pub label: String,
    pub href: String,
    /// The time of the page's first floor.
    pub at: records::Time,
}

pub(super) struct OutlineData {
    pub tid: i64,
    pub pages: Vec<OutlineLink>,
}

pub(super) struct LinksData {
    pub items: Vec<records::Link>,
}

pub(super) struct BoardsData {
    pub items: Vec<records::BoardRecord>,
}

impl BoardsData {
    /// The avatar of a board's latest thread's last poster, for the rows view.
    pub fn avatar(&self, board: &records::BoardRecord) -> Option<AvatarView> {
        board
            .last_post
            .as_ref()
            .map(|post| list_avatar(post.member.uid, &post.member.name))
    }
}

pub(super) struct NavLinksData {
    pub links: Vec<NavigationLink>,
}

pub(super) struct MarkdownData {
    pub html: String,
}

/// One destination of the nav-site block.
pub(super) struct SiteLink {
    pub label: String,
    pub href: String,
    /// The SVG elements of its icon, inside `<svg viewBox="0 0 24 24">`.
    pub icon: &'static str,
    pub current: bool,
    /// The new-thread entry, which opens without a boosted navigation.
    pub compose: bool,
    /// The forum directory, which `site.js` points at the board directory home where the site has one.
    pub directory: bool,
    /// An optional entry, hidden unless a skin shows it (docs/skins.md, "Optional elements"): the member's own posts
    /// and messages, and the staff's content management.
    pub optional: bool,
}

pub(super) struct NavSiteData {
    pub links: Vec<SiteLink>,
}

/// The site's name and description for the site-intro block: the words the page data block carries as `site`, this
/// domain's own name where it has one and the description filled with the language's default when it is empty.
pub(super) struct SiteIntroData {
    pub name: String,
    pub description: String,
    /// Twelve hex digits of the SHA-256 of the name and description, which the hero-dismiss module keeps when the
    /// reader closes this welcome (docs/skins.md, "Behavior modules"); other words give another key.
    pub key: String,
}

impl SiteIntroData {
    fn new(name: String, description: String) -> Self {
        use sha2::Digest;
        let digest = sha2::Sha256::digest(format!("{name}\n{description}").as_bytes());
        let key = digest[..6]
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        Self {
            name,
            description,
            key,
        }
    }
}

/// What a block shows.
pub(super) enum Body {
    MemberCard,
    RecentLocal,
    SiteOverview(SiteOverview),
    FriendLinks(FriendLinksCard),
    BoardHead(Box<BoardHead>),
    NavBoards(BoardsData),
    NavLinks(NavLinksData),
    Markdown(MarkdownData),
    SiteIntro(SiteIntroData),
    NavSite(NavSiteData),
    ThreadReply,
    Threads(ThreadsData),
    Boards(BoardsData),
    Members(MembersData),
    Stats(records::Stats),
    Links(LinksData),
    Outline(OutlineData),
}

macro_rules! view {
    ($name:ident, $path:literal) => {
        #[derive(Template)]
        #[template(path = $path)]
        struct $name<'p, 'a> {
            p: &'p PageMeta<'a>,
            block: &'p BlockView,
        }
    };
    ($name:ident, $path:literal, $data:ty) => {
        #[derive(Template)]
        #[template(path = $path)]
        struct $name<'p, 'a> {
            // Every view takes the page; some only read their data.
            #[allow(dead_code)]
            p: &'p PageMeta<'a>,
            block: &'p BlockView,
            data: &'p $data,
        }
    };
}

view!(MemberCardView, "blocks/member-card/card.html");
view!(RecentLocalView, "blocks/recent-local/list.html");
view!(
    SiteOverviewView,
    "blocks/site-overview/card.html",
    SiteOverview
);
view!(
    FriendLinksView,
    "blocks/friend-links/list.html",
    FriendLinksCard
);
view!(BoardHeadView, "blocks/board-head/head.html", BoardHead);
view!(NavBoardsView, "blocks/nav-boards/tree.html", BoardsData);
view!(NavLinksView, "blocks/nav-links/list.html", NavLinksData);
view!(NavSiteView, "blocks/nav-site/list.html", NavSiteData);
view!(ThreadReplyView, "blocks/thread-reply/button.html");
view!(MarkdownView, "blocks/markdown/prose.html", MarkdownData);
view!(SiteIntroView, "blocks/site-intro/head.html", SiteIntroData);
view!(
    ThreadsMiniList,
    "blocks/threads/mini-list.html",
    ThreadsData
);
view!(ThreadsList, "blocks/threads/list.html", ThreadsData);
view!(ThreadsCards, "blocks/threads/cards.html", ThreadsData);
view!(ThreadsTable, "blocks/threads/table.html", ThreadsData);
view!(BoardsTree, "blocks/boards/tree.html", BoardsData);
view!(BoardsGrid, "blocks/boards/grid.html", BoardsData);
view!(BoardsDirectory, "blocks/boards/directory.html", BoardsData);
view!(BoardsRows, "blocks/boards/rows.html", BoardsData);
view!(MembersAvatars, "blocks/members/avatars.html", MembersData);
view!(MembersList, "blocks/members/list.html", MembersData);
view!(MembersTable, "blocks/members/table.html", MembersData);
view!(
    StatsFigures,
    "blocks/site.stats/figures.html",
    records::Stats
);
view!(
    StatsCompact,
    "blocks/site.stats/compact.html",
    records::Stats
);
view!(LinksView, "blocks/site.links/links.html", LinksData);
view!(
    OutlineTimeline,
    "blocks/thread.outline/timeline.html",
    OutlineData
);
view!(
    OutlineProgress,
    "blocks/thread.outline/progress.html",
    OutlineData
);

/// The block rendered by its view. The member sources share `blocks/members/<view>.html`, which their own
/// `blocks/<source>/<view>.html` include.
pub(super) fn render(p: &PageMeta<'_>, block: &BlockView) -> askama::Result<String> {
    match (&block.body, block.view) {
        (Body::MemberCard, _) => MemberCardView { p, block }.render(),
        (Body::RecentLocal, _) => RecentLocalView { p, block }.render(),
        (Body::SiteOverview(data), _) => SiteOverviewView { p, block, data }.render(),
        (Body::FriendLinks(data), _) => FriendLinksView { p, block, data }.render(),
        (Body::BoardHead(data), _) => BoardHeadView {
            p,
            block,
            data: data.as_ref(),
        }
        .render(),
        (Body::NavBoards(data), _) => NavBoardsView { p, block, data }.render(),
        (Body::NavLinks(data), _) => NavLinksView { p, block, data }.render(),
        (Body::NavSite(data), _) => NavSiteView { p, block, data }.render(),
        (Body::ThreadReply, _) => ThreadReplyView { p, block }.render(),
        (Body::Markdown(data), _) => MarkdownView { p, block, data }.render(),
        (Body::SiteIntro(data), _) => SiteIntroView { p, block, data }.render(),
        (Body::Threads(data), "list") => ThreadsList { p, block, data }.render(),
        (Body::Threads(data), "cards") => ThreadsCards { p, block, data }.render(),
        (Body::Threads(data), "table") => ThreadsTable { p, block, data }.render(),
        (Body::Threads(data), _) => ThreadsMiniList { p, block, data }.render(),
        (Body::Boards(data), "grid") => BoardsGrid { p, block, data }.render(),
        (Body::Boards(data), "directory") => BoardsDirectory { p, block, data }.render(),
        (Body::Boards(data), "rows") => BoardsRows { p, block, data }.render(),
        (Body::Boards(data), _) => BoardsTree { p, block, data }.render(),
        (Body::Members(data), "list") => MembersList { p, block, data }.render(),
        (Body::Members(data), "table") => MembersTable { p, block, data }.render(),
        (Body::Members(data), _) => MembersAvatars { p, block, data }.render(),
        (Body::Stats(data), "compact") => StatsCompact { p, block, data }.render(),
        (Body::Stats(data), _) => StatsFigures { p, block, data }.render(),
        (Body::Links(data), _) => LinksView { p, block, data }.render(),
        (Body::Outline(data), "progress") => OutlineProgress { p, block, data }.render(),
        (Body::Outline(data), _) => OutlineTimeline { p, block, data }.render(),
    }
}

/// The rendered blocks of a page, by where they go. The side navigation is part of the frame and rendered by
/// [`side_nav`] on every page that shows it.
#[derive(Default)]
pub(super) struct Placed {
    pub aside: Vec<String>,
    pub head: Vec<String>,
    /// A thread page's foot, after its floors and reply box.
    pub foot: Vec<String>,
    pub footer: Vec<String>,
    /// The page head shows the board-head block, so the page writes no heading of its own.
    pub board_head: bool,
    /// The envelopes of the page's data-source blocks, for the page data block.
    pub data: Map<String, Value>,
    /// The board directory of a home page that opens with it.
    pub directory: Option<Directory>,
}

impl Placed {
    fn slot(&mut self, place: Place) -> &mut Vec<String> {
        match place {
            Place::HomeAside
            | Place::BoardAside
            | Place::ThreadAside
            | Place::SiteAside
            | Place::MemberAside => &mut self.aside,
            Place::HeadHome | Place::HeadBoard | Place::HeadThread => &mut self.head,
            Place::ThreadFoot => &mut self.foot,
            Place::Footer | Place::SideNav => &mut self.footer,
        }
    }
}

/// The blocks of `place` for this request: the administrator's draft while previewing it, then the domain's
/// document, the site's, the skin's manifest and the core default (`layout::resolve`).
pub(super) fn blocks_of(state: &AppState, place: Place) -> &[Block] {
    let frame = &state.frame;
    layout::resolve(
        place,
        frame.domain_places.as_ref(),
        frame.site_places.as_ref(),
        frame.skin.places.as_ref(),
    )
    .0
}

/// The board directory of the home page: the `boards` source with counts and latest threads; `None` when it fails,
/// which is logged (the thread list below it still shows). `Err` only when Redis is unavailable.
async fn directory(
    state: &AppState,
    filters: &Filters,
) -> Result<Option<Directory>, anyhow::Error> {
    let params = Params::Boards(crate::data::params::Boards {
        parent: crate::data::params::Parent::Top,
        counts: true,
        last_post: true,
    });
    match data_sources::fetch(state, filters, PageContext::default(), &params).await {
        Ok(records::Output {
            records: Records::Boards(items),
            ..
        }) => Ok(Some(Directory {
            items: items
                .into_iter()
                .map(|board| DirectoryItem {
                    avatar: board
                        .last_post
                        .as_ref()
                        .map(|post| list_avatar(post.member.uid, &post.member.name)),
                    board,
                })
                .collect(),
        })),
        Ok(_) => Ok(None),
        Err(FetchError::Internal(error))
            if error.downcast_ref::<crate::cache::Unavailable>().is_some() =>
        {
            Err(error)
        }
        Err(error) => {
            let error = match error {
                FetchError::Internal(error) => format!("{error:#}"),
                _ => "not found".into(),
            };
            tracing::error!(%error, "the home page's board directory failed to read; left out");
            Ok(None)
        }
    }
}

/// Whether this page shows the side navigation (docs/skins.md, "Side navigation"): the page's skin chooses
/// `frame.nav = "side"`, the page is not in the admin area (which keeps its own module menu), and `side.nav` has a
/// block this visitor sees. Otherwise the page keeps the top navigation.
pub(super) fn shows_side_nav(state: &AppState, skin: &crate::skins::Skin, path: &str) -> bool {
    let signed_in = state.viewer.session.is_some();
    skin.manifest.frame.nav == crate::skins::manifest::Nav::Side
        && !(path == "/manage" || path.starts_with("/manage/"))
        && side_blocks(&state.frame, skin)
            .iter()
            .any(|block| block.show.shows(signed_in) && !empty_nav_links(&state.frame, block))
}

/// A `nav-links` block while the header navigation is only the default list of top-level boards: that list is what
/// `nav-boards` shows, so the block shows nothing rather than the boards a second time (docs/skins.md, "Core
/// blocks"). A side column left with no other block falls back to the top navigation like an empty one.
fn empty_nav_links(frame: &super::frame::SiteFrame, block: &Block) -> bool {
    block.kind == Kind::Core(Core::NavLinks) && !frame.navigation_custom
}

/// The blocks of `side.nav` for `skin`: the draft or documents, then the skin's own layout.
fn side_blocks<'a>(
    frame: &'a super::frame::SiteFrame,
    skin: &'a crate::skins::Skin,
) -> &'a [Block] {
    layout::resolve(
        Place::SideNav,
        frame.domain_places.as_ref(),
        frame.site_places.as_ref(),
        skin.places.as_ref(),
    )
    .0
}

/// Whether the side navigation can stand as a rail (docs/skins.md, "Rail header"): it shows nav-site blocks and nothing
/// else, since no other block fits the rail's width. A layout that puts other blocks into `side.nav` keeps the
/// ordinary side column under the compact header.
pub(super) fn side_nav_fits_rail(p: &PageMeta<'_>) -> bool {
    let blocks = side_blocks(p.frame, &p.skin);
    !blocks.is_empty()
        && blocks
            .iter()
            .all(|block| block.kind == Kind::Core(Core::NavSite))
}

/// The destinations of the nav-site block (docs/skins.md, "Core blocks"): the new-thread entry, the thread list, its
/// newest threads and its featured threads, the forum directory and the leaderboard, each with its icon. The same for every visitor but for the new-thread
/// address, which follows the page's board like the drawer's.
fn site_links(p: &PageMeta<'_>) -> NavSiteData {
    use crate::urls::Sort;
    let glyph = |name: &str| crate::organization::glyphs::find(name).map_or("", |glyph| glyph.body);
    NavSiteData {
        links: vec![
            SiteLink {
                label: p.t.frame_new_thread().to_owned(),
                href: p.post_href(),
                icon: r#"<path d="M4 20h4L19 9l-4-4L4 16v4Z"/><path d="m13.5 6.5 4 4"/>"#,
                current: false,
                compose: true,
                directory: false,
                optional: false,
            },
            SiteLink {
                label: p.t.frame_all_threads().to_owned(),
                href: "/".to_owned(),
                icon: glyph("home"),
                current: p.is_home_list()
                    && !matches!(p.list_sort, Some(Sort::Created | Sort::Featured)),
                compose: false,
                directory: false,
                optional: false,
            },
            SiteLink {
                label: Sort::Created.label().to_owned(),
                href: format!("/?sort={}", Sort::Created.value()),
                icon: r#"<circle cx="12" cy="12" r="8"/><path d="M12 8v4l2.5 2.5"/>"#,
                current: p.list_sort == Some(Sort::Created),
                compose: false,
                directory: false,
                optional: false,
            },
            SiteLink {
                label: Sort::Featured.label().to_owned(),
                href: format!("/?sort={}", Sort::Featured.value()),
                icon: glyph("star"),
                current: p.list_sort == Some(Sort::Featured),
                compose: false,
                directory: false,
                optional: false,
            },
            SiteLink {
                label: p.directory.label.clone(),
                href: p.directory.href.clone(),
                icon: r#"<rect x="4" y="4" width="7" height="7" rx="1.5"/><rect x="13" y="4" width="7" height="7" rx="1.5"/><rect x="4" y="13" width="7" height="7" rx="1.5"/><rect x="13" y="13" width="7" height="7" rx="1.5"/>"#,
                current: p.directory.active,
                compose: false,
                directory: true,
                optional: false,
            },
            SiteLink {
                label: p.t.frame_footer_ranks().to_owned(),
                href: "/ranks".to_owned(),
                icon: glyph("trophy"),
                current: p.ranks_active,
                compose: false,
                directory: false,
                optional: false,
            },
        ]
        .into_iter()
        .chain(member_links(p))
        .collect(),
    }
}

/// The optional entries of the nav-site block (docs/skins.md, "Optional elements"), as Discourse's sidebar lists "My
/// posts" and "My messages" for members and "Admin" for staff: a signed-in member's threads and messages, and content
/// management for staff.
fn member_links(p: &PageMeta<'_>) -> Vec<SiteLink> {
    if !p.authenticated {
        return vec![];
    }
    let link = |label: &str, href: &str, icon: &'static str| SiteLink {
        label: label.to_owned(),
        href: href.to_owned(),
        icon,
        current: false,
        compose: false,
        directory: false,
        optional: true,
    };
    let mut links = vec![
        link(
            p.t.frame_my_posts(),
            "/my/threads",
            r#"<path d="M7 4h7l4 4v12H7Z"/><path d="M14 4v4h4"/><path d="M10 12h5M10 16h5"/>"#,
        ),
        link(
            p.t.home_card_messages(),
            "/my/messages",
            r#"<rect x="3.5" y="5.5" width="17" height="13" rx="2"/><path d="m4 7 8 6 8-6"/>"#,
        ),
    ];
    if p.is_staff {
        links.push(link(
            p.t.frame_manage(),
            "/manage",
            r#"<path d="M12 3 5 6v5c0 4.5 3 8.3 7 10 4-1.7 7-5.5 7-10V6l-7-3Z"/>"#,
        ));
    }
    links
}

/// The side navigation's blocks, rendered (docs/skins.md, "Side navigation"). They take no data beyond the page
/// frame (the visitor's boards, the header navigation, Markdown), so every page can show them; a block that fails to
/// render is skipped and logged. Recorded for the debug panel like a page's places.
pub(super) fn side_nav(p: &PageMeta<'_>) -> Vec<String> {
    let t = p.t;
    let profile = crate::debug::trace::current();
    let mut rendered = Vec::new();
    for block in side_blocks(p.frame, &p.skin) {
        let started = Instant::now();
        let body = if !block.show.shows(p.authenticated) {
            Err(LayoutSkip::Audience)
        } else if empty_nav_links(p.frame, block) {
            Err(LayoutSkip::Empty)
        } else {
            match block.kind {
                Kind::Core(Core::NavBoards) => Ok(Body::NavBoards(BoardsData {
                    items: data_sources::nav_boards(p.frame),
                })),
                Kind::Core(Core::NavLinks) => Ok(Body::NavLinks(NavLinksData {
                    links: p.navigation.clone(),
                })),
                Kind::Core(Core::NavSite) => Ok(Body::NavSite(site_links(p))),
                Kind::Core(Core::Markdown) => Ok(Body::Markdown(MarkdownData {
                    html: crate::markdown::render(
                        block.body.as_ref().map_or("", |body| body.get(t.tag())),
                        &std::collections::BTreeMap::new(),
                        None,
                    ),
                })),
                // side.nav takes nothing else (`Place::accepts`).
                _ => Err(LayoutSkip::Failed),
            }
        };
        let outcome = body.and_then(|body| {
            let view = BlockView {
                id: block.id.clone(),
                source: block.kind.name(),
                view: block.view,
                keep: block.keep_on_phone,
                title: block
                    .title
                    .as_ref()
                    .map(|title| title.text(t))
                    .unwrap_or_default(),
                body,
                hooked: true,
            };
            render(p, &view).map_err(|error| {
                tracing::error!(block = %block.id, %error, "a block failed to render; skipped");
                LayoutSkip::Failed
            })
        });
        let skipped = match outcome {
            Ok(html) => {
                rendered.push(html);
                None
            }
            Err(skip) => Some(skip),
        };
        if let Some(profile) = &profile {
            profile.record_layout(
                Place::SideNav.name(),
                &block.id,
                block.kind.name(),
                started.elapsed(),
                skipped,
            );
        }
    }
    rendered
}

/// Why a block shows nothing.
enum Skip {
    Kind(LayoutSkip),
    Unavailable(anyhow::Error),
}

/// Reads and renders the page's blocks; `Err` only when Redis is unavailable (the page answers 503).
pub(super) async fn place(
    state: &AppState,
    p: &PageMeta<'_>,
    mut page: Page<'_>,
) -> Result<Placed, anyhow::Error> {
    let signed_in = state.viewer.session.is_some();
    let sources = page
        .kind
        .places()
        .iter()
        .copied()
        .filter(|place| *place != Place::SideNav)
        .flat_map(|place| blocks_of(state, place))
        .any(|block| matches!(block.kind, Kind::Source(_) | Kind::Core(Core::NavBoards)))
        || page.directory;
    let blocked = match (page.blocked.take(), &state.viewer.session) {
        (Some(blocked), _) => blocked,
        (None, Some(session)) if sources => {
            crate::content::blocked_authors(&state.db, session.member.uid).await?
        }
        (None, _) => Vec::new(),
    };
    let filters = Filters::with_blocked(state, blocked);
    let profile = crate::debug::trace::current();
    let mut placed = Placed::default();
    if page.directory {
        placed.directory = directory(state, &filters).await?;
    }
    let mut shown = 0;
    for &place in page.kind.places() {
        // The side navigation belongs to the frame ([`side_nav`]).
        if place == Place::SideNav {
            continue;
        }
        for block in blocks_of(state, place) {
            let started = Instant::now();
            let outcome = if !block.show.shows(signed_in) {
                Err(Skip::Kind(LayoutSkip::Audience))
            } else if shown >= MAX_BLOCKS_PER_PAGE {
                Err(Skip::Kind(LayoutSkip::Budget))
            } else {
                read(state, &filters, &mut page, place, block).await
            };
            let outcome = outcome.and_then(|(view, envelope)| {
                render(p, &view).map(|html| (html, envelope)).map_err(|error| {
                    tracing::error!(block = %block.id, %error, "a block failed to render; skipped");
                    Skip::Kind(LayoutSkip::Failed)
                })
            });
            let skipped = match outcome {
                Ok((html, envelope)) => {
                    shown += 1;
                    if block.kind == Kind::Core(Core::BoardHead) {
                        placed.board_head = true;
                    }
                    placed.slot(place).push(html);
                    if let Some(envelope) = envelope {
                        placed.data.insert(block.id.clone(), envelope);
                    }
                    None
                }
                Err(Skip::Unavailable(error)) => return Err(error),
                Err(Skip::Kind(kind)) => Some(kind),
            };
            if let Some(profile) = &profile {
                profile.record_layout(
                    place.name(),
                    &block.id,
                    block.kind.name(),
                    started.elapsed(),
                    skipped,
                );
            }
        }
    }
    Ok(placed)
}

/// The view of one block and, for a data source, its envelope.
async fn read(
    state: &AppState,
    filters: &Filters,
    page: &mut Page<'_>,
    place: Place,
    block: &Block,
) -> Result<(BlockView, Option<Value>), Skip> {
    let t = crate::i18n::current();
    let view = |body| BlockView {
        id: block.id.clone(),
        source: block.kind.name(),
        view: block.view,
        keep: block.keep_on_phone,
        title: block
            .title
            .as_ref()
            .map(|title| title.text(t))
            .unwrap_or_default(),
        body,
        hooked: true,
    };
    let failed = |error: anyhow::Error| {
        if error.downcast_ref::<crate::cache::Unavailable>().is_some() {
            return Skip::Unavailable(error);
        }
        tracing::error!(block = %block.id, error = %format!("{error:#}"), "a block failed to read; skipped");
        Skip::Kind(LayoutSkip::Failed)
    };
    let body = match block.kind {
        Kind::Core(Core::MemberCard) => Body::MemberCard,
        Kind::Core(Core::RecentLocal) => Body::RecentLocal,
        Kind::Core(Core::SiteOverview) => {
            Body::SiteOverview(site_overview(state, page).await.map_err(failed)?)
        }
        Kind::Core(Core::FriendLinks) => {
            if !page.friend_links {
                return Err(Skip::Kind(LayoutSkip::Empty));
            }
            let links = state
                .global
                .home_links(&state.db, state.cache_ttl())
                .await
                .map_err(failed)?;
            Body::FriendLinks(FriendLinksCard {
                // The cache stores up to the hard limit; the page takes `settings.links.home_count` of them.
                links: links
                    .iter()
                    .take(usize::try_from(state.frame.settings.links.home_count).unwrap_or(0))
                    .cloned()
                    .collect(),
                applications_open: state.frame.settings.links.applications,
            })
        }
        Kind::Core(Core::BoardHead) => match page.board_head.take() {
            Some(head) => Body::BoardHead(Box::new(head)),
            None => return Err(Skip::Kind(LayoutSkip::Empty)),
        },
        Kind::Core(Core::NavBoards) => {
            let params = Params::Boards(crate::data::params::Boards {
                parent: crate::data::params::Parent::Top,
                counts: false,
                last_post: false,
            });
            match data_sources::fetch(state, filters, PageContext::default(), &params).await {
                Ok(records::Output {
                    records: Records::Boards(items),
                    ..
                }) => Body::NavBoards(BoardsData { items }),
                Ok(_) => return Err(Skip::Kind(LayoutSkip::Empty)),
                Err(error) => return Err(fetch_skip(block, error)),
            }
        }
        Kind::Core(Core::NavLinks) => {
            if empty_nav_links(&state.frame, block) {
                return Err(Skip::Kind(LayoutSkip::Empty));
            }
            Body::NavLinks(NavLinksData {
                links: super::highlighted(
                    state,
                    page.board.map_or("", |board| board.slug.as_str()),
                ),
            })
        }
        Kind::Core(Core::Markdown) => {
            let source = block.body.as_ref().map_or("", |body| body.get(t.tag()));
            Body::Markdown(MarkdownData {
                html: crate::markdown::render(source, &std::collections::BTreeMap::new(), None),
            })
        }
        Kind::Core(Core::SiteIntro) => {
            let settings = &state.frame.settings;
            let data = SiteIntroData::new(
                crate::site::site_name(settings),
                settings.site.description.clone(),
            );
            // The reader closed this welcome under a skin with the hero-dismiss module (docs/skins.md, "Behavior
            // modules").
            if state.viewer.hero_dismissed == data.key
                && state
                    .frame
                    .skin
                    .manifest
                    .behaviors
                    .enabled
                    .iter()
                    .any(|name| name == "hero-dismiss")
            {
                return Err(Skip::Kind(LayoutSkip::Empty));
            }
            Body::SiteIntro(data)
        }
        // Side navigation only (`Place::accepts`), which `side_nav` renders.
        Kind::Core(Core::NavSite) => return Err(Skip::Kind(LayoutSkip::Failed)),
        // Every thread page has the reply box the button goes to: the editor, or the notice in its place.
        Kind::Core(Core::ThreadReply) => Body::ThreadReply,
        Kind::Source(source) => {
            let Some(params) = block.params.and_then(|params| {
                data_sources::resolve(
                    params,
                    data_sources::PageContext {
                        board: page.board,
                        thread: page.thread,
                    },
                )
            }) else {
                return Err(Skip::Kind(LayoutSkip::Empty));
            };
            let mut output = data_sources::fetch(
                state,
                filters,
                PageContext {
                    board: page.board,
                    thread: page.thread,
                },
                &params,
            )
            .await
            .map_err(|error| fetch_skip(block, error))?;
            // A thread's foot suggests other threads: the page's own is left out.
            if place == Place::ThreadFoot
                && let (Some(thread), Records::Threads(items)) = (page.thread, &mut output.records)
            {
                items.retain(|item| u64::try_from(item.tid).ok() != Some(thread.id));
            }
            // The rows view shows nothing rather than an empty panel (a board without child boards).
            if block.view == "rows"
                && matches!(&output.records, Records::Boards(items) if items.is_empty())
            {
                return Err(Skip::Kind(LayoutSkip::Empty));
            }
            let envelope = (!source.personal())
                .then(|| records::envelope(source, params.json(), &output, crate::identity::now()));
            return Ok((view(source_body(state, &params, output)), envelope));
        }
    };
    Ok((view(body), None))
}

fn fetch_skip(block: &Block, error: FetchError) -> Skip {
    match error {
        FetchError::Internal(error)
            if error.downcast_ref::<crate::cache::Unavailable>().is_some() =>
        {
            Skip::Unavailable(error)
        }
        FetchError::Internal(error) => {
            tracing::error!(block = %block.id, error = %format!("{error:#}"), "a block failed to read; skipped");
            Skip::Kind(LayoutSkip::Failed)
        }
        FetchError::NotFound | FetchError::Unauthorized => {
            tracing::error!(block = %block.id, "a block's board, thread or group no longer exists or cannot be read; skipped");
            Skip::Kind(LayoutSkip::Failed)
        }
    }
}

async fn site_overview(state: &AppState, page: &Page<'_>) -> anyhow::Result<SiteOverview> {
    let now = crate::identity::now();
    let statistics = crate::content::layered_statistics_in(
        &state.db,
        &state.global,
        &state.timed_cache(),
        (now, state.frame.settings.time.offset_minutes),
        &state.frame.statistics_fids(),
    )
    .await?;
    let members = crate::content::home::layered_recent_members(
        &state.db,
        &state.global,
        &state.timed_cache(),
        state
            .viewer
            .session
            .as_ref()
            .map(|session| session.member.uid),
        (now, state.frame.settings.display.recent_members),
        page.list_revision,
    )
    .await?;
    Ok(SiteOverview {
        total: statistics.total,
        replies: statistics.replies,
        contributors: statistics.contributors,
        // Avatar by uid: the anonymous copy goes through the cache, changing an avatar does not bump the site-wide
        // version, and an address with an aid would go stale.
        members: members
            .into_iter()
            .map(|member| {
                let avatar = list_avatar(Some(member.uid), &member.username);
                (member.username, avatar)
            })
            .collect(),
    })
}

fn member_item(member: &records::MemberRef, note: String, position: i64) -> MemberItem {
    MemberItem {
        name: member.name.clone(),
        avatar: list_avatar(member.uid, &member.name),
        note,
        position,
    }
}

/// A data source's records as its views take them.
fn source_body(state: &AppState, params: &Params, output: records::Output) -> Body {
    let one = |items: Vec<MemberItem>| {
        Body::Members(MembersData {
            groups: vec![MemberGroup {
                heading: None,
                items,
            }],
        })
    };
    match output.records {
        Records::Threads(items) => {
            let (hot, days) = match params {
                Params::Threads(threads) if threads.sort == Sort::Hot => (
                    true,
                    match threads.days {
                        Some(Days::Days(days)) => days,
                        _ => state.frame.settings.display.hot_days,
                    },
                ),
                _ => (false, 0),
            };
            Body::Threads(ThreadsData { items, hot, days })
        }
        Records::Boards(items) => Body::Boards(BoardsData { items }),
        Records::Recent(items) => one(items
            .iter()
            .map(|item| member_item(&item.member, item.joined.text.clone(), 0))
            .collect()),
        Records::Ranked(items) => one(items
            .iter()
            .map(|item| member_item(&item.member, item.score.to_string(), item.position))
            .collect()),
        Records::Honors(groups) => Body::Members(MembersData {
            groups: groups
                .iter()
                .map(|group| MemberGroup {
                    heading: Some(group.honor.name.clone()),
                    items: group
                        .members
                        .iter()
                        .map(|member| member_item(member, String::new(), 0))
                        .collect(),
                })
                .collect(),
        }),
        Records::Verified(groups) => Body::Members(MembersData {
            groups: groups
                .iter()
                .map(|group| MemberGroup {
                    heading: Some(group.name.clone()),
                    items: group
                        .members
                        .iter()
                        .map(|member| {
                            let host = member
                                .site
                                .as_ref()
                                .map(|site| site.host.clone())
                                .unwrap_or_default();
                            member_item(&member.member, host, 0)
                        })
                        .collect(),
                })
                .collect(),
        }),
        Records::Moderators(items) => one(items
            .iter()
            .map(|item| {
                let note = if item.role == "trainee" {
                    crate::i18n::current().block_moderator_trainee().to_owned()
                } else {
                    String::new()
                };
                member_item(&item.member, note, 0)
            })
            .collect()),
        Records::Stats(mut items) => Body::Stats(items.pop().unwrap_or(records::Stats {
            threads: None,
            replies: None,
            contributors: None,
            today: None,
        })),
        Records::Links(items) => Body::Links(LinksData { items }),
        Records::Outline(mut items) => {
            let outline = items.pop();
            let t = crate::i18n::current();
            let tid = outline.as_ref().map_or(0, |outline| outline.tid);
            let href = |page: i64, position: Option<i64>| {
                let path = crate::urls::thread(
                    u64::try_from(tid).unwrap_or(0),
                    usize::try_from(page).unwrap_or(1).max(1),
                    true,
                );
                crate::site::href(match position {
                    Some(position) => format!("{path}#floor-{position}"),
                    None => path,
                })
            };
            Body::Outline(OutlineData {
                tid,
                pages: outline
                    .iter()
                    .flat_map(|outline| &outline.page_marks)
                    .map(|mark| OutlineLink {
                        label: t.block_outline_page(mark.page, mark.from, mark.to),
                        href: href(mark.page, None),
                        at: mark.first_at.clone(),
                    })
                    .collect(),
            })
        }
        // The personal sources have no views, so layouts refuse them; nothing to show.
        Records::Card(_) | Records::Counts(_) | Records::Checkin(_) => {
            Body::Links(LinksData { items: Vec::new() })
        }
    }
}

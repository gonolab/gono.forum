//! The built-in Ledger skin (docs/skins.md, "Built-in skins") through the real application: chosen for the site, its
//! frame, layout and behavior modules reach the pages, every one of its blocks renders, its palettes are choices of
//! their own, and its name comes from the translation files.
#[path = "support/site.rs"]
mod site;

use axum::http::StatusCode;
use gono_forum_web::test_support;
use serde_json::json;
use site::Site;

/// Ledger's behavior modules, in the order of its manifest.
const MODULES: [&str; 24] = [
    "timeline",
    "progress",
    "header-title",
    "docked-composer",
    "side-nav-toggle",
    "post-tools-menu",
    "infinite-scroll",
    "search-suggest",
    "account-notifications",
    "share",
    "like-count",
    "side-sections",
    "quote-selection",
    "shortcuts",
    "new-threads",
    "floor-position",
    "inline-replies",
    "user-card",
    "short-dates",
    "post-menu",
    "head-menus",
    "code-copy",
    "image-viewer",
    "last-visit",
];

/// Makes Ledger the site's skin, with `palette` or its default one.
async fn use_ledger(site: &Site, palette: Option<&str>) {
    let mut body = json!({"v": 1, "skin": "ledger"});
    if let Some(palette) = palette {
        body["palette"] = json!(palette);
    }
    test_support::set_setting(site.db(), "settings.layout.body", &body.to_string())
        .await
        .unwrap();
    site.services.global.refresh_all().await.unwrap();
}

/// The page's `<html>` start tag.
fn html_tag(html: &str) -> &str {
    let start = html.find("<html").expect("an html element");
    &html[start..start + html[start..].find('>').unwrap() + 1]
}

/// The part of the page from `open` to the next `close`.
fn part<'a>(html: &'a str, open: &str, close: &str) -> &'a str {
    let start = html
        .find(open)
        .unwrap_or_else(|| panic!("no {open}: {html}"));
    &html[start..start + html[start..].find(close).unwrap()]
}

fn has_blocks(html: &str, ids: &[&str]) {
    for id in ids {
        assert!(
            html.contains(&format!("data-block=\"{id}\"")),
            "{id} is missing: {html}"
        );
    }
}

fn has_no_blocks(html: &str) {
    assert!(!html.contains("data-block=\""), "{html}");
}

#[tokio::test]
async fn ledger_brings_its_frame_layout_and_behavior_modules() {
    let site = Site::new(true).await;
    use_ledger(&site, None).await;

    let home = site.get("/", None).await;
    assert_eq!(home.status, StatusCode::OK);
    let tag = html_tag(&home.body);
    assert!(
        tag.contains("data-skin=\"ledger\" data-skin-source=\"builtin\" data-palette=\"blue\""),
        "{tag}"
    );
    assert!(
        tag.contains("data-nav=\"side\" data-header-boards=\"false\" data-header=\"compact\""),
        "{tag}"
    );
    assert!(tag.contains("data-avatar-shape=\"circle\""), "{tag}");
    // The side column with the site's own destinations and the board tree; the header leaves its boards out. Without
    // a navigation document the header's entries are the same boards, so they are not listed a second time.
    let side = part(
        &home.body,
        "<div class=\"side-nav\" data-side-nav>",
        "<main ",
    );
    has_blocks(side, &["side-site", "side-boards"]);
    assert!(
        side.find("data-block=\"side-site\"").unwrap()
            < side.find("data-block=\"side-boards\"").unwrap(),
        "{side}"
    );
    // The board tree can be folded (side-sections): its tree has an id the toggle controls, and nothing is folded
    // without the module's cookie.
    assert!(
        side.contains("<ul class=\"block-boards__tree\" id=\"block-side-boards-tree\">"),
        "{side}"
    );
    assert!(!side.contains("data-folded"), "{side}");
    assert!(
        home.body
            .contains("<meta name=\"gonof-side-cookie\" content=\"")
    );
    assert!(!side.contains("data-block=\"side-links\""), "{side}");
    // The tree's optional parts: all threads (the page here), the heading that names the navigation, the directory.
    assert!(
        side.contains("aria-labelledby=\"block-side-boards-title\">"),
        "{side}"
    );
    assert!(
        side.contains("<a class=\"block-nav__home\" href=\"/\" data-optional aria-current=\"page\">All threads</a>"),
        "{side}"
    );
    assert!(
        side.contains("<h2 class=\"block-nav__title\" id=\"block-side-boards-title\" data-optional>Forums</h2>"),
        "{side}"
    );
    assert!(
        side.contains("<a class=\"block-nav__all\" href=\"/forums\" data-optional>All forums</a>"),
        "{side}"
    );
    assert_eq!(side.matches("href=\"/showcase\"").count(), 1, "{side}");
    assert!(!home.body.contains("class=\"masthead__boards"));
    // The compact header: no search box in the row, a search button with its panel last among the tools, and
    // sign-up before log-in.
    let header = part(&home.body, "<header class=\"masthead\">", "</header>");
    let tools = &header[header.find("<div class=\"masthead__tools\">").unwrap()..];
    assert_eq!(
        header.matches("<form class=\"masthead__search\"").count(),
        1,
        "{header}"
    );
    let register = tools.find("masthead__action--register").expect("sign-up");
    let login = tools.find("href=\"/login\"").expect("log-in");
    let find = tools
        .find("<details class=\"masthead__find\">")
        .expect("the search button");
    assert!(register < login && login < find, "{tools}");
    assert!(
        tools[find..]
            .contains("<div class=\"masthead__find-panel\">\n    <form class=\"masthead__search\""),
        "{tools}"
    );
    // The lists have no aside: the place is empty, and the stylesheet folds an aside without blocks away.
    has_no_blocks(part(
        &home.body,
        "<aside class=\"layout__aside\"",
        "</aside>",
    ));
    // The thread list opens the home page; the board directory stays a choice of the layout.
    assert!(!home.body.contains("data-board-directory"));

    let board = site.get("/showcase", None).await;
    assert_eq!(board.status, StatusCode::OK);
    has_no_blocks(part(
        &board.body,
        "<aside class=\"layout__aside\"",
        "</aside>",
    ));
    // Away from the home page the link to all threads is not current.
    assert!(
        board
            .body
            .contains("<a class=\"block-nav__home\" href=\"/\" data-optional>All threads</a>")
    );
    // The board head stays in the main column (no banner).
    assert!(board.body.contains("<div class=\"page-head\">"));
    assert!(!board.body.contains("page-hero"));

    let thread = site.get("/thread-103", None).await;
    assert_eq!(thread.status, StatusCode::OK);
    assert!(
        html_tag(&thread.body).contains(&format!(" data-behaviors=\"{}\"", MODULES.join(" "))),
        "{}",
        html_tag(&thread.body)
    );
    // Thread pages show only the timeline beside the posts, and the related threads after them.
    let aside = part(&thread.body, "<aside class=\"layout__aside\"", "</aside>");
    has_blocks(aside, &["outline"]);
    assert_eq!(aside.matches("data-block=\"").count(), 1, "{aside}");
    let foot = part(&thread.body, "<div class=\"thread-foot\">", "</section>");
    has_blocks(foot, &["related"]);
    assert!(foot.contains("block--threads block--table"), "{foot}");
    assert!(
        aside.contains("block--thread-outline block--timeline"),
        "{aside}"
    );
    for name in MODULES {
        assert!(
            thread
                .body
                .contains(&format!("/static/js/behaviors/{name}.js?v=")),
            "{name}"
        );
    }

    // The stylesheet: the four palettes and the skin's own rules, in the skin layer.
    let start = home
        .body
        .find("/skin/ledger.css?v=")
        .expect("the skin's stylesheet");
    let href = &home.body[start..start + home.body[start..].find('"').unwrap()];
    let css = site.get(href, None).await;
    assert_eq!(css.status, StatusCode::OK);
    for palette in ["blue", "teal", "indigo", "contrast"] {
        assert!(
            css.body
                .contains(&format!(":root[data-palette=\"{palette}\"]")),
            "{palette}"
        );
    }
    assert!(css.body.contains(".rows--topics > .rows__item {"));
    assert!(
        css.body
            .contains(".layout:not(:has(> .layout__aside > *)) {")
    );
    site.services.cleanup().await.unwrap();
}

#[tokio::test]
async fn ledger_lists_the_navigation_document_under_the_board_tree() {
    let site = Site::new(true).await;
    use_ledger(&site, None).await;
    let showcase = site.fid("showcase").await;
    test_support::set_setting(
        site.db(),
        "settings.navigation.body",
        &format!("Projects | forum:{showcase}\nRules | /rules"),
    )
    .await
    .unwrap();
    site.services.global.refresh_all().await.unwrap();
    let board = site.get("/showcase", None).await;
    assert_eq!(board.status, StatusCode::OK);
    let side = part(
        &board.body,
        "<div class=\"side-nav\" data-side-nav>",
        "<main ",
    );
    has_blocks(side, &["side-boards", "side-links"]);
    let links = part(side, "data-block=\"side-links\"", "</nav>");
    assert!(
        links.contains("href=\"/showcase\" aria-current=\"page\">Projects</a>"),
        "{links}"
    );
    assert!(links.contains("href=\"/rules\">Rules</a>"), "{links}");
    site.services.cleanup().await.unwrap();
}

#[tokio::test]
async fn ledger_palettes_are_choices_of_their_own() {
    let site = Site::new(true).await;
    use_ledger(&site, Some("contrast")).await;
    assert!(html_tag(&site.get("/", None).await.body).contains("data-palette=\"contrast\""));
    // A palette the skin does not have falls back to its default.
    use_ledger(&site, Some("night")).await;
    assert!(html_tag(&site.get("/", None).await.body).contains("data-palette=\"blue\""));

    // The admin area keeps the top navigation with the header's boards, so it keeps the standard header too.
    let manage = site.get("/manage", Some(&site.admin)).await;
    assert_eq!(manage.status, StatusCode::OK);
    let tag = html_tag(&manage.body);
    assert!(
        tag.contains("data-skin=\"ledger\"") && tag.contains("data-nav=\"top\""),
        "{tag}"
    );
    assert!(!tag.contains("data-header=") && !manage.body.contains("masthead__find"));
    let page = site.get("/manage/skins", Some(&site.admin)).await;
    assert_eq!(page.status, StatusCode::OK);
    for palette in ["blue", "teal", "indigo", "contrast"] {
        assert!(
            page.body
                .contains(&format!("<option value=\"ledger:{palette}\"")),
            "{palette}"
        );
    }
    site.services.cleanup().await.unwrap();
}

#[tokio::test]
async fn ledger_is_named_in_the_page_language() {
    let site = Site::new(true).await;
    test_support::set_setting(site.db(), "settings.site.language", "zh-CN")
        .await
        .unwrap();
    site.services.global.clear_local();
    let zh = gono_forum_web::i18n::Lang::parse("zh-CN").unwrap();
    let page = site.get("/manage/skins", Some(&site.admin)).await;
    assert_eq!(page.status, StatusCode::OK);
    assert!(page.body.contains(&format!(
        "<option value=\"ledger:blue\">{} · blue</option>",
        zh.skin_builtin_ledger_name()
    )));
    assert!(page.body.contains(&format!(
        "<tr data-skin-row=\"ledger\" data-skin-usable=\"true\"><th scope=\"row\"><span translate=\"no\">{}</span>",
        zh.skin_builtin_ledger_name()
    )));
    site.services.cleanup().await.unwrap();
}

/// Ledger's thread summary names the likes, the members who posted and the most active of them
/// (`frame.thread_participants`), and its thread foot lists the board's other latest threads.
#[tokio::test]
async fn ledger_names_the_participants_and_related_threads() {
    let site = Site::new(true).await;
    // The default skin has neither: its summary stops at the views, and its thread pages have no foot.
    let plain = site.get("/thread-103", None).await;
    assert_eq!(plain.status, StatusCode::OK);
    assert!(!plain.body.contains("thread-summary__likes"));
    assert!(!plain.body.contains("thread-summary__people"));
    assert!(!plain.body.contains("<div class=\"thread-foot\">"));

    use_ledger(&site, None).await;
    let likes = site
        .scalar("SELECT COALESCE(CAST(SUM(reactions) AS SIGNED),0) FROM gonof_forum_post WHERE tid=103 AND invisible=0 AND deleted_at=0 AND erased_at=0 AND root_invisible=0")
        .await;
    let posters = site
        .scalar("SELECT posters FROM gonof_forum_thread WHERE tid=103")
        .await;
    let top = site
        .text("SELECT m.username FROM gonof_forum_thread_poster c JOIN gonof_common_member m ON m.uid=c.uid WHERE c.tid=103 AND c.posts>0 AND m.account_state<>'deleted' ORDER BY c.posts DESC, c.uid LIMIT 1")
        .await;
    let thread = site.get("/thread-103", None).await;
    assert_eq!(thread.status, StatusCode::OK);
    let summary = part(
        &thread.body,
        "<div class=\"thread-summary\" data-optional>",
        "</article>",
    );
    assert!(
        summary.contains(&format!(
            "<div class=\"thread-summary__item thread-summary__likes\"><span class=\"stat\"><span class=\"stat__value\">{likes}</span>"
        )),
        "{summary}"
    );
    assert!(
        summary.contains(&format!(
            "<div class=\"thread-summary__item thread-summary__posters\" id=\"thread-summary-posters\"><span class=\"stat\"><span class=\"stat__value\">{posters}</span>"
        )),
        "{summary}"
    );
    let people = part(
        summary,
        "<ul class=\"thread-summary__item thread-summary__people\" aria-label=\"Most active members\">",
        "</ul>",
    );
    let shown = people.matches("<li>").count();
    assert!((1..=5).contains(&shown), "{people}");
    assert!(
        people[..people.find("</li>").unwrap()].contains(&format!("title=\"{top}\"")),
        "the most active member comes first: {people}"
    );
    // A member who blocked the most active one does not see them there.
    let top_uid = site
        .scalar(&format!(
            "SELECT uid FROM gonof_common_member WHERE username='{top}'"
        ))
        .await;
    let viewer = site
        .scalar("SELECT uid FROM gonof_common_member WHERE username='tester-3'")
        .await;
    if viewer != top_uid {
        site.execute(&format!(
            "INSERT INTO gonof_home_member_block (uid, blocked_uid, dateline) VALUES ({viewer}, {top_uid}, 1)"
        ))
        .await;
        let member = site.get("/thread-103", Some(&site.member)).await;
        let summary = part(
            &member.body,
            "<div class=\"thread-summary\" data-optional>",
            "</article>",
        );
        assert!(!summary.contains(&format!("title=\"{top}\"")), "{summary}");
    }

    // The foot: the thread's board's latest threads as a table, without the thread itself.
    let foot = part(&thread.body, "<div class=\"thread-foot\">", "</section>");
    has_blocks(foot, &["related"]);
    assert!(
        foot.contains("<h2 class=\"panel__title\">Related threads</h2>"),
        "{foot}"
    );
    assert!(
        foot.contains("<table class=\"block-table__table\">"),
        "{foot}"
    );
    assert!(
        foot.contains("<th class=\"block-table__topic\" scope=\"row\">"),
        "{foot}"
    );
    assert!(!foot.contains("href=\"/thread-103"), "{foot}");
    let fid = site
        .scalar("SELECT fid FROM gonof_forum_thread WHERE tid=103")
        .await;
    assert!(
        foot.contains(&format!("<tr data-board=\"{fid}\">")),
        "{foot}"
    );
    site.services.cleanup().await.unwrap();
}

/// The side-sections module's cookie folds Ledger's board tree before the page reaches the browser; ids that are not
/// block ids are ignored, and a skin without the module ignores the cookie.
#[tokio::test]
async fn ledger_opens_the_side_sections_the_reader_folded() {
    let site = Site::new(true).await;
    use_ledger(&site, None).await;
    let home = site.get("/", None).await;
    let open = "<meta name=\"gonof-side-cookie\" content=\"";
    let at = home.body.find(open).expect("the cookie's name") + open.len();
    let name = home.body[at..at + home.body[at..].find('"').unwrap()].to_owned();
    assert!(name.starts_with("gonof_side"), "{name}");

    let folded = site
        .get_with("/", None, &[("cookie", &format!("{name}=Bad.side-boards"))])
        .await;
    let side = part(
        &folded.body,
        "<div class=\"side-nav\" data-side-nav>",
        "<main ",
    );
    assert!(
        side.contains("aria-labelledby=\"block-side-boards-title\" data-folded>"),
        "{side}"
    );
    assert!(
        side.contains("<ul class=\"block-boards__tree\" id=\"block-side-boards-tree\" hidden>"),
        "{side}"
    );
    assert!(
        side.contains("<a class=\"block-nav__all\" href=\"/forums\" data-optional hidden>"),
        "{side}"
    );
    // The site's destinations have no heading to fold by.
    assert_eq!(side.matches("data-folded").count(), 1, "{side}");

    // Harbor has the same block but not the module.
    test_support::set_setting(
        site.db(),
        "settings.layout.body",
        &json!({"v": 1, "skin": "harbor"}).to_string(),
    )
    .await
    .unwrap();
    site.services.global.refresh_all().await.unwrap();
    let harbor = site
        .get_with("/", None, &[("cookie", &format!("{name}=side-boards"))])
        .await;
    assert!(!harbor.body.contains("data-folded"));
    assert!(!harbor.body.contains("gonof-side-cookie"));
    site.services.cleanup().await.unwrap();
}

/// Ledger's frame options after Discourse: the thread's tools after the floors (`frame.thread_actions_foot`), a heart
/// for likes (`frame.like_heart`) and the side column's foot with the footer's links and the theme switch
/// (`frame.side_foot`). The default skin keeps the tools in the thread head, the thumb and the footer's links alone;
/// the optional elements Ledger shows are in every skin's markup.
#[tokio::test]
async fn ledger_ends_threads_and_the_side_column_as_discourse_does() {
    let site = Site::new(true).await;
    let plain = site.get("/thread-103", Some(&site.member)).await;
    assert_eq!(plain.status, StatusCode::OK);
    let head = part(&plain.body, "<header class=\"thread-head\">", "</header>");
    assert!(
        head.contains("<div class=\"thread-stats__tools thread-tools\">"),
        "{head}"
    );
    assert!(!plain.body.contains("class=\"thread-actions"));
    assert!(!plain.body.contains("data-like-icon=\"heart\""));
    assert!(!html_tag(&plain.body).contains("data-side-foot"));
    assert!(!plain.body.contains("class=\"side-foot\""));
    assert_eq!(plain.body.matches("href=\"/rules\"").count(), 1);
    // Optional elements: the summary's view switch, its copy after the floors of a long thread, Reply on the opening
    // post; and the counts of nothing are marked.
    assert!(plain.body.contains(
        "<nav class=\"tabs tabs--switch thread-summary__switch\" aria-label=\"Reply view\" data-optional>"
    ));
    // The summary, and its copy after the floors.
    assert_eq!(
        plain
            .body
            .matches("<div class=\"thread-summary\" data-optional>")
            .count(),
        1
    );
    assert_eq!(
        plain
            .body
            .matches("<div class=\"thread-summary thread-summary--foot\" data-optional>")
            .count(),
        1
    );
    let foot_summary = part(
        &plain.body,
        "<div class=\"thread-summary thread-summary--foot\" data-optional>",
        "<section class=\"reply-box\"",
    );
    assert!(!foot_summary.contains(" id=\""), "{foot_summary}");
    assert!(plain.body.contains(
        "<a class=\"floor__action floor__action--reply\" href=\"#reply-editor\" data-optional>"
    ));
    assert!(
        plain
            .body
            .contains("data-zero data-reaction-count>0</span>")
    );
    let category = site
        .scalar("SELECT category FROM gonof_forum_thread WHERE tid=103")
        .await;
    if !(1..=5).contains(&category) {
        assert!(head.contains("<span class=\"tag tag--plain\">"), "{head}");
    }

    use_ledger(&site, None).await;
    let thread = site.get("/thread-103", Some(&site.member)).await;
    assert_eq!(thread.status, StatusCode::OK);
    let head = part(&thread.body, "<header class=\"thread-head\">", "</header>");
    assert!(!head.contains("thread-tools"), "{head}");
    // The tools come after the replies section and before the thread foot.
    let replies = thread.body.find("id=\"topic-replies\"").unwrap();
    let actions = thread
        .body
        .find("<div class=\"thread-actions thread-tools\" role=\"group\" aria-label=\"Thread tools\">")
        .expect("the tools after the floors");
    let foot = thread.body.find("<div class=\"thread-foot\">").unwrap();
    assert!(replies < actions && actions < foot);
    let tools = &thread.body[actions..foot];
    assert!(tools.contains("thread-head__reply"), "{tools}");
    assert!(tools.contains("class=\"social-control\""), "{tools}");
    assert!(thread.body.contains("data-like-icon=\"heart\""));
    assert!(!thread.body.contains("<rect x=\"3.5\" y=\"10\""));
    // The timeline's reply shortcut, on the page's own thread.
    let aside = part(&thread.body, "<aside class=\"layout__aside\"", "</aside>");
    assert!(
        aside.contains(
            "<a class=\"button button--small block-outline__reply\" href=\"#reply-editor\" data-optional>"
        ),
        "{aside}"
    );
    // The side column's foot: the footer's links in its "More" menu, and the theme switch.
    assert!(html_tag(&thread.body).contains(" data-side-foot"));
    let side = part(
        &thread.body,
        "<div class=\"side-nav\" data-side-nav>",
        "<main ",
    );
    let more = part(side, "<div class=\"side-foot\">", "</details>");
    assert!(
        more.contains("<ul class=\"side-more__list\" aria-label=\"About this site\">"),
        "{more}"
    );
    for path in ["/rules", "/terms", "/privacy", "/contact", "/links"] {
        assert!(more.contains(&format!("href=\"{path}\"")), "{path}: {more}");
    }
    assert!(
        side.contains("<button class=\"theme-switch side-foot__theme\""),
        "{side}"
    );
    // The footer keeps its list, which the stylesheet hides while the column shows, and the Built on line.
    assert_eq!(thread.body.matches("href=\"/rules\"").count(), 2);
    assert!(thread.body.contains("<p class=\"colophon__legal\""));
    site.services.cleanup().await.unwrap();
}

#[tokio::test]
async fn ledger_welcomes_lists_and_ends_pages_as_discourse_does() {
    let site = Site::new(true).await;
    // Under the default skin the new optional elements are in the page, hidden, and the footer follows the page.
    let plain = site.get("/", None).await;
    assert!(plain.body.contains(
        "<a class=\"tabs__item tabs__item--boards\" href=\"/forums\" data-optional>All forums</a>"
    ));
    assert!(plain.body.contains("</footer>\n</body>"));
    // A thread with ten replies or more, one of them liked.
    let tid = site
        .scalar("SELECT tid FROM gonof_forum_thread WHERE replies>=10 AND displayorder>=0 ORDER BY tid LIMIT 1")
        .await;
    site.execute(&format!(
        "UPDATE gonof_forum_post SET reactions=5 WHERE tid={tid} AND position=2"
    ))
    .await;

    use_ledger(&site, None).await;
    // The home page's welcome with its search, for visitors and members.
    let home = site.get("/", None).await;
    let intro = part(&home.body, "<div class=\"site-intro", "</form>");
    assert!(
        intro.contains("<p class=\"site-intro__welcome\" data-optional>Welcome to "),
        "{intro}"
    );
    assert!(
        intro.contains("<form class=\"site-intro__search\" role=\"search\" method=\"get\" action=\"/search\" data-optional>"),
        "{intro}"
    );
    let mine = site.get("/", Some(&site.member)).await;
    assert!(
        mine.body
            .contains("<p class=\"site-intro__welcome\" data-optional>Welcome back, tester-")
    );
    // The forum directory is a tab of the list, and the directory opens with the tabs.
    let forums = site.get("/forums", None).await;
    assert!(
        forums.body.contains(
            "<nav class=\"tabs forum-directory__tabs\" aria-label=\"Sort threads\" data-optional>"
        ),
        "{}",
        part(&forums.body, "<div class=\"pane\">", "<article")
    );
    assert!(forums.body.contains(
        "<a class=\"tabs__item tabs__item--boards\" href=\"/forums\" aria-current=\"page\">All forums</a>"
    ));
    // The footer ends the main column, inside the frame with the side column.
    assert!(home.body.contains("</main>\n<footer class=\"colophon\">"));
    assert!(home.body.contains("</footer>\n</div>\n</body>"));
    assert_eq!(home.body.matches("<p class=\"colophon__legal\"").count(), 1);

    // The summary's reading time and the way to the most liked replies.
    let thread = site
        .get(&format!("/thread-{tid}"), Some(&site.member))
        .await;
    assert_eq!(thread.status, StatusCode::OK);
    let summary = part(
        &thread.body,
        "<div class=\"thread-summary\" data-optional>",
        "</nav>",
    );
    assert!(
        summary.contains("<div class=\"thread-summary__item thread-summary__reading\">"),
        "{summary}"
    );
    let link = format!(
        "<a class=\"thread-summary__item thread-summary__top\" href=\"/thread-{tid}?view=top\" data-optional>"
    );
    assert!(summary.contains(&link), "{summary}");
    let top = site
        .get(&format!("/thread-{tid}?view=top"), Some(&site.member))
        .await;
    assert_eq!(top.status, StatusCode::OK);
    assert!(
        top.body
            .contains("<p class=\"replies-top-note\">Showing the most liked reply of this thread.")
    );
    assert!(top.body.contains(&format!(
        "<a class=\"thread-summary__item thread-summary__top thread-summary__top--on\" href=\"/thread-{tid}\" data-optional>"
    )));
    let floors = part(&top.body, "<ol class=\"rows rows--posts\">", "</ol>");
    assert_eq!(
        floors
            .matches("<li class=\"floor floor-card\" id=\"floor-")
            .count(),
        1,
        "{floors}"
    );
    assert!(floors.contains("id=\"floor-2\""), "{floors}");
    // The canonical address is the thread's own, and the view has no second page.
    let canonical = part(&top.body, "<link rel=\"canonical\" href=\"", ">");
    assert!(
        canonical.ends_with(&format!("/thread-{tid}\"")),
        "{canonical}"
    );
    let second = site
        .get(&format!("/thread-{tid}-2?view=top"), Some(&site.member))
        .await;
    assert_eq!(second.status, StatusCode::NOT_FOUND);

    // A member's activity names each row's board with its data-board.
    let uid = site
        .scalar(&format!(
            "SELECT authorid FROM gonof_forum_post WHERE tid={tid} AND position=2"
        ))
        .await;
    let space = site.get(&format!("/space/{uid}"), None).await;
    assert!(
        space
            .body
            .contains("<a class=\"profile__meta-board row-meta__board\" href=\"/"),
        "{}",
        space.body
    );
    let meta = part(
        &space.body,
        "<a class=\"profile__meta-board row-meta__board\"",
        "</a>",
    );
    assert!(meta.contains(" data-board=\""), "{meta}");

    // An address the site does not have: the search and the hot and latest threads; a missing thread: the search.
    let lost = site.get("/no-such-place/at-all", None).await;
    assert_eq!(lost.status, StatusCode::NOT_FOUND);
    assert!(
        lost.body
            .contains("<form class=\"error-page__search\" role=\"search\"")
    );
    let topics = part(&lost.body, "<div class=\"error-page__topics\">", "</main>");
    assert!(topics.contains("<ol class=\"mini-list\">"), "{topics}");
    let unknown = site.get("/no-such-board", None).await;
    assert_eq!(unknown.status, StatusCode::NOT_FOUND);
    assert!(unknown.body.contains("<div class=\"error-page__topics\">"));
    let missing = site.get("/thread-999999", None).await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
    assert!(missing.body.contains("<form class=\"error-page__search\""));
    assert!(!missing.body.contains("error-page__topics"));
    site.services.cleanup().await.unwrap();
}

#[tokio::test]
async fn ledger_marks_pinned_titles_leads_back_and_lists_a_members_own_places() {
    let site = Site::new(true).await;
    let pinned = site
        .scalar("SELECT tid FROM gonof_forum_thread WHERE displayorder>0 ORDER BY tid LIMIT 1")
        .await;
    let slug = site
        .text(&format!(
            "SELECT f.slug FROM gonof_forum_forum f JOIN gonof_forum_thread t ON t.fid=f.fid WHERE t.tid={pinned}"
        ))
        .await;
    // The default skin writes the optional icons before a pinned thread's title and the back button in its header.
    let plain = site.get(&format!("/thread-{pinned}"), None).await;
    assert_eq!(plain.status, StatusCode::OK);
    let head = part(&plain.body, "<header class=\"thread-head\">", "</header>");
    assert!(
        head.contains("<span class=\"thread-head__icons\" data-optional><span class=\"row-icon row-icon--pinned\" data-optional>"),
        "{head}"
    );
    assert!(
        head.find("thread-head__icons").unwrap() < head.find("id=\"thread-title\"").unwrap(),
        "{head}"
    );
    let header = part(&plain.body, "<header class=\"masthead\">", "</header>");
    assert!(
        header.contains(&format!(
            "<a class=\"masthead__back masthead__back--thread\" href=\"/{slug}\" aria-label=\"Back\" title=\"Back\" data-optional>"
        )),
        "{header}"
    );
    // Other pages have no such button.
    let home = site.get("/", None).await;
    assert!(!home.body.contains("masthead__back--thread"));

    use_ledger(&site, None).await;
    // The side column's optional entries: none for visitors, a member's threads and messages, and for staff
    // content management.
    let side =
        |html: &str| part(html, "<div class=\"side-nav\" data-side-nav>", "<main ").to_owned();
    let visitor = side(&site.get("/", None).await.body);
    assert!(!visitor.contains("href=\"/my/threads\""), "{visitor}");
    let member = side(&site.get("/", Some(&site.member)).await.body);
    for href in ["/my/threads", "/my/messages"] {
        assert!(
            member.contains(&format!(
                "<li data-optional><a class=\"block-site__link\" href=\"{href}\""
            )),
            "{href}: {member}"
        );
    }
    assert!(!member.contains("href=\"/manage\""), "{member}");
    let admin = side(&site.get("/", Some(&site.admin)).await.body);
    assert!(
        admin.contains("<li data-optional><a class=\"block-site__link\" href=\"/manage\""),
        "{admin}"
    );
    site.services.cleanup().await.unwrap();
}

#[tokio::test]
async fn quotes_name_their_post_and_lists_and_threads_say_where_to_read_on() {
    let site = Site::new(true).await;
    // A thread with three floors or more: its third floor quotes its second and a post of another thread.
    let tid = site
        .scalar("SELECT tid FROM gonof_forum_thread WHERE replies>=3 AND displayorder>=0 ORDER BY tid LIMIT 1")
        .await;
    let quoted = site
        .scalar(&format!(
            "SELECT pid FROM gonof_forum_post WHERE tid={tid} AND position=2"
        ))
        .await;
    let author = site
        .text(&format!(
            "SELECT m.username FROM gonof_forum_post p JOIN gonof_common_member m ON m.uid=p.authorid WHERE p.pid={quoted}"
        ))
        .await;
    let elsewhere = site
        .scalar(&format!(
            "SELECT pid FROM gonof_forum_post WHERE tid<>{tid} ORDER BY pid LIMIT 1"
        ))
        .await;
    site.execute(&format!(
        "UPDATE gonof_forum_post SET message='[x](post:{quoted})\n> said here\n\n[y](post:{elsewhere})\n> said there', edited_at=1 WHERE tid={tid} AND position=3"
    ))
    .await;
    site.changed();
    let thread = site
        .get(&format!("/thread-{tid}?view=flat"), Some(&site.member))
        .await;
    assert_eq!(thread.status, StatusCode::OK);
    assert!(
        thread.body.contains(&format!(
            "<p class=\"post-quote__head\"><a href=\"/posts/{quoted}\" rel=\"nofollow ugc noreferrer\">{author} · #2</a></p>\n<blockquote>"
        )),
        "{}",
        part(&thread.body, "id=\"floor-3\"", "actions-bar")
    );
    assert!(thread.body.contains(&format!(
        "<p class=\"post-quote__head\"><a href=\"/posts/{elsewhere}\" rel=\"nofollow ugc noreferrer\">Quoted post</a></p>\n<blockquote>"
    )));
    // The same for visitors, through the render cache.
    let visitor = site.get(&format!("/thread-{tid}?view=flat"), None).await;
    assert!(visitor.body.contains(&format!("{author} · #2</a></p>")));
    // The edited floor's pencil, and the thread's end.
    let floor = part(&thread.body, "id=\"floor-3\"", "class=\"prose\"");
    assert!(
        floor.contains("<span class=\"floor__edited\" title=\"Edited\"><svg class=\"floor__edited-icon\" data-optional"),
        "{floor}"
    );
    assert!(
        floor.contains("<span class=\"floor__edited-label\">Edited</span>"),
        "{floor}"
    );
    assert!(thread.body.contains("<p class=\"thread-more\" data-optional>Want to read more? Browse other threads in <a href=\"/"));

    // A list's end on its last page only, not on search.
    let pages = site
        .scalar("SELECT COUNT(*) FROM gonof_forum_thread WHERE displayorder>=0")
        .await;
    let home = site.get("/", None).await;
    // A board without child boards and with one short page of threads.
    let slug = site
        .text(
            "SELECT f.slug FROM gonof_forum_forum f WHERE NOT EXISTS (SELECT 1 FROM gonof_forum_forum c WHERE c.parent_fid=f.fid) \
             AND f.status=1 AND (SELECT COUNT(*) FROM gonof_forum_thread t WHERE t.fid=f.fid AND t.displayorder>=0) BETWEEN 1 AND 10 ORDER BY f.fid LIMIT 1",
        )
        .await;
    let last = site.get(&format!("/{slug}"), None).await;
    assert!(last.body.contains("<p class=\"list-end\" data-optional>There are no more threads. Browse <a href=\"/forums\">All forums</a>"));
    if pages > 20 {
        assert!(!home.body.contains("class=\"list-end\""));
    }
    let search = site.get("/search?q=a", None).await;
    assert!(!search.body.contains("class=\"list-end\""));
    site.services.cleanup().await.unwrap();
}

//! The built-in Atrium skin (docs/skins.md, "Built-in skins") through the real application: chosen for the site, its
//! frame (side navigation in the rail header, round avatars, the board directory as the home page), its layout (the
//! site's destinations alone in the start rail, no asides on the lists, a board's child boards under its head, the
//! Reply button over the timeline) and its behavior modules reach the pages; the server writes what its stylesheet
//! draws from (the board directory's squares in each board's color, the end of a topic row's labels line, the rail's
//! width), its palettes are choices of their own, and its name comes from the translation files.
#[path = "support/site.rs"]
mod site;

use axum::http::StatusCode;
use gono_forum_web::test_support;
use serde_json::json;
use site::Site;

/// Atrium's behavior modules, in the order of its manifest.
const MODULES: [&str; 10] = [
    "timeline",
    "progress",
    "autohide-header",
    "docked-composer",
    "post-tools-menu",
    "rail-expand",
    "online-status",
    "infinite-scroll",
    "list-menus",
    "inline-replies",
];

/// Makes Atrium the site's skin, with `palette` or its default one.
async fn use_atrium(site: &Site, palette: Option<&str>) {
    let mut body = json!({"v": 1, "skin": "atrium"});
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

/// The ids of the blocks in `html`, in order.
fn blocks(html: &str) -> Vec<&str> {
    html.match_indices("data-block=\"")
        .map(|(at, open)| {
            let rest = &html[at + open.len()..];
            &rest[..rest.find('"').unwrap()]
        })
        .collect()
}

#[tokio::test]
async fn atrium_brings_its_frame_layout_and_behavior_modules() {
    let site = Site::new(true).await;
    use_atrium(&site, None).await;

    let home = site.get("/", None).await;
    assert_eq!(home.status, StatusCode::OK);
    let tag = html_tag(&home.body);
    assert!(
        tag.contains("data-skin=\"atrium\" data-skin-source=\"builtin\" data-palette=\"main\""),
        "{tag}"
    );
    assert!(
        tag.contains("data-nav=\"side\" data-header-boards=\"false\" data-header=\"rail\""),
        "{tag}"
    );
    assert!(tag.contains("data-avatar-shape=\"circle\""), "{tag}");
    assert!(
        tag.contains(&format!(" data-behaviors=\"{}\"", MODULES.join(" "))),
        "{tag}"
    );
    for name in MODULES {
        assert!(
            home.body
                .contains(&format!("/static/js/behaviors/{name}.js?v=")),
            "{name}"
        );
    }
    // The rail header: the compact header's markup, the header's boards left out, and the site's destinations alone
    // in the side column, which the start rail shows as icons (docs/skins.md, "Rail header").
    assert!(
        home.body
            .contains("<header class=\"masthead masthead--rail\">")
    );
    assert!(!home.body.contains("class=\"masthead__boards"));
    let side = part(
        &home.body,
        "<div class=\"side-nav\" data-side-nav>",
        "<main ",
    );
    assert_eq!(blocks(side), ["site"], "{side}");
    // The home page opens with the board directory, and the lists have no aside.
    assert!(
        home.body.contains(" data-board-directory>"),
        "{}",
        home.body
    );
    assert!(
        blocks(part(
            &home.body,
            "<aside class=\"layout__aside\"",
            "</aside>"
        ))
        .is_empty(),
        "{}",
        home.body
    );

    let board = site.get("/showcase", None).await;
    assert_eq!(board.status, StatusCode::OK);
    assert!(
        blocks(part(
            &board.body,
            "<aside class=\"layout__aside\"",
            "</aside>"
        ))
        .is_empty(),
        "{}",
        board.body
    );
    // The board head stays in the main column (no banner).
    assert!(board.body.contains("<div class=\"page-head\">"));
    assert!(!board.body.contains("page-hero"));

    let thread = site.get("/thread-103", None).await;
    assert_eq!(thread.status, StatusCode::OK);
    // Thread pages keep the side column and show the Reply button over the timeline beside the posts.
    assert!(thread.body.contains("data-side-nav"));
    let aside = part(&thread.body, "<aside class=\"layout__aside\"", "</aside>");
    assert_eq!(blocks(aside), ["reply", "outline"], "{aside}");
    assert!(
        aside.contains("block--thread-outline block--timeline"),
        "{aside}"
    );

    // The stylesheet: the five palettes, the variants written over the main one, and the skin's own rules.
    let start = home
        .body
        .find("/skin/atrium.css?v=")
        .expect("the skin's stylesheet");
    let href = &home.body[start..start + home.body[start..].find('"').unwrap()];
    let css = site.get(href, None).await;
    assert_eq!(css.status, StatusCode::OK);
    for palette in ["main", "forest", "plum", "teal", "slate"] {
        assert!(
            css.body
                .contains(&format!(":root[data-palette=\"{palette}\"]")),
            "{palette}"
        );
    }
    assert!(css.body.contains(".board-dir__icon {"), "{}", css.body);
    assert!(css.body.contains(".row-tagline"), "{}", css.body);
    site.services.cleanup().await.unwrap();
}

/// A board page's head is the board head and then its child boards as the directory's rows; a board without child
/// boards shows only its head.
#[tokio::test]
async fn atrium_lists_a_boards_child_boards_under_its_head() {
    let site = Site::new(true).await;
    use_atrium(&site, None).await;
    let showcase = site.fid("showcase").await;
    let ai = site.fid("ai").await;
    site.execute(&format!(
        "UPDATE gonof_forum_forum SET parent_fid={showcase} WHERE fid={ai}"
    ))
    .await;
    test_support::sync_forum_copies(site.db(), ai)
        .await
        .unwrap();
    site.changed();
    site.services.global.refresh_all().await.unwrap();

    let board = site.get("/showcase", None).await;
    assert_eq!(board.status, StatusCode::OK);
    let head = part(
        &board.body,
        "<div class=\"page-head\">",
        "class=\"rows rows--topics\"",
    );
    assert_eq!(blocks(head), ["head", "children"], "{head}");
    let at = head.find("data-block=\"children\"").unwrap();
    let children = &head[head[..at].rfind('<').unwrap()..];
    assert!(children.contains("block--boards block--rows"), "{children}");
    assert!(
        children.contains(&format!(
            "<li class=\"board-dir__item\" data-board=\"{ai}\">"
        )),
        "{children}"
    );
    assert!(children.contains("href=\"/ai\""), "{children}");

    // The child board itself has none: its head stands alone.
    let child = site.get("/ai", None).await;
    assert_eq!(child.status, StatusCode::OK);
    let head = part(
        &child.body,
        "<div class=\"page-head\">",
        "class=\"rows rows--topics\"",
    );
    assert_eq!(blocks(head), ["head"], "{head}");
    site.services.cleanup().await.unwrap();
}

/// What Atrium's stylesheet draws from: the board directory's squares carry each board's glyph and `data-board` for
/// its color, and a topic row ends its labels line with the optional `row-tagline` (the board badge and the time the
/// thread began), whose badge is hidden on the board's own page.
#[tokio::test]
async fn atrium_reads_the_squares_and_the_labels_line_the_server_writes() {
    let site = Site::new(true).await;
    use_atrium(&site, None).await;
    let showcase = site.fid("showcase").await;
    site.execute(&format!(
        "UPDATE gonof_forum_forum SET color='#0f766e', glyph='rocket' WHERE fid={showcase}"
    ))
    .await;
    site.changed();
    site.services.global.refresh_all().await.unwrap();

    let home = site.get("/", None).await;
    assert_eq!(home.status, StatusCode::OK);
    let directory = part(&home.body, " data-board-directory>", "</section>");
    let item = part(
        directory,
        &format!("<li class=\"board-dir__item\" data-board=\"{showcase}\">"),
        "</li>\n",
    );
    assert!(
        item.contains("<span class=\"board-dir__icon\" aria-hidden=\"true\"><svg class=\"board-dir__glyph\" focusable=\"false\"><use href=\"#board-glyph-rocket\"></use></svg></span>"),
        "{item}"
    );
    assert!(item.contains("<p class=\"board-dir__counts\">"), "{item}");
    // The glyphs the squares use are defined once in the directory.
    assert!(
        directory.contains("id=\"board-glyph-rocket\""),
        "{directory}"
    );
    // The board color reaches the rows through /boards.css.
    let start = home
        .body
        .find("/boards.css?")
        .expect("the board stylesheet");
    let href =
        home.body[start..start + home.body[start..].find('"').unwrap()].replace("&amp;", "&");
    let boards = site.get(&href, None).await;
    assert_eq!(boards.status, StatusCode::OK);
    assert!(
        boards
            .body
            .contains(&format!("[data-board=\"{showcase}\"]")),
        "{}",
        boards.body
    );

    // The thread list (the home page opens with the directory, so the list is at /?sort=…).
    let list = site.get("/?sort=created", None).await;
    assert_eq!(list.status, StatusCode::OK);
    let rows = part(&list.body, " data-scroll-list>", "</ul>\n");
    let tagline = part(
        rows,
        "<span class=\"row-tagline\" data-optional>",
        "</span>",
    );
    assert!(
        tagline.contains("<a class=\"board-chip\" href=\"/"),
        "{tagline}"
    );
    assert!(
        tagline.contains("<time class=\"row-meta__started\" datetime=\""),
        "{tagline}"
    );
    // On the board's own page the badge in the labels line is hidden with the row's badge.
    let board = site.get("/showcase", None).await;
    let rows = part(&board.body, " data-scroll-list>", "</ul>\n");
    let tagline = part(
        rows,
        "<span class=\"row-tagline\" data-optional>",
        "</span>",
    );
    assert!(
        tagline.starts_with("<span class=\"row-tagline\" data-optional><a class=\"board-chip\" href=\"/showcase\" hidden>"),
        "{tagline}"
    );
    site.services.cleanup().await.unwrap();
}

/// The rail-expand module's cookie: Atrium turns the module on, so the server names the cookie and opens every page
/// at the width the reader chose.
#[tokio::test]
async fn atrium_opens_the_rail_at_the_width_the_reader_chose() {
    let site = Site::new(true).await;
    use_atrium(&site, None).await;
    let home = site.get("/", None).await;
    let open = "<meta name=\"gonof-rail-cookie\" content=\"";
    let at = home.body.find(open).expect("the cookie's name") + open.len();
    let name = home.body[at..at + home.body[at..].find('"').unwrap()].to_owned();
    assert!(!html_tag(&home.body).contains(" data-rail-expanded"));
    let wide = format!("{name}=wide");
    for path in ["/", "/showcase", "/thread-103"] {
        let page = site.get_with(path, None, &[("cookie", &wide)]).await;
        assert_eq!(page.status, StatusCode::OK, "{path}");
        assert!(
            html_tag(&page.body).contains(" data-rail-expanded"),
            "{path}"
        );
    }
    site.services.cleanup().await.unwrap();
}

#[tokio::test]
async fn atrium_palettes_are_choices_of_their_own() {
    let site = Site::new(true).await;
    use_atrium(&site, Some("forest")).await;
    assert!(html_tag(&site.get("/", None).await.body).contains("data-palette=\"forest\""));
    // A palette the skin does not have falls back to its default.
    use_atrium(&site, Some("blue")).await;
    assert!(html_tag(&site.get("/", None).await.body).contains("data-palette=\"main\""));

    // The admin area keeps the top navigation with the header's boards, so it keeps the standard header too.
    let manage = site.get("/manage", Some(&site.admin)).await;
    assert_eq!(manage.status, StatusCode::OK);
    let tag = html_tag(&manage.body);
    assert!(
        tag.contains("data-skin=\"atrium\"") && tag.contains("data-nav=\"top\""),
        "{tag}"
    );
    assert!(!tag.contains("data-header=") && !manage.body.contains("masthead--rail"));
    let page = site.get("/manage/skins", Some(&site.admin)).await;
    assert_eq!(page.status, StatusCode::OK);
    for palette in ["main", "forest", "plum", "teal", "slate"] {
        assert!(
            page.body
                .contains(&format!("<option value=\"atrium:{palette}\"")),
            "{palette}"
        );
    }
    site.services.cleanup().await.unwrap();
}

#[tokio::test]
async fn atrium_is_named_in_the_page_language() {
    let site = Site::new(true).await;
    let page = site.get("/manage/skins", Some(&site.admin)).await;
    assert!(page.body.contains(">Atrium</"), "{}", page.body);
    test_support::set_setting(site.db(), "settings.site.language", "zh-CN")
        .await
        .unwrap();
    site.services.global.clear_local();
    let zh = gono_forum_web::i18n::Lang::parse("zh-CN").unwrap();
    let name = zh.skin_builtin_atrium_name();
    let page = site.get("/manage/skins", Some(&site.admin)).await;
    assert!(
        page.body.contains(&format!(">{name}</")),
        "{name}: {}",
        page.body
    );
    site.services.cleanup().await.unwrap();
}

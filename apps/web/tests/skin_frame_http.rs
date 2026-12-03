//! The frame a skin chooses (docs/skins.md, "Frame"): side navigation with the blocks of `side.nav` on every front
//! page, the header's boards left out beside it, and the top navigation the admin area and pages without side
//! navigation blocks keep.
#[path = "support/site.rs"]
mod site;

use axum::http::StatusCode;
use gono_forum_web::{project_root, test_support};
use serde_json::json;
use site::Site;

/// Writes the instance skin `id` (the Ruled fixture's palette, the manifest's `extra` sections) and makes it the
/// site's skin.
async fn use_skin(site: &Site, id: &str, extra: &str) {
    use_skin_with(site, id, "", extra).await;
}

/// [`use_skin`] with `top` among the manifest's top-level keys.
async fn use_skin_with(site: &Site, id: &str, top: &str, extra: &str) {
    let dir = site.services.root.join(format!("skins/{id}"));
    std::fs::create_dir_all(dir.join("palettes")).unwrap();
    std::fs::copy(
        project_root().join("tests/fixtures/skins/ruled/palettes/main.json"),
        dir.join("palettes/main.json"),
    )
    .unwrap();
    std::fs::write(
        dir.join("skin.toml"),
        format!(
            "contract = 1\nid = \"{id}\"\nversion = \"1.0.0\"\nname = {{ en = \"Frame test\" }}\n{top}[palettes]\ndefault = \"main\"\n{extra}"
        ),
    )
    .unwrap();
    test_support::set_setting(
        site.db(),
        "settings.layout.body",
        &json!({"v": 1, "skin": id}).to_string(),
    )
    .await
    .unwrap();
    site.services.global.refresh_all().await.unwrap();
}

const SIDE: &str = r#"
[frame]
nav = "side"
header_boards = false

[layout]
"side.nav" = [
  { id = "side-boards", source = "nav-boards" },
  { id = "side-links", source = "nav-links" },
  { id = "side-note", source = "markdown", body = { en = "Welcome to the **side**." } },
]
"#;

/// The page data block (docs/skins.md, "Page data").
fn page_data(html: &str) -> serde_json::Value {
    let open = "<script type=\"application/json\" id=\"gonof-page\">";
    let start = html.find(open).expect("the page data block") + open.len();
    serde_json::from_str(&html[start..start + html[start..].find("</script>").unwrap()]).unwrap()
}

fn side_nav(html: &str) -> &str {
    let start = html
        .find("<div class=\"side-nav\" data-side-nav>")
        .unwrap_or_else(|| panic!("no side navigation: {html}"));
    &html[start..start + html[start..].find("<main ").unwrap()]
}

#[tokio::test]
async fn side_navigation_shows_its_blocks_on_every_front_page() {
    let site = Site::new(true).await;
    // With a navigation document, so that nav-links has entries of its own to show.
    let showcase = site.fid("showcase").await;
    test_support::set_setting(
        site.db(),
        "settings.navigation.body",
        &format!("Showcase | forum:{showcase}\nRules | /rules"),
    )
    .await
    .unwrap();
    use_skin(&site, "rail", SIDE).await;
    for path in [
        "/",
        "/showcase",
        "/thread-103",
        "/forums",
        "/space/1",
        "/search?q=a",
    ] {
        let page = site.get(path, None).await;
        assert_eq!(page.status, StatusCode::OK, "{path}");
        let body = &page.body;
        assert!(
            body.contains(" data-nav=\"side\" data-header-boards=\"false\""),
            "{path}"
        );
        let side = side_nav(body);
        for id in ["side-boards", "side-links", "side-note"] {
            assert!(
                side.contains(&format!("data-block=\"{id}\"")),
                "{path}: {id}"
            );
        }
        assert!(side.contains("<strong>side</strong>"), "{path}");
        assert!(
            body.contains(
                "<main class=\"site-main site-frame__main\" id=\"main\" tabindex=\"-1\">"
            ),
            "{path}"
        );
        // The header leaves its boards to the side navigation; the drawer still lists them.
        assert!(!body.contains("class=\"masthead__boards\""), "{path}");
        assert!(
            body.contains("class=\"drawer__link\" href=\"/showcase\""),
            "{path}"
        );
    }
    // The current board is marked in the side navigation's links and board tree, also on its threads' pages.
    let board = site.get("/showcase", None).await;
    let side = side_nav(&board.body);
    assert!(side.contains("href=\"/showcase\" aria-current=\"page\""));
    assert!(side.contains("class=\"block-boards__name\" href=\"/showcase\" aria-current=\"page\""));
    let thread = site.get("/thread-103", None).await;
    assert_eq!(
        side_nav(&thread.body)
            .matches("aria-current=\"page\"")
            .count(),
        2
    );
    // The admin area keeps the top navigation and its own module menu.
    let manage = site.get("/manage", Some(&site.admin)).await;
    assert_eq!(manage.status, StatusCode::OK);
    assert!(
        manage
            .body
            .contains(" data-nav=\"top\" data-header-boards=\"true\"")
    );
    assert!(!manage.body.contains("data-side-nav"));
    assert!(manage.body.contains("class=\"masthead__boards\""));
    site.services.cleanup().await.unwrap();
}

/// Without a navigation document the header's entries are the top-level boards, which `nav-boards` already lists:
/// `nav-links` shows nothing then, and a side column with nothing else falls back to the top navigation.
#[tokio::test]
async fn nav_links_leaves_the_default_board_list_to_the_board_tree() {
    let site = Site::new(true).await;
    use_skin(&site, "rail", SIDE).await;
    let home = site.get("/", None).await;
    let side = side_nav(&home.body);
    assert!(side.contains("data-block=\"side-boards\""), "{side}");
    assert!(!side.contains("data-block=\"side-links\""), "{side}");
    assert_eq!(side.matches("href=\"/showcase\"").count(), 1, "{side}");
    // A layout that puts nav-links in an aside shows nothing there either.
    test_support::set_setting(
        site.db(),
        "settings.layout.body",
        &json!({"v": 1, "skin": "rail", "places": {
            "side.nav": [{"id": "links", "source": "nav-links"}],
            "home.aside": [{"id": "aside-links", "source": "nav-links"}],
        }})
        .to_string(),
    )
    .await
    .unwrap();
    site.changed();
    let home = site.get("/", None).await;
    assert!(
        home.body
            .contains(" data-nav=\"top\" data-header-boards=\"true\""),
        "only nav-links in side.nav: the top navigation with the header's boards"
    );
    assert!(!home.body.contains("data-side-nav"));
    assert!(home.body.contains("class=\"masthead__boards\""));
    assert!(!home.body.contains("data-block=\"aside-links\""));
    // Once the site has a navigation document, both show its entries.
    test_support::set_setting(site.db(), "settings.navigation.body", "Rules | /rules")
        .await
        .unwrap();
    site.changed();
    let home = site.get("/", None).await;
    assert!(home.body.contains(" data-nav=\"side\""));
    for id in ["links", "aside-links"] {
        let block = &home.body[home.body.find(&format!("data-block=\"{id}\"")).unwrap()..];
        let block = &block[..block.find("</nav>").unwrap()];
        assert!(block.contains("href=\"/rules\">Rules</a>"), "{id}: {block}");
    }
    site.services.cleanup().await.unwrap();
}

#[tokio::test]
async fn without_side_navigation_blocks_a_page_keeps_the_top_navigation() {
    let site = Site::new(true).await;
    use_skin(
        &site,
        "rail",
        &SIDE.replace("header_boards = false", "header_boards = true"),
    )
    .await;
    // Beside the side navigation the header may keep its boards.
    let home = site.get("/", None).await;
    assert!(
        home.body
            .contains(" data-nav=\"side\" data-header-boards=\"true\"")
    );
    assert!(home.body.contains("class=\"masthead__boards\""));
    // A layout whose side.nav only has blocks for members shows visitors the top navigation.
    test_support::set_setting(
        site.db(),
        "settings.layout.body",
        &json!({"v": 1, "skin": "rail", "places": {"side.nav": [
            {"id": "mine", "source": "nav-boards", "show": "members"},
        ]}})
        .to_string(),
    )
    .await
    .unwrap();
    site.changed();
    let guest = site.get("/", None).await;
    assert!(
        guest
            .body
            .contains(" data-nav=\"top\" data-header-boards=\"true\"")
    );
    assert!(!guest.body.contains("data-side-nav"));
    assert!(
        guest
            .body
            .contains("<main class=\"container site-main\" id=\"main\" tabindex=\"-1\">")
    );
    let member = site.get("/", Some(&site.member)).await;
    assert!(side_nav(&member.body).contains("data-block=\"mine\""));
    // An empty side.nav is the same as no side navigation.
    test_support::set_setting(
        site.db(),
        "settings.layout.body",
        &json!({"v": 1, "skin": "rail", "places": {"side.nav": []}}).to_string(),
    )
    .await
    .unwrap();
    site.changed();
    let member = site.get("/", Some(&site.member)).await;
    assert!(member.body.contains(" data-nav=\"top\""));
    site.services.cleanup().await.unwrap();
}

#[tokio::test]
async fn a_skin_without_side_navigation_blocks_is_unusable() {
    let site = Site::new(false).await;
    use_skin(&site, "bare", "[frame]\nnav = \"side\"\n").await;
    // The skin fails its checks, so pages fall back to the built-in default, whose side column has its own blocks.
    let home = site.get("/", None).await;
    assert_eq!(home.status, StatusCode::OK);
    assert!(home.body.contains("data-skin=\"default\""));
    assert!(home.body.contains(" data-nav=\"side\""));
    assert!(home.body.contains("data-block=\"side-boards\""));
    site.services.cleanup().await.unwrap();
}

#[tokio::test]
async fn a_banner_page_head_opens_the_main_region() {
    let site = Site::new(true).await;
    use_skin(
        &site,
        "band",
        "[frame]\npage_head = \"banner\"\n[layout]\n\"page.head.home\" = [{ id = \"hello\", source = \"markdown\", body = { en = \"Hello **there**\" } }]\n",
    )
    .await;
    let banner = "<main class=\"site-main site-main--hero\" id=\"main\" tabindex=\"-1\">\n<div class=\"page-hero\"><div class=\"page-hero__inner container\"><div class=\"page-head page-head--banner\">";
    let home = site.get("/", None).await;
    assert!(home.body.contains(banner), "{}", home.body);
    let hero = &home.body[home.body.find(banner).unwrap()..];
    assert!(hero.contains("data-block=\"hello\""));
    assert!(hero.contains("<strong>there</strong>"));
    // The rest of the page keeps the page width, and the main column no longer opens with the head.
    assert!(hero.contains("</div></div></div>\n<div class=\"container\">"));
    let column = &home.body[home.body.find("layout__main").unwrap()..];
    assert!(!column.contains("class=\"page-head"));
    // A board page's head, the board head by default, goes into the banner with its heading; the band carries the
    // board.
    let fid = site
        .scalar("SELECT fid FROM gonof_forum_forum WHERE slug='showcase'")
        .await;
    let board = site.get("/showcase", None).await;
    let board_banner = banner.replace(
        "<div class=\"page-hero\">",
        &format!("<div class=\"page-hero\" data-board=\"{fid}\">"),
    );
    let hero = &board.body[board.body.find(&board_banner).unwrap()..];
    assert!(hero.find("data-block=\"board-head\"").unwrap() < hero.find("layout__main").unwrap());
    assert_eq!(board.body.matches("<h1").count(), 1);
    // A page without head blocks has no banner.
    let thread = site.get("/thread-103", None).await;
    assert!(
        thread
            .body
            .contains("<main class=\"container site-main\" id=\"main\" tabindex=\"-1\">")
    );
    assert!(!thread.body.contains("page-hero"));
    // Beside side navigation the banner spans the main column.
    use_skin(
        &site,
        "bandside",
        &SIDE.replace(
            "header_boards = false",
            "header_boards = false\npage_head = \"banner\"",
        ),
    )
    .await;
    let board = site.get("/showcase", None).await;
    assert!(board.body.contains(&format!("<main class=\"site-main site-frame__main\" id=\"main\" tabindex=\"-1\">\n<div class=\"page-hero\" data-board=\"{fid}\"><div class=\"page-hero__inner\"><div class=\"page-head page-head--banner\">")));
    assert!(!board.body.contains("<div class=\"container\">"));
    site.services.cleanup().await.unwrap();
}

#[tokio::test]
async fn a_skin_may_open_the_home_page_with_the_board_directory() {
    let site = Site::new(true).await;
    use_skin(&site, "directory", "[frame]\nhome = \"boards\"\n").await;
    let home = site.get("/", None).await;
    assert!(home.body.contains("data-board-directory"));
    // Its rows carry data-board, so the board variables reach them.
    assert!(
        home.body
            .contains("<li class=\"board-dir__item\" data-board=\"")
    );
    // The page data block lists its boards in order with their latest threads, for the unread marks of site.js
    // (docs/skins.md, "Unread"): the thread, its last activity as the directory shows it, and its highest floor.
    let data = page_data(&home.body);
    let boards = data["directory"]
        .as_array()
        .expect("the directory's boards");
    let shown: Vec<i64> = home
        .body
        .split("<li class=\"board-dir__item\" data-board=\"")
        .skip(1)
        .map(|rest| rest[..rest.find('"').unwrap()].parse().unwrap())
        .collect();
    let listed: Vec<i64> = boards
        .iter()
        .map(|board| board["fid"].as_i64().unwrap())
        .collect();
    assert_eq!(listed, shown);
    let mut latest = 0;
    for board in boards {
        let Some(post) = board["last_post"].as_object() else {
            continue;
        };
        let tid = post["tid"].as_i64().unwrap();
        let highest = site
            .scalar(&format!(
                "SELECT maxposition FROM gonof_forum_thread WHERE tid={tid}"
            ))
            .await;
        assert_eq!(post["max_position"], highest, "{board}");
        let at = post["at"].as_str().unwrap();
        assert!(
            home.body.contains(&format!("<time datetime=\"{at}\"")),
            "{at}"
        );
        latest += 1;
    }
    assert!(latest > 0, "{data}");
    // The thread list of page 2 has no directory.
    assert_eq!(
        page_data(&site.get("/page-2", None).await.body)["directory"],
        serde_json::Value::Null
    );
    // A site's own choice wins over the skin's.
    test_support::set_setting(
        site.db(),
        "settings.layout.body",
        &json!({"v": 1, "skin": "directory", "home": "threads"}).to_string(),
    )
    .await
    .unwrap();
    site.changed();
    assert!(
        !site
            .get("/", None)
            .await
            .body
            .contains("data-board-directory")
    );
    site.services.cleanup().await.unwrap();
}

#[tokio::test]
async fn behavior_modules_load_only_where_the_skin_and_the_page_allow() {
    let site = Site::new(true).await;
    // The default skin loads the modules the built-in skins share; a skin that names none loads none.
    let thread = site.get("/thread-103", None).await;
    assert!(thread.body.contains(
        " data-behaviors=\"timeline progress autohide-header docked-composer post-tools-menu infinite-scroll list-menus inline-replies share search-suggest\">"
    ));
    use_skin(&site, "quiet", "").await;
    let thread = site.get("/thread-103", None).await;
    assert!(thread.body.contains("data-skin=\"quiet\""));
    assert!(!thread.body.contains("data-behaviors"));
    assert!(!thread.body.contains("/static/js/behaviors/"));
    use_skin(
        &site,
        "lively",
        "[layout]\n\"thread.aside\" = [{ id = \"outline\", source = \"thread.outline\", view = \"timeline\", params = { tid = \"current\" }, title = { key = \"block-title-outline\" } }]\n[behaviors]\nenabled = [\"timeline\", \"progress\", \"autohide-header\", \"docked-composer\"]\n",
    )
    .await;
    let thread = site.get("/thread-103", None).await;
    assert!(
        thread
            .body
            .contains(" data-behaviors=\"timeline progress autohide-header docked-composer\">")
    );
    for name in ["timeline", "progress", "autohide-header", "docked-composer"] {
        assert!(
            thread
                .body
                .contains(&format!("/static/js/behaviors/{name}.js?v=")),
            "{name}"
        );
    }
    // Without the module the timeline block is the list of pages, each with the date it begins.
    let start = thread.body.find("data-block=\"outline\"").unwrap();
    let block = &thread.body[start..start + thread.body[start..].find("</section>").unwrap()];
    assert!(block.contains("<ol class=\"block-outline__pages\">"));
    assert!(block.contains("href=\"/thread-103?view=flat\""));
    assert!(block.contains("<time class=\"block-outline__date\" datetime=\""));
    // The page data block carries the outline the module draws.
    let data_start = thread.body.find("id=\"gonof-page\">").unwrap();
    let data =
        &thread.body[data_start..data_start + thread.body[data_start..].find("</script>").unwrap()];
    assert!(data.contains("\"source\":\"thread.outline\""), "{data}");
    // Not in the admin area, on sign-in or account security pages.
    for (path, session) in [
        ("/manage", Some(&site.admin)),
        ("/login", None),
        ("/my/account", Some(&site.member)),
    ] {
        let page = site.get(path, session).await;
        assert_eq!(page.status, StatusCode::OK, "{path}");
        assert!(!page.body.contains("/static/js/behaviors/"), "{path}");
        assert!(!page.body.contains("data-behaviors"), "{path}");
    }
    // Other front pages load them too.
    let home = site.get("/", None).await;
    assert!(home.body.contains("/static/js/behaviors/timeline.js"));
    site.services.cleanup().await.unwrap();
}

/// The aside of a page.
fn aside(html: &str) -> &str {
    let start = html
        .find("<aside class=\"layout__aside\"")
        .unwrap_or_else(|| panic!("no aside: {html}"));
    &html[start..start + html[start..].find("</aside>").unwrap()]
}

/// A skin with `base = "default"` takes what its manifest leaves out of the frame, the places and the modules from the
/// default skin; what it writes replaces the default skin's choice, and a site's layout still comes first
/// (docs/skins.md, "What a manifest leaves out").
#[tokio::test]
async fn a_skin_based_on_the_default_takes_what_it_leaves_out() {
    let site = Site::new(true).await;
    let default = site.get("/thread-103", None).await;
    use_skin_with(&site, "based", "base = \"default\"\n", "").await;
    let thread = site.get("/thread-103", None).await;
    assert_eq!(thread.status, StatusCode::OK);
    let body = &thread.body;
    assert!(body.contains("data-skin=\"based\""));
    assert!(body.contains(" data-nav=\"side\" data-header-boards=\"false\""));
    assert!(body.contains(" data-avatar-shape=\"circle\""));
    let behaviors = |html: &str| {
        let start = html.find(" data-behaviors=\"").map(|at| at + 17)?;
        Some(html[start..start + html[start..].find('"').unwrap()].to_owned())
    };
    assert_eq!(behaviors(body), behaviors(&default.body));
    assert_eq!(
        behaviors(body).unwrap().split(' ').count(),
        10,
        "the default skin's modules"
    );
    // The default skin's side column (its nav-links block shows nothing while the site has no navigation document).
    assert_eq!(side_nav(body), side_nav(&default.body));
    let side = side_nav(body);
    for id in ["side-site", "side-boards"] {
        assert!(side.contains(&format!("data-block=\"{id}\"")), "{id}");
    }
    let thread_aside = aside(body);
    assert!(thread_aside.contains("data-block=\"reply\""));
    assert!(thread_aside.contains("data-block=\"outline\""));
    assert!(!thread_aside.contains("data-block=\"member-card-thread\""));
    // Places neither skin writes are the core default's.
    let home = site.get("/", None).await;
    assert!(aside(&home.body).contains("data-block=\"member-card\""));
    // What the skin writes replaces the default skin's choice; what it leaves out is still the default skin's.
    use_skin_with(
        &site,
        "based-top",
        "base = \"default\"\n",
        "[frame]\nnav = \"top\"\nheader_boards = true\n[layout]\n\"thread.aside\" = []\n[behaviors]\nenabled = []\n",
    )
    .await;
    let thread = site.get("/thread-103", None).await;
    let body = &thread.body;
    assert!(body.contains("data-skin=\"based-top\""));
    assert!(body.contains(" data-nav=\"top\" data-header-boards=\"true\""));
    assert!(body.contains(" data-avatar-shape=\"circle\""));
    assert_eq!(behaviors(body), None);
    assert!(!body.contains("data-block=\"reply\""));
    // A site's own place comes before the skin's, inherited or not.
    test_support::set_setting(
        site.db(),
        "settings.layout.body",
        &json!({"v": 1, "skin": "based", "places": {"thread.aside": [{"id": "me", "source": "member-card"}]}})
            .to_string(),
    )
    .await
    .unwrap();
    site.changed();
    let thread = site.get("/thread-103", None).await;
    let thread_aside = aside(&thread.body);
    assert!(thread_aside.contains("data-block=\"me\""));
    assert!(!thread_aside.contains("data-block=\"reply\""));
    assert!(side_nav(&thread.body).contains("data-block=\"side-site\""));
    site.services.cleanup().await.unwrap();
}

const RAIL: &str = r#"
[frame]
nav = "side"
header_boards = false
header = "rail"

[layout]
"side.nav" = [
  { id = "site", source = "nav-site" },
]
"thread.aside" = [
  { id = "reply", source = "thread-reply" },
]
"#;

/// The rail header (docs/skins.md, "Rail header"): the page says so on `<html>` and on the header, the side
/// navigation holds the site's destinations with their icons, and the guests' buttons carry icons for the rail. The
/// thread page's aside takes the reply button. A layout that puts anything else into the side navigation keeps the
/// side column under the compact header.
#[tokio::test]
async fn the_rail_header_takes_the_site_destinations_and_the_tools_to_the_edges() {
    let site = Site::new(true).await;
    use_skin(&site, "rails", RAIL).await;
    let home = site.get("/", None).await;
    assert_eq!(home.status, StatusCode::OK);
    let body = &home.body;
    assert!(
        body.contains(" data-nav=\"side\"") && body.contains(" data-header=\"rail\""),
        "{body}"
    );
    assert!(body.contains("<header class=\"masthead masthead--rail\">"));
    let nav = side_nav(body);
    assert!(
        nav.contains("block--nav-site") && nav.contains("data-block=\"site\""),
        "{nav}"
    );
    // The new-thread entry, the thread list (this page), its newest and featured threads, the forum directory and the
    // leaderboard.
    assert!(
        nav.contains("href=\"/new\" data-compose-entry hx-boost=\"false\""),
        "{nav}"
    );
    assert!(nav.contains("href=\"/\" aria-current=\"page\""), "{nav}");
    assert!(
        nav.contains("href=\"/forums\" data-directory-link"),
        "{nav}"
    );
    assert!(nav.contains("href=\"/ranks\""), "{nav}");
    assert!(
        nav.contains("href=\"/?sort=created\" title=\"Newest threads\"")
            && nav.contains("href=\"/?sort=featured\" title=\"Featured\""),
        "{nav}"
    );
    assert_eq!(nav.matches("<svg class=\"block-site__icon\"").count(), 6);
    // In another sort of the home page's list, that sort's destination is the current one.
    let newest = site.get("/?sort=created", None).await;
    let nav = side_nav(&newest.body);
    assert!(
        nav.contains("href=\"/?sort=created\" aria-current=\"page\"")
            && !nav.contains("href=\"/\" aria-current=\"page\""),
        "{nav}"
    );
    assert!(
        body.contains("<span class=\"masthead__action-label\">Log in</span>")
            && body.contains("<svg class=\"masthead__action-icon\""),
        "{body}"
    );
    let ranks = site.get("/ranks", None).await;
    assert!(side_nav(&ranks.body).contains("href=\"/ranks\" aria-current=\"page\""));

    let thread = site.get("/thread-103", None).await;
    assert!(
        thread.body.contains("block--thread-reply")
            && thread.body.contains(
                "<a class=\"button button--block block-reply__button\" href=\"#reply-editor\">Reply</a>"
            ),
        "{}",
        thread.body
    );

    // With the board tree beside the destinations the rail has no room: the compact header over the side column.
    use_skin(
        &site,
        "rails-and-boards",
        &RAIL.replace(
            "{ id = \"site\", source = \"nav-site\" },",
            "{ id = \"site\", source = \"nav-site\" },\n  { id = \"boards\", source = \"nav-boards\" },",
        ),
    )
    .await;
    let home = site.get("/", None).await;
    assert!(
        home.body.contains(" data-header=\"compact\"")
            && home.body.contains("<header class=\"masthead\">")
            && !home.body.contains("masthead__action-icon"),
        "{}",
        home.body
    );
    site.services.cleanup().await.unwrap();
}

/// The boards block in its rows view (docs/skins.md, "Views"): with `parent: "current"` in a board page's head it lists
/// the board's child boards as the directory's rows, and shows nothing on a child board's page or a board without
/// child boards.
#[tokio::test]
async fn a_board_page_may_list_its_child_boards_as_rows() {
    let site = Site::new(true).await;
    let showcase = site.fid("showcase").await;
    let ai = site.fid("ai").await;
    site.execute(&format!(
        "UPDATE gonof_forum_forum SET parent_fid={showcase} WHERE fid={ai}"
    ))
    .await;
    test_support::sync_forum_copies(site.db(), showcase)
        .await
        .unwrap();
    test_support::refresh_listing(site.db()).await.unwrap();
    use_skin(
        &site,
        "rows",
        &format!(
            "{SIDE}\"page.head.board\" = [\n  {{ id = \"head\", source = \"board-head\" }},\n  {{ id = \"children\", source = \"boards\", view = \"rows\", params = {{ parent = \"current\", counts = true, last_post = true }}, title = {{ key = \"block-title-child-boards\" }} }},\n]\n"
        ),
    )
    .await;
    let parent = site.get("/showcase", None).await;
    assert_eq!(parent.status, StatusCode::OK);
    let body = &parent.body;
    let start = body
        .find("<section class=\"panel board-dir block-boards block block--boards block--rows\" data-block=\"children\" aria-labelledby=\"block-children-title\">")
        .unwrap_or_else(|| panic!("the child boards' rows: {body}"));
    let rows = &body[start..start + body[start..].find("</section>").unwrap()];
    assert!(
        rows.contains("<h2 class=\"board-dir__title\" id=\"block-children-title\">Subforums</h2>"),
        "{rows}"
    );
    assert_eq!(
        rows.matches("<li class=\"board-dir__item\"").count(),
        1,
        "{rows}"
    );
    assert!(
        rows.contains(&format!(
            "<li class=\"board-dir__item\" data-board=\"{ai}\">"
        )) && rows.contains("<p class=\"board-dir__counts\">"),
        "{rows}"
    );
    // The rows come after the board's head, in the page head.
    assert!(body.find("data-block=\"head\"").unwrap() < start);
    // A child board, and a board without child boards, show no rows.
    for path in ["/ai", "/daily"] {
        let page = site.get(path, None).await;
        assert_eq!(page.status, StatusCode::OK, "{path}");
        assert!(!page.body.contains("block--rows"), "{path}: {}", page.body);
    }
    site.services.cleanup().await.unwrap();
}

/// The presence the online-status module asks for (docs/skins.md, "Behavior modules"): the members among the ids who
/// are online and whose space the visitor may see, private and not stored; malformed or too many ids are refused.
#[tokio::test]
async fn presence_names_the_online_members_whose_space_the_visitor_may_see() {
    let site = Site::new(true).await;
    let first = site
        .scalar("SELECT MIN(uid) FROM gonof_common_member WHERE username LIKE 'tester-%'")
        .await;
    let (public, members, private) = (first, first + 1, first + 2);
    let offline = site
        .scalar("SELECT MIN(uid) FROM gonof_common_member WHERE username NOT LIKE 'tester-%'")
        .await;
    site.execute(&format!(
        "UPDATE gonof_common_member SET space_visibility='members' WHERE uid={members}"
    ))
    .await;
    site.execute(&format!(
        "UPDATE gonof_common_member SET space_visibility='private' WHERE uid={private}"
    ))
    .await;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    for uid in [public, members, private] {
        site.execute(&format!(
            "INSERT INTO gonof_common_session (sid, uid, lastactivity, client_ip) VALUES ('presence-{uid}', {uid}, {now}, '')"
        ))
        .await;
    }
    let path = format!("/api/presence?uids={public},{members},{private},{offline}");
    let visitor = site.get(&path, None).await;
    assert_eq!(visitor.status, StatusCode::OK);
    assert_eq!(
        visitor.header(axum::http::header::CACHE_CONTROL),
        "private, no-store"
    );
    assert_eq!(visitor.json(), json!({"online": [public]}));
    // The member is the private one: their own space counts, and members' spaces open to them.
    let member = site.get(&path, Some(&site.member)).await;
    assert_eq!(member.json(), json!({"online": [public, members, private]}));
    // A frozen account is not named.
    site.execute(&format!(
        "UPDATE gonof_common_member SET freeze=1 WHERE uid={public}"
    ))
    .await;
    assert_eq!(site.get(&path, None).await.json(), json!({"online": []}));

    assert_eq!(
        site.get("/api/presence", None).await.json(),
        json!({"online": []})
    );
    for bad in [
        "/api/presence?uids=1,x".to_owned(),
        "/api/presence?uids=0".to_owned(),
        format!(
            "/api/presence?uids={}",
            (1..=51)
                .map(|uid| uid.to_string())
                .collect::<Vec<_>>()
                .join(",")
        ),
    ] {
        assert_eq!(
            site.get(&bad, None).await.status,
            StatusCode::BAD_REQUEST,
            "{bad}"
        );
    }
    site.services.cleanup().await.unwrap();
}

/// The rail-expand module keeps the reader's choice in a cookie, and the server writes it on `<html>` (docs/skins.md,
/// "Frame"): every page opens at the width the reader chose, also one that loads no modules, and only under a skin
/// that turns the module on.
#[tokio::test]
async fn the_server_writes_the_width_the_reader_chose_for_the_rail() {
    let site = Site::new(true).await;
    use_skin(
        &site,
        "rails-wide",
        &format!("{RAIL}\n[behaviors]\nenabled = [\"rail-expand\"]\n"),
    )
    .await;
    let home = site.get("/", None).await;
    let open = "<meta name=\"gonof-rail-cookie\" content=\"";
    let at = home.body.find(open).expect("the cookie's name") + open.len();
    let name = home.body[at..at + home.body[at..].find('"').unwrap()].to_owned();
    assert!(name.starts_with("gonof_rail"), "{name}");
    assert!(!home.body.contains(" data-rail-expanded"), "{}", home.body);
    let wide = format!("{name}=wide");
    for path in ["/", "/thread-103", "/login"] {
        let page = site.get_with(path, None, &[("cookie", &wide)]).await;
        assert_eq!(page.status, StatusCode::OK, "{path}");
        assert!(
            page.body.contains(" data-rail-expanded>"),
            "{path}: {}",
            page.body
        );
    }
    // The sign-in page loads no modules, and keeps the width all the same.
    let login = site.get_with("/login", None, &[("cookie", &wide)]).await;
    assert!(!login.body.contains(" data-behaviors="), "{}", login.body);
    // Any other value is the narrow rail.
    let narrow = site
        .get_with("/", None, &[("cookie", &format!("{name}=yes"))])
        .await;
    assert!(!narrow.body.contains(" data-rail-expanded"));
    // A skin without the module has neither the cookie's name nor the width.
    use_skin(&site, "rails-narrow", RAIL).await;
    let plain = site.get_with("/", None, &[("cookie", &wide)]).await;
    assert!(
        !plain.body.contains(" data-rail-expanded") && !plain.body.contains("gonof-rail-cookie"),
        "{}",
        plain.body
    );
    site.services.cleanup().await.unwrap();
}

/// A wide banner beside side navigation spans the side column too (docs/skins.md, "Page head banner"): the frame's grid
/// gets the band as its first row and the page's content its own wrapper for the second. A board page's band carries
/// its board, as does the side navigation's new-thread button there ("Board colors and glyphs").
#[tokio::test]
async fn a_wide_banner_spans_the_side_column() {
    let site = Site::new(true).await;
    use_skin(
        &site,
        "bandwide",
        &SIDE.replace(
            "header_boards = false",
            "header_boards = false\npage_head = \"wide\"",
        ),
    )
    .await;
    let fid = site
        .scalar("SELECT fid FROM gonof_forum_forum WHERE slug='showcase'")
        .await;
    let board = site.get("/showcase", None).await;
    assert_eq!(board.status, StatusCode::OK);
    assert!(
        board
            .body
            .contains("<div class=\"site-frame container site-frame--wide\">"),
        "{}",
        board.body
    );
    assert!(board.body.contains(&format!(
        "<main class=\"site-main site-frame__main site-main--hero\" id=\"main\" tabindex=\"-1\">\n<div class=\"page-hero\" data-board=\"{fid}\"><div class=\"page-hero__inner\"><div class=\"page-head page-head--banner\">"
    )));
    assert!(
        board
            .body
            .contains("</div></div></div>\n<div class=\"site-frame__content\">")
    );
    assert_eq!(board.body.matches("<h1").count(), 1);
    assert!(side_nav(&board.body).contains(&format!(
        "href=\"/new/showcase\" hx-boost=\"false\" data-board=\"{fid}\">"
    )));
    // A page without head blocks keeps the plain frame, and its new-thread button names no board.
    let home = site.get("/", None).await;
    assert!(home.body.contains("<div class=\"site-frame container\">"));
    assert!(!home.body.contains("site-frame__content") && !home.body.contains("page-hero"));
    assert!(side_nav(&home.body).contains("href=\"/new\" hx-boost=\"false\">"));
    // Under the top navigation a wide banner is the plain one.
    use_skin(
        &site,
        "bandtop",
        "[frame]\npage_head = \"wide\"\n[layout]\n\"page.head.home\" = [{ id = \"hello\", source = \"markdown\", body = { en = \"Hello\" } }]\n",
    )
    .await;
    let home = site.get("/", None).await;
    assert!(home.body.contains("<main class=\"site-main site-main--hero\" id=\"main\" tabindex=\"-1\">\n<div class=\"page-hero\"><div class=\"page-hero__inner container\">"));
    site.services.cleanup().await.unwrap();
}

/// A skin may leave the side column out of thread pages (docs/skins.md, "Side navigation"): they keep the side
/// navigation's header and say so on `<html>`, and other pages keep the column.
#[tokio::test]
async fn thread_pages_may_leave_the_side_column_out() {
    let site = Site::new(true).await;
    use_skin(
        &site,
        "folded",
        &SIDE.replace(
            "header_boards = false",
            "header_boards = false\nthread_side_nav = false",
        ),
    )
    .await;
    let thread = site.get("/thread-103", None).await;
    assert_eq!(thread.status, StatusCode::OK);
    let tag = &thread.body[thread.body.find("<html").unwrap()..];
    let tag = &tag[..tag.find('>').unwrap()];
    assert!(
        tag.contains(" data-nav=\"side\"")
            && tag.contains(" data-header-boards=\"false\"")
            && tag.contains(" data-side-folded"),
        "{tag}"
    );
    assert!(!thread.body.contains("data-side-nav"), "{}", thread.body);
    assert!(
        thread
            .body
            .contains("<main class=\"container site-main\" id=\"main\" tabindex=\"-1\">")
    );
    // The drawer still lists the boards.
    assert!(thread.body.contains("<details class=\"mobile-nav\">"));
    assert!(thread.body.contains("href=\"/showcase\""));
    for path in ["/", "/showcase", "/forums"] {
        let page = site.get(path, None).await;
        assert!(page.body.contains("data-side-nav"), "{path}");
        assert!(!page.body.contains(" data-side-folded"), "{path}");
    }
    site.services.cleanup().await.unwrap();
}

/// The phone header (docs/skins.md, "Phone header"): the page's title, a second search form with its own field id and
/// a new-thread button, written beside the standard header.
#[tokio::test]
async fn the_phone_header_shows_the_pages_title() {
    let site = Site::new(true).await;
    use_skin(&site, "phone", "[frame]\nphone_header = \"title\"\n").await;
    let home = site.get("/", None).await;
    assert!(home.body.contains(" data-phone-header=\"title\""));
    assert!(
        home.body
            .contains("<p class=\"masthead__title\" aria-hidden=\"true\">All threads</p>"),
        "{}",
        home.body
    );
    assert!(home.body.contains("id=\"site-search\" type=\"search\""));
    assert!(
        home.body
            .contains("id=\"site-search-phone\" type=\"search\"")
    );
    assert!(
        home.body
            .contains("<label class=\"sr-only\" for=\"site-search-phone\">")
    );
    assert!(
        home.body
            .contains("<a class=\"masthead__compose\" data-compose-entry href=\"/new\"")
    );
    let board = site.get("/showcase", None).await;
    assert!(
        board
            .body
            .contains("<a class=\"masthead__compose\" data-compose-entry href=\"/new/showcase\"")
    );
    let thread = site.get("/thread-103", None).await;
    assert!(
        thread
            .body
            .contains("<p class=\"masthead__title\" aria-hidden=\"true\">")
    );
    // The back button: a thread page to its board, a top-level board to the home page; none on the home page.
    let slug = gono_forum_web::db::query_scalar::<String>(
        "SELECT f.slug FROM gonof_forum_forum f JOIN gonof_forum_thread t ON t.fid=f.fid WHERE t.tid=103",
    )
    .fetch_one(site.db().executor())
    .await
    .unwrap();
    assert!(
        thread.body.contains(&format!(
            "<a class=\"masthead__back\" href=\"/{slug}\" aria-label=\"Back\""
        )),
        "{}",
        thread.body
    );
    assert!(
        board
            .body
            .contains("<a class=\"masthead__back\" href=\"/\" aria-label=\"Back\"")
    );
    assert!(!home.body.contains("masthead__back"));
    // Without the option the header has none of them.
    use_skin(&site, "brand", "").await;
    let home = site.get("/", None).await;
    assert!(!home.body.contains("masthead__title") && !home.body.contains("site-search-phone"));
    assert!(!home.body.contains("masthead__compose") && !home.body.contains("data-phone-header"));
    assert!(!home.body.contains("masthead__back"));
    // A member's name in view beside the avatar is an optional element of every header.
    let member = site.get("/", Some(&site.member)).await;
    assert!(member.body.contains(
        "<span class=\"account-nav__name\" aria-hidden=\"true\" data-optional>tester-3</span>"
    ));
    site.services.cleanup().await.unwrap();
}

/// The hero-dismiss module keeps the closed welcome's key in a cookie, and the server leaves that welcome out
/// (docs/skins.md, "Behavior modules"): a welcome with other words shows again, and a skin without the module ignores
/// the cookie.
#[tokio::test]
async fn a_closed_welcome_stays_closed_until_its_words_change() {
    let site = Site::new(true).await;
    let welcome =
        "[layout]\n\"page.head.home\" = [{ id = \"welcome\", source = \"site-intro\" }]\n";
    use_skin(
        &site,
        "welcome",
        &format!(
            "[frame]\npage_head = \"banner\"\n{welcome}[behaviors]\nenabled = [\"hero-dismiss\"]\n"
        ),
    )
    .await;
    let home = site.get("/", None).await;
    let open = "<meta name=\"gonof-hero-cookie\" content=\"";
    let at = home.body.find(open).expect("the cookie's name") + open.len();
    let name = home.body[at..at + home.body[at..].find('"').unwrap()].to_owned();
    assert!(name.starts_with("gonof_hero"), "{name}");
    let open = "data-hero-key=\"";
    let at = home.body.find(open).expect("the welcome's key") + open.len();
    let key = home.body[at..at + home.body[at..].find('"').unwrap()].to_owned();
    assert_eq!(key.len(), 12);
    assert!(key.bytes().all(|b| b.is_ascii_hexdigit()));
    let closed = site
        .get_with("/", None, &[("cookie", &format!("{name}={key}"))])
        .await;
    assert_eq!(closed.status, StatusCode::OK);
    assert!(
        !closed.body.contains("data-block=\"welcome\""),
        "{}",
        closed.body
    );
    assert!(!closed.body.contains("page-hero"));
    // Other words, another key: the welcome is back.
    test_support::set_setting(site.db(), "settings.site.description", "New words")
        .await
        .unwrap();
    site.services.global.refresh_all().await.unwrap();
    let changed = site
        .get_with("/", None, &[("cookie", &format!("{name}={key}"))])
        .await;
    assert!(changed.body.contains("data-block=\"welcome\""));
    assert!(!changed.body.contains(&format!("data-hero-key=\"{key}\"")));
    // A skin without the module shows the welcome whatever the cookie says.
    use_skin(
        &site,
        "welcome-plain",
        &format!("[frame]\npage_head = \"banner\"\n{welcome}"),
    )
    .await;
    let open = "data-hero-key=\"";
    let plain = site.get("/", None).await;
    let at = plain.body.find(open).unwrap() + open.len();
    let key = plain.body[at..at + plain.body[at..].find('"').unwrap()].to_owned();
    let kept = site
        .get_with("/", None, &[("cookie", &format!("{name}={key}"))])
        .await;
    assert!(kept.body.contains("data-block=\"welcome\""));
    assert!(!kept.body.contains("gonof-hero-cookie"));
    site.services.cleanup().await.unwrap();
}

/// Who liked a post, for the likers module (docs/skins.md, "Behavior modules"): members only, posts they may read,
/// likers whose space they may see and whom they have not blocked, at most three named; the total counts every like.
#[tokio::test]
async fn likers_names_the_members_who_liked_a_post() {
    let site = Site::new(true).await;
    let viewer = site
        .scalar("SELECT uid FROM gonof_common_member WHERE username='tester-3'")
        .await;
    let likers: Vec<i64> = gono_forum_web::db::query_scalar(
        "SELECT uid FROM gonof_common_member WHERE username NOT LIKE 'tester-%' AND account_state='active' AND space_visibility='public' ORDER BY uid LIMIT 4",
    )
    .fetch_all(site.db().executor())
    .await
    .unwrap();
    assert_eq!(likers.len(), 4);
    let (public, private, blocked, extra) = (likers[0], likers[1], likers[2], likers[3]);
    site.execute(&format!(
        "UPDATE gonof_common_member SET space_visibility='private' WHERE uid={private}"
    ))
    .await;
    site.execute(&format!(
        "INSERT INTO gonof_home_member_block (uid, blocked_uid, dateline) VALUES ({viewer}, {blocked}, 1)"
    ))
    .await;
    let pid = site
        .scalar("SELECT pid FROM gonof_forum_post WHERE tid=103 AND first=1")
        .await;
    // Only these likes, the newest last.
    site.execute(&format!(
        "DELETE FROM gonof_forum_post_reaction WHERE pid={pid}"
    ))
    .await;
    for (at, uid) in [public, private, blocked, extra].into_iter().enumerate() {
        site.execute(&format!(
            "INSERT INTO gonof_forum_post_reaction (pid, uid, dateline) VALUES ({pid}, {uid}, {})",
            1_000 + at
        ))
        .await;
    }
    site.execute(&format!(
        "UPDATE gonof_forum_post SET reactions=7 WHERE pid={pid}"
    ))
    .await;
    let total = site
        .scalar(&format!(
            "SELECT reactions FROM gonof_forum_post WHERE pid={pid}"
        ))
        .await;
    let path = format!("/api/likers?pids={pid}");
    assert_eq!(site.get(&path, None).await.status, StatusCode::UNAUTHORIZED);
    let answer = site.get(&path, Some(&site.member)).await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(
        answer.header(axum::http::header::CACHE_CONTROL),
        "private, no-store"
    );
    // The newest first; the private space and the blocked member are left out of the names.
    assert_eq!(
        answer.json(),
        json!({"likers": {pid.to_string(): {"total": total, "names": [
            {"name": db_name(&site, extra).await, "href": format!("/space/{extra}")},
            {"name": db_name(&site, public).await, "href": format!("/space/{public}")},
        ]}}})
    );
    // A post the member may not read, or without likes, is left out.
    site.execute(&format!(
        "UPDATE gonof_forum_post SET invisible=-1 WHERE pid={pid}"
    ))
    .await;
    assert_eq!(
        site.get(&path, Some(&site.member)).await.json(),
        json!({"likers": {}})
    );
    for bad in [
        "/api/likers?pids=1,x".to_owned(),
        "/api/likers?pids=0".to_owned(),
        format!(
            "/api/likers?pids={}",
            (1..=51)
                .map(|pid| pid.to_string())
                .collect::<Vec<_>>()
                .join(",")
        ),
    ] {
        assert_eq!(
            site.get(&bad, Some(&site.member)).await.status,
            StatusCode::BAD_REQUEST,
            "{bad}"
        );
    }
    site.services.cleanup().await.unwrap();
}

async fn db_name(site: &Site, uid: i64) -> String {
    gono_forum_web::db::query_scalar::<String>(&format!(
        "SELECT username FROM gonof_common_member WHERE uid={uid}"
    ))
    .fetch_one(site.db().executor())
    .await
    .unwrap()
}

/// Under a skin whose page head is a band, a member's space puts the member's head into the band (docs/skins.md, "Page
/// head banner"); otherwise it stays at the top of the main column.
#[tokio::test]
async fn a_members_head_opens_the_band() {
    let site = Site::new(true).await;
    let uid = site
        .scalar("SELECT uid FROM gonof_common_member WHERE username='tester-1'")
        .await;
    let path = format!("/space/{uid}");
    let page = site.get(&path, None).await;
    assert_eq!(page.status, StatusCode::OK);
    assert_eq!(page.body.matches("data-profile-head").count(), 1);
    assert!(!page.body.contains("page-hero"));
    assert!(page.body.find("data-profile-head").unwrap() > page.body.find("layout__main").unwrap());
    use_skin(
        &site,
        "bandmember",
        &SIDE.replace(
            "header_boards = false",
            "header_boards = false\npage_head = \"wide\"",
        ),
    )
    .await;
    let page = site.get(&path, None).await;
    assert_eq!(page.status, StatusCode::OK);
    assert!(
        page.body
            .contains("<div class=\"site-frame container site-frame--wide\">")
    );
    let band = &page.body[page.body.find("<div class=\"page-hero\">").expect("a band")..];
    let band = &band[..band.find("<div class=\"site-frame__content\">").unwrap()];
    assert!(
        band.contains("<section class=\"panel profile__head\" data-profile-head>"),
        "{band}"
    );
    assert!(band.contains("<h1 class=\"person__name\""));
    assert_eq!(page.body.matches("data-profile-head").count(), 1);
    assert_eq!(page.body.matches("<h1").count(), 1);
    site.services.cleanup().await.unwrap();
}

/// Who replied to a post, for the repliers module (docs/skins.md, "Behavior modules"): visitors too, posts they may
/// read, each member counted once, at most three named with a link to their reply, a member's blocks applied.
#[tokio::test]
async fn repliers_names_the_members_who_replied_to_a_post() {
    let site = Site::new(true).await;
    // A live post of the fixture that live replies answer.
    let pid = site
        .scalar(
            "SELECT p.pid FROM gonof_forum_post p WHERE p.invisible=0 AND p.deleted_at=0 AND p.root_invisible=0 AND EXISTS (SELECT 1 FROM gonof_forum_post r JOIN gonof_common_member m ON m.uid=r.authorid WHERE r.reply_to_pid=p.pid AND r.invisible=0 AND r.deleted_at=0 AND r.root_invisible=0 AND m.account_state='active') ORDER BY p.pid LIMIT 1",
        )
        .await;
    let total = site
        .scalar(&format!(
            "SELECT COUNT(DISTINCT authorid) FROM gonof_forum_post WHERE reply_to_pid={pid} AND authorid IS NOT NULL AND invisible=0 AND deleted_at=0 AND erased_at=0 AND root_invisible=0"
        ))
        .await;
    let path = format!("/api/repliers?pids={pid}");
    let visitor = site.get(&path, None).await;
    assert_eq!(visitor.status, StatusCode::OK);
    assert_eq!(
        visitor.header(axum::http::header::CACHE_CONTROL),
        "private, no-store"
    );
    let answer = visitor.json();
    let entry = &answer["repliers"][pid.to_string()];
    assert_eq!(entry["total"], total, "{answer}");
    let names = entry["names"].as_array().unwrap();
    assert!(!names.is_empty() && names.len() <= 3, "{answer}");
    for name in names {
        let href = name["href"].as_str().unwrap();
        let reply: i64 = href.trim_start_matches("/posts/").parse().unwrap();
        assert_eq!(
            site.scalar(&format!(
                "SELECT reply_to_pid FROM gonof_forum_post WHERE pid={reply}"
            ))
            .await,
            pid
        );
    }
    // A member who blocked the first named replier does not get that name.
    let first = names[0]["name"].as_str().unwrap().to_owned();
    let first_uid = site
        .scalar(&format!(
            "SELECT uid FROM gonof_common_member WHERE username='{first}'"
        ))
        .await;
    let viewer = site
        .scalar("SELECT uid FROM gonof_common_member WHERE username='tester-3'")
        .await;
    site.execute(&format!(
        "INSERT INTO gonof_home_member_block (uid, blocked_uid, dateline) VALUES ({viewer}, {first_uid}, 1)"
    ))
    .await;
    let member = site.get(&path, Some(&site.member)).await.json();
    let names = member["repliers"][pid.to_string()]["names"]
        .as_array()
        .unwrap()
        .iter()
        .map(|name| name["name"].as_str().unwrap().to_owned())
        .collect::<Vec<_>>();
    assert!(!names.contains(&first), "{member}");
    assert_eq!(member["repliers"][pid.to_string()]["total"], total);
    // A post the visitor may not read is left out.
    site.execute(&format!(
        "UPDATE gonof_forum_post SET invisible=-1 WHERE pid={pid}"
    ))
    .await;
    assert_eq!(site.get(&path, None).await.json(), json!({"repliers": {}}));
    for bad in [
        "/api/repliers?pids=x".to_owned(),
        "/api/repliers?pids=0".to_owned(),
    ] {
        assert_eq!(
            site.get(&bad, None).await.status,
            StatusCode::BAD_REQUEST,
            "{bad}"
        );
    }
    site.services.cleanup().await.unwrap();
}

/// Search suggestions (docs/skins.md, "Behavior modules"): the first threads of thread search and the first members
/// of member search for the words, nothing for words too short, and the address of the full search.
#[tokio::test]
async fn suggestions_list_the_first_threads_and_members() {
    let site = Site::new(true).await;
    let answer = site.get("/api/suggest?q=Rust", None).await;
    assert_eq!(answer.status, StatusCode::OK);
    let answer = answer.json();
    let threads = answer["threads"].as_array().unwrap();
    assert!(!threads.is_empty() && threads.len() <= 5, "{answer}");
    for thread in threads {
        assert!(
            thread["title"]
                .as_str()
                .unwrap()
                .to_lowercase()
                .contains("rust"),
            "{thread}"
        );
        assert!(thread["href"].as_str().unwrap().starts_with("/thread-"));
    }
    assert_eq!(answer["all"], "/search?q=Rust");
    // The first one is on the search page too, the words marked in its title.
    let search = site.get("/search?q=Rust", None).await;
    let unmarked = search.body.replace("<mark>", "").replace("</mark>", "");
    assert!(unmarked.contains(threads[0]["title"].as_str().unwrap()));
    assert!(search.body.contains("<mark>Rust</mark>"));
    let members = site.get("/api/suggest?q=tester", None).await.json();
    let names: Vec<&str> = members["members"]
        .as_array()
        .unwrap()
        .iter()
        .map(|member| member["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["tester-1", "tester-2", "tester-3"], "{members}");
    assert!(
        members["members"][0]["href"]
            .as_str()
            .unwrap()
            .starts_with("/space/")
    );
    assert_eq!(
        site.get("/api/suggest?q=R", None).await.json(),
        json!({"threads": [], "members": [], "all": ""})
    );
    let long = format!("/api/suggest?q={}", "a".repeat(301));
    assert_eq!(site.get(&long, None).await.status, StatusCode::BAD_REQUEST);
    site.services.cleanup().await.unwrap();
}

//! The built-in Harbor skin (docs/skins.md, "Built-in skins") through the real application: chosen for the site, the
//! home page opens with the welcome band of its site-intro block, board pages keep the board head as their band, both
//! across the side column, the lists have no aside, thread pages leave the side column out and keep the Reply button
//! over the timeline, and the forum directory names each board's latest thread.
#[path = "support/site.rs"]
mod site;

use axum::http::StatusCode;
use gono_forum_web::test_support;
use serde_json::json;
use site::Site;

/// The page's banner: from the band to the list page under it (`home/index.html`).
fn banner(html: &str) -> &str {
    let start = html.find("<div class=\"page-hero\"").expect("a banner");
    &html[start..start + html[start..].find("<div class=\"listing\">").unwrap()]
}

#[tokio::test]
async fn harbor_opens_the_home_page_with_a_welcome_band() {
    let site = Site::new(true).await;
    test_support::set_setting(
        site.db(),
        "settings.layout.body",
        &json!({"v": 1, "skin": "harbor"}).to_string(),
    )
    .await
    .unwrap();
    test_support::set_setting(site.db(), "settings.site.name", "Harbor Side")
        .await
        .unwrap();
    test_support::set_setting(site.db(), "settings.site.description", "Boats and nets")
        .await
        .unwrap();
    site.services.global.refresh_all().await.unwrap();

    let home = site.get("/", None).await;
    assert_eq!(home.status, StatusCode::OK);
    assert!(home.body.contains("data-skin=\"harbor\""));
    let band = banner(&home.body);
    assert!(
        band.contains(
            "class=\"site-intro block block--site-intro block--head\" data-block=\"welcome\""
        ),
        "{band}"
    );
    assert!(band.contains(">Harbor Side</p>"), "{band}");
    assert!(band.contains(">Boats and nets</p>"), "{band}");
    // The band brings no heading: the home page keeps its own.
    assert!(!band.contains("<h1"), "{band}");
    let aside_start = home.body.find("<aside class=\"layout__aside\"").unwrap();
    let aside =
        &home.body[aside_start..aside_start + home.body[aside_start..].find("</aside>").unwrap()];
    assert!(!aside.contains("data-block=\""), "{aside}");

    // Board pages show their board head in the band instead.
    let board = site.get("/showcase", None).await;
    assert_eq!(board.status, StatusCode::OK);
    let band = banner(&board.body);
    assert!(band.contains("board-head"), "{band}");
    assert!(!band.contains("data-block=\"welcome\""), "{band}");
    site.services.cleanup().await.unwrap();
}

#[tokio::test]
async fn harbor_spans_its_bands_and_gives_threads_the_page() {
    let site = Site::new(true).await;
    test_support::set_setting(
        site.db(),
        "settings.layout.body",
        &json!({"v": 1, "skin": "harbor"}).to_string(),
    )
    .await
    .unwrap();
    site.services.global.refresh_all().await.unwrap();

    let home = site.get("/", None).await;
    assert!(
        home.body
            .contains("<div class=\"site-frame container site-frame--wide\">")
    );
    assert!(home.body.contains(" data-phone-header=\"title\""));
    assert!(home.body.contains("<meta name=\"gonof-hero-cookie\""));
    for module in [
        "list-menus",
        "infinite-scroll",
        "hero-dismiss",
        "share",
        "likers",
    ] {
        assert!(
            home.body.contains(&format!("behaviors/{module}.js")),
            "{module}"
        );
    }
    // A pinned thread shows the start of its opening post; others do not.
    let pinned = site
        .scalar("SELECT COUNT(*) FROM gonof_forum_thread WHERE displayorder > 0 AND opening_summary <> ''")
        .await;
    assert!(pinned > 0);
    assert!(
        home.body
            .contains("<p class=\"row-opening-excerpt\" data-optional>")
    );
    let excerpts = home.body.matches("row-opening-excerpt").count();
    assert!(
        excerpts >= 1 && excerpts <= home.body.matches("rows__item--pinned").count(),
        "{}",
        home.body
    );

    let fid = site
        .scalar("SELECT fid FROM gonof_forum_forum WHERE slug='showcase'")
        .await;
    let board = site.get("/showcase", None).await;
    assert!(
        board
            .body
            .contains(&format!("<div class=\"page-hero\" data-board=\"{fid}\">"))
    );
    assert!(
        board
            .body
            .contains(&format!("data-board=\"{fid}\">New thread</a>"))
    );

    let thread = site.get("/thread-103", None).await;
    assert_eq!(thread.status, StatusCode::OK);
    assert!(thread.body.contains(" data-side-folded"));
    assert!(!thread.body.contains("data-side-nav"));
    let aside_start = thread.body.find("<aside class=\"layout__aside\"").unwrap();
    let aside = &thread.body
        [aside_start..aside_start + thread.body[aside_start..].find("</aside>").unwrap()];
    assert!(aside.contains("data-block=\"reply\""), "{aside}");
    assert!(aside.contains("data-block=\"outline\""), "{aside}");
    assert!(!aside.contains("member-card"), "{aside}");

    // The forum directory names each top-level board's latest thread.
    let forums = site.get("/forums", None).await;
    assert_eq!(forums.status, StatusCode::OK);
    let tops = site
        .scalar("SELECT COUNT(*) FROM gonof_forum_forum WHERE parent_fid IS NULL AND status=1 AND visibility='public' AND EXISTS (SELECT 1 FROM gonof_forum_thread t WHERE t.family_fid = gonof_forum_forum.fid AND t.displayorder >= 0 AND t.visibility='public')")
        .await;
    assert!(tops > 0);
    assert_eq!(
        forums
            .body
            .matches("<p class=\"row-latest\" data-optional>")
            .count() as i64,
        tops,
        "{}",
        forums.body
    );
    site.services.cleanup().await.unwrap();
}

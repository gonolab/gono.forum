//! The built-in Harbor skin (docs/skins.md, "Built-in skins") through the real application: chosen for the site, the
//! home page opens with the welcome band of its site-intro block, board pages keep the board head as their band, and
//! the lists have no aside.
#[path = "support/site.rs"]
mod site;

use axum::http::StatusCode;
use gono_forum_web::test_support;
use serde_json::json;
use site::Site;

/// The page's banner: from the band to the list page under it (`home/index.html`).
fn banner(html: &str) -> &str {
    let start = html.find("<div class=\"page-hero\">").expect("a banner");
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

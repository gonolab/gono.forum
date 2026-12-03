//! Skins (docs/skins.md) through the real application: the three sources and their priority, the stylesheet
//! endpoint, importing with confirmed warnings, choosing for the site and for a domain, deleting, falling back to the
//! built-in default when a choice cannot be used, the administrator's preview and what it keeps out of shared caches,
//! the member's personal style in its cascade layer, seed colors for the site and for a domain, and who may do what.
//!
//! The imported and instance skins are the Ruled test fixture (tests/fixtures/skins/ruled), which passes the safety
//! rules and breaks several style rules, so it imports with warnings.
#[path = "support/http_auth.rs"]
mod http_auth;

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use gono_forum_web::{
    db::{self, Database},
    identity, project_root, router, skins,
    test_support::{self, TEST_SITE_URL, TestFixture},
};
use http_body_util::BodyExt;
use std::path::PathBuf;
use tower::ServiceExt;

const OTHER: &str = "http://other.test:58833";

struct Site {
    services: TestFixture,
    app: Router,
    root: PathBuf,
    admin: (String, String),
    moderator: (String, String),
    member: (String, String),
}

struct Answer {
    status: StatusCode,
    html: String,
    location: String,
    cache: String,
    cookies: Vec<String>,
}

fn ruled_dir() -> PathBuf {
    project_root().join("tests/fixtures/skins/ruled")
}

fn ruled_pack() -> String {
    let (draft, _) = skins::read_dir(&ruled_dir()).expect("the fixture reads");
    skins::pack(&draft)
}

fn copy_dir(from: &std::path::Path, to: &std::path::Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let target = to.join(path.file_name().unwrap());
        if path.is_dir() {
            copy_dir(&path, &target);
        } else {
            std::fs::copy(&path, &target).unwrap();
        }
    }
}

async fn execute(db: &Database, sql: &str) {
    db::query(sql).execute(db.executor()).await.unwrap();
}

async fn ruled_column(db: &Database, column: &str) -> String {
    db::query_scalar(&format!(
        "SELECT {column} FROM gonof_common_skin WHERE skin_id='ruled'"
    ))
    .fetch_one(db.executor())
    .await
    .unwrap()
}

async fn scalar(db: &Database, sql: &str) -> i64 {
    db::query_scalar(sql)
        .fetch_one(db.executor())
        .await
        .unwrap()
}

impl Site {
    /// A site with an administrator (uid 1), a moderator (uid 2) and a member (uid 3). `instance` lists skin
    /// directories to put under `$GONOF_HOME/skins/` before the application reads them.
    async fn new(instance: &[(&str, &std::path::Path)]) -> Self {
        let services = TestFixture::migrated().await.unwrap();
        let root = services.root.clone();
        let db = services.db.clone();
        for (id, from) in instance {
            copy_dir(from, &root.join("skins").join(id));
        }
        for (uid, role) in [(1, 1), (2, 3), (3, 0)] {
            db::query("INSERT INTO gonof_common_member(uid,username,password,email,emailstatus,adminid,regdate) VALUES(?,?,'password-hash',?,1,?,1)")
                .bind(uid)
                .bind(format!("skinner-{uid}"))
                .bind(format!("skinner-{uid}@example.test"))
                .bind(role)
                .execute(db.executor())
                .await
                .unwrap();
        }
        let identity = identity::Identity::new(
            db.clone(),
            services.config.identity.clone(),
            root.clone(),
            test_support::detached_global(),
        );
        let mut grants = Vec::new();
        for uid in [1, 2, 3] {
            let grant = http_auth::login(&identity, &db, uid).await;
            grants.push((grant.session_token, grant.csrf_token));
        }
        let app = router::build_with_global(
            services.config.clone(),
            &root,
            db,
            services.cache.clone(),
            services.global.clone(),
        );
        Self {
            services,
            app,
            root,
            member: grants.pop().unwrap(),
            moderator: grants.pop().unwrap(),
            admin: grants.pop().unwrap(),
        }
    }

    fn db(&self) -> &Database {
        &self.services.db
    }

    async fn send(&self, request: Request<Body>) -> Answer {
        let response = self.app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let header_text = |name| {
            response
                .headers()
                .get(name)
                .map(|value: &header::HeaderValue| value.to_str().unwrap().to_owned())
                .unwrap_or_default()
        };
        let location = header_text(header::LOCATION);
        let cache = header_text(header::CACHE_CONTROL);
        let cookies = response
            .headers()
            .get_all(header::SET_COOKIE)
            .iter()
            .map(|value| value.to_str().unwrap().to_owned())
            .collect();
        let html = String::from_utf8(
            response
                .into_body()
                .collect()
                .await
                .unwrap()
                .to_bytes()
                .to_vec(),
        )
        .unwrap();
        Answer {
            status,
            html,
            location,
            cache,
            cookies,
        }
    }

    fn base(
        origin: &str,
        method: &str,
        path: &str,
        cookies: &[String],
    ) -> axum::http::request::Builder {
        let mut request = Request::builder()
            .method(method)
            .uri(path)
            .header(header::HOST, test_support::host_of(origin));
        if !cookies.is_empty() {
            request = request.header(header::COOKIE, cookies.join("; "));
        }
        if method == "POST" {
            request = request.header(header::ORIGIN, origin);
        }
        request
    }

    async fn get_on(&self, origin: &str, path: &str, cookies: &[String]) -> Answer {
        let request = Self::base(origin, "GET", path, cookies)
            .body(Body::empty())
            .unwrap();
        self.send(request).await
    }

    async fn get(&self, path: &str, session: Option<&(String, String)>) -> Answer {
        let cookies: Vec<String> = session
            .map(|(token, _)| vec![format!("gonof_session__port58833={token}")])
            .unwrap_or_default();
        self.get_on(TEST_SITE_URL, path, &cookies).await
    }

    async fn post_with(
        &self,
        path: &str,
        session: &(String, String),
        extra_cookies: &[String],
        fields: &[(&str, &str)],
    ) -> Answer {
        let mut cookies = vec![format!("gonof_session__port58833={}", session.0)];
        cookies.extend(extra_cookies.iter().cloned());
        let mut all: Vec<(&str, &str)> = vec![("_csrf", session.1.as_str())];
        all.extend_from_slice(fields);
        let body = url::form_urlencoded::Serializer::new(String::new())
            .extend_pairs(all)
            .finish();
        let request = Self::base(TEST_SITE_URL, "POST", path, &cookies)
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(Body::from(body))
            .unwrap();
        self.send(request).await
    }

    async fn post(
        &self,
        path: &str,
        session: &(String, String),
        fields: &[(&str, &str)],
    ) -> Answer {
        self.post_with(path, session, &[], fields).await
    }

    /// Uploads a pack the way the import form does: the token first, then the file.
    async fn upload(&self, session: &(String, String), pack: &str) -> Answer {
        let boundary = "gonof-skin-boundary";
        let body = format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"_csrf\"\r\n\r\n{}\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"pack\"; filename=\"ruled.skin.json\"\r\nContent-Type: application/json\r\n\r\n{pack}\r\n--{boundary}--\r\n",
            session.1
        );
        let request = Self::base(
            TEST_SITE_URL,
            "POST",
            "/manage/skins/import",
            &[format!("gonof_session__port58833={}", session.0)],
        )
        .header(
            header::CONTENT_TYPE,
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(Body::from(body))
        .unwrap();
        self.send(request).await
    }

    /// Imports the Ruled fixture through the upload and the confirmation of its warnings.
    async fn import_ruled(&self) {
        self.import_pack(&ruled_pack()).await;
    }

    /// Imports a pack with warnings through the upload and its confirmation.
    async fn import_pack(&self, pack: &str) {
        let answer = self.upload(&self.admin, pack).await;
        assert_eq!(answer.status, StatusCode::OK, "{}", answer.html);
        assert!(answer.html.contains("data-skin-confirm"), "{}", answer.html);
        let replaces = hidden(&answer.html, "replaces");
        // The hash of the row it replaces (none for a new id).
        let replaces_hash = if answer.html.contains("name=\"replaces_hash\"") {
            hidden(&answer.html, "replaces_hash")
        } else {
            String::new()
        };
        let digest = hidden(&answer.html, "digest");
        let pack = hidden(&answer.html, "pack");
        let done = self
            .post(
                "/manage/skins/import/confirm",
                &self.admin,
                &[
                    ("replaces", &replaces),
                    ("replaces_hash", &replaces_hash),
                    ("digest", &digest),
                    ("pack", &pack),
                ],
            )
            .await;
        assert_eq!(
            done.status,
            StatusCode::SEE_OTHER,
            "{}",
            done.html
                .find("data-skin-refused")
                .map_or("", |at| &done.html[at..(at + 600).min(done.html.len())])
        );
        assert_eq!(done.location, "/manage/skins?saved=imported");
    }
}

/// Undoes HTML escaping: the named entities and every numeric one (Askama writes `&#34;`, `&#62;` and the like).
fn unescape(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        let end = after.find(';').unwrap();
        let entity = &after[..end];
        let decoded = match entity {
            "quot" => Some('"'),
            "apos" => Some('\''),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "amp" => Some('&'),
            _ => entity
                .strip_prefix('#')
                .and_then(|code| code.parse::<u32>().ok())
                .and_then(char::from_u32),
        };
        out.push(decoded.unwrap_or_else(|| panic!("entity &{entity};")));
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    out
}

/// The value of a hidden input, unescaped.
fn hidden(html: &str, name: &str) -> String {
    let marker = format!("name=\"{name}\" value=\"");
    let start = html
        .find(&marker)
        .unwrap_or_else(|| panic!("{name} in the page"))
        + marker.len();
    let end = start + html[start..].find('"').unwrap();
    unescape(&html[start..end])
}

/// The `<html>` start tag.
fn html_tag(html: &str) -> &str {
    let start = html.find("<html").unwrap();
    &html[start..start + html[start..].find('>').unwrap()]
}

/// The skin stylesheet link of a page.
fn skin_href(html: &str) -> String {
    let marker = "href=\"";
    let at = html
        .find("data-skin-style")
        .expect("the skin stylesheet link");
    let start = html[..at].rfind(marker).unwrap() + marker.len();
    html[start..start + html[start..].find('"').unwrap()].to_owned()
}

/// One row of the skins table.
fn row<'a>(html: &'a str, id: &str, source: &str) -> &'a str {
    let mut rest = html;
    loop {
        let start = rest
            .find(&format!("data-skin-row=\"{id}\""))
            .unwrap_or_else(|| panic!("{id} from {source} is listed"));
        let end = start + rest[start..].find("</tr>").unwrap();
        if rest[start..end].contains(&format!("<td>{source}</td>")) {
            return &rest[start..end];
        }
        rest = &rest[end..];
    }
}

#[tokio::test]
async fn the_default_skin_serves_its_palette_and_guards_without_a_session() {
    let site = Site::new(&[]).await;
    let page = site.get("/", None).await;
    assert_eq!(page.status, StatusCode::OK);
    let tag = html_tag(&page.html);
    for attribute in [
        "data-skin=\"default\"",
        "data-skin-source=\"builtin\"",
        "data-palette=\"default\"",
        "data-nav=\"side\"",
        "data-header-boards=\"false\"",
        // The default skin fixes round avatars and turns on the modules the built-in skins share.
        "data-avatar-shape=\"circle\"",
        "data-behaviors=\"timeline progress autohide-header docked-composer post-tools-menu infinite-scroll list-menus inline-replies share search-suggest\"",
    ] {
        assert!(tag.contains(attribute), "{tag}");
    }
    // The skin comes after forum.css and before the personal style; the footer line is not translated.
    let href = skin_href(&page.html);
    assert_eq!(href, skins::DEFAULT_SKIN.href());
    assert!(page.html.find("/static/css/forum.css").unwrap() < page.html.find(&href).unwrap());
    assert!(
        page.html
            .contains("<p class=\"colophon__legal\" translate=\"no\">Built on")
    );

    let css = site.get(&href, None).await;
    assert_eq!(css.status, StatusCode::OK);
    assert_eq!(css.cache, "public, max-age=31536000, immutable");
    assert!(css.cookies.is_empty(), "no session work for a stylesheet");
    assert!(css.html.contains("@layer guards {"));
    assert!(css.html.contains(
        ":root[data-palette=\"default\"], :root:not([data-palette]) {\n  color-scheme: light;"
    ));
    assert!(css.html.contains("--input-border: #87909e;"));
    let stale = site.get("/skin/default.css?v=0", None).await;
    assert_eq!(stale.cache, "no-cache");
    assert_eq!(stale.html, css.html);
    assert_eq!(
        site.get("/skin/ruled.css", None).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        site.get("/skin/default", None).await.status,
        StatusCode::NOT_FOUND
    );
    site.services.cleanup().await.unwrap();
}

#[tokio::test]
async fn sources_are_listed_by_priority_with_reasons_and_warnings() {
    let broken = std::env::temp_dir().join(format!("gonof-broken-skin-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&broken);
    copy_dir(&ruled_dir(), &broken);
    std::fs::write(
        broken.join("skin.toml"),
        std::fs::read_to_string(ruled_dir().join("skin.toml"))
            .unwrap()
            .replace("\"ruled\"", "\"broken\""),
    )
    .unwrap();
    std::fs::write(
        broken.join("skin.css"),
        ".pane { background: url(https://evil.example/x.png); }\n",
    )
    .unwrap();
    let default_copy =
        std::env::temp_dir().join(format!("gonof-default-skin-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&default_copy);
    copy_dir(
        &project_root().join("apps/web/skins/default"),
        &default_copy,
    );
    let site = Site::new(&[
        ("ruled", &ruled_dir()),
        ("broken", &broken),
        ("default", &default_copy),
    ])
    .await;
    let page = site.get("/manage/skins", Some(&site.admin)).await;
    assert_eq!(page.status, StatusCode::OK);
    let t = gono_forum_web::i18n::current();
    // The instance Ruled is usable, with its warnings listed.
    let ruled = row(&page.html, "ruled", t.skin_source_instance());
    assert!(ruled.contains("data-skin-usable=\"true\""), "{ruled}");
    assert!(ruled.contains("data-skin-warnings"), "{ruled}");
    assert!(
        ruled.contains("--masthead-bg is not a color token of the core"),
        "{ruled}"
    );
    // The broken one says why it cannot be used.
    let broken_row = row(&page.html, "broken", t.skin_source_instance());
    assert!(broken_row.contains("data-skin-usable=\"false\""));
    assert!(broken_row.contains(t.skin_state_invalid()));
    assert!(broken_row.contains("url() is not allowed"), "{broken_row}");
    // An instance skin named like a built-in one is shadowed, and says by which source.
    let shadowed = row(&page.html, "default", t.skin_source_instance());
    assert!(
        unescape(shadowed).contains(&t.skin_state_shadowed(t.skin_source_builtin())),
        "{shadowed}"
    );
    let builtin = row(&page.html, "default", t.skin_source_builtin());
    assert!(builtin.contains(t.skin_state_current()));

    // Importing Ruled shadows the instance copy.
    site.import_ruled().await;
    let page = site.get("/manage/skins", Some(&site.admin)).await;
    let instance = row(&page.html, "ruled", t.skin_source_instance());
    assert!(
        unescape(instance).contains(&t.skin_state_shadowed(t.skin_source_imported())),
        "{instance}"
    );
    assert!(
        row(&page.html, "ruled", t.skin_source_imported()).contains("data-skin-usable=\"true\"")
    );

    // A directory added later is only read after a rescan.
    copy_dir(&ruled_dir(), &site.root.join("skins").join("later"));
    std::fs::write(
        site.root.join("skins/later/skin.toml"),
        std::fs::read_to_string(ruled_dir().join("skin.toml"))
            .unwrap()
            .replace("\"ruled\"", "\"later\""),
    )
    .unwrap();
    assert!(
        !site
            .get("/manage/skins", Some(&site.admin))
            .await
            .html
            .contains("data-skin-row=\"later\"")
    );
    let rescan = site.post("/manage/skins/rescan", &site.admin, &[]).await;
    assert_eq!(rescan.location, "/manage/skins?saved=rescanned");
    assert!(
        site.get("/manage/skins", Some(&site.admin))
            .await
            .html
            .contains("data-skin-row=\"later\"")
    );
    std::fs::remove_dir_all(&broken).unwrap();
    std::fs::remove_dir_all(&default_copy).unwrap();
    site.services.cleanup().await.unwrap();
}

#[tokio::test]
async fn importing_lists_warnings_refuses_errors_and_records_what_was_confirmed() {
    let site = Site::new(&[]).await;
    // A pack that breaks a safety rule is refused with every problem listed, and nothing is stored.
    let bad = ruled_pack().replace(
        ".pane {",
        ".pane { background: url(x.png); z-index: 99; }\\n.x {",
    );
    let refused = site.upload(&site.admin, &bad).await;
    assert_eq!(
        refused.status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "{}",
        refused.html
    );
    assert!(refused.html.contains("data-skin-refused"));
    assert!(refused.html.contains("url() is not allowed") && refused.html.contains("z-index"));
    assert_eq!(
        scalar(site.db(), "SELECT COUNT(*) FROM gonof_common_skin").await,
        0
    );
    let not_a_pack = site.upload(&site.admin, "{}").await;
    assert_eq!(not_a_pack.status, StatusCode::UNPROCESSABLE_ENTITY);

    site.import_ruled().await;
    let version = ruled_column(site.db(), "skin_version").await;
    let warnings = ruled_column(site.db(), "warnings").await;
    let hash = ruled_column(site.db(), "content_hash").await;
    assert_eq!(version, "1.0.0");
    let (draft, _) = skins::read_dir(&ruled_dir()).unwrap();
    assert_eq!(hash, skins::content_hash(&draft));
    let confirmed: Vec<gono_forum_web::css_check::Finding> =
        serde_json::from_str(&warnings).unwrap();
    assert!(confirmed.len() > 5);
    assert!(
        confirmed
            .iter()
            .all(|f| f.severity == gono_forum_web::css_check::Severity::Warning)
    );
    // Stored as codes, worded when shown.
    assert!(warnings.contains("\"code\":\"palette-unknown\""));
    assert_eq!(
        scalar(
            site.db(),
            "SELECT COUNT(*) FROM gonof_common_log WHERE type='skin.import' AND uid=1"
        )
        .await,
        1
    );

    // Importing the same id again asks first, and a confirmation for a row that changed meanwhile is refused.
    let again = site.upload(&site.admin, &ruled_pack()).await;
    assert!(
        again
            .html
            .contains(&gono_forum_web::i18n::current().skin_import_replaces("1.0.0"))
    );
    let stale = site
        .post(
            "/manage/skins/import/confirm",
            &site.admin,
            &[
                ("replaces", "0"),
                ("digest", &hidden(&again.html, "digest")),
                ("pack", &hidden(&again.html, "pack")),
            ],
        )
        .await;
    assert_eq!(stale.status, StatusCode::OK, "it asks again");
    assert!(stale.html.contains("data-skin-confirm"));
    site.services.cleanup().await.unwrap();
}

#[tokio::test]
async fn choosing_a_skin_changes_every_page_and_a_domain_can_choose_its_own() {
    let site = Site::new(&[]).await;
    site.import_ruled().await;
    let chosen = site
        .post(
            "/manage/skins/select",
            &site.admin,
            &[("choice", "ruled:main")],
        )
        .await;
    assert_eq!(
        chosen.location, "/manage/skins?saved=selected",
        "{}",
        chosen.html
    );
    let body: String = db::query_scalar(
        "SELECT svalue FROM gonof_common_settings WHERE skey='settings.layout.body'",
    )
    .fetch_one(site.db().executor())
    .await
    .unwrap();
    assert_eq!(
        body,
        r#"{"v":1,"skin":"ruled","palette":"main","based_on":{"skin":"ruled","version":"1.0.0"},"places":null}"#
    );
    assert_eq!(
        scalar(
            site.db(),
            "SELECT COUNT(*) FROM gonof_common_log WHERE type='skin.select'"
        )
        .await,
        1
    );
    let page = site.get("/", None).await;
    let tag = html_tag(&page.html);
    assert!(
        tag.contains("data-skin=\"ruled\" data-skin-source=\"imported\" data-palette=\"main\""),
        "{tag}"
    );
    // The skin fixes round avatars for everyone.
    assert!(tag.contains("data-avatar-shape=\"circle\""), "{tag}");
    let css = site.get(&skin_href(&page.html), None).await;
    assert_eq!(css.cache, "public, max-age=31536000, immutable");
    assert!(css.html.contains("--masthead-h: 52px;"));
    assert!(css.html.contains(".pane {"));
    // The member's settings say the skin fixes the shape.
    let reading = site.get("/my/reading", Some(&site.member)).await;
    assert!(
        reading.html.contains("data-skin-avatar"),
        "{}",
        reading.html
    );
    // /manage/skins keeps the built-in default, so a skin that breaks the page can be switched back there.
    let manage = site.get("/manage/skins", Some(&site.admin)).await;
    assert!(html_tag(&manage.html).contains("data-skin=\"default\""));
    // An unknown choice is refused.
    let unknown = site
        .post(
            "/manage/skins/select",
            &site.admin,
            &[("choice", "nothing:main")],
        )
        .await;
    assert_eq!(unknown.status, StatusCode::UNPROCESSABLE_ENTITY);

    // A second domain overrides the skin; the main domain keeps the site's.
    for sql in [
        format!(
            "INSERT INTO gonof_common_site_domain(site_url,dateline) VALUES('{TEST_SITE_URL}',1)"
        ),
        format!(
            "INSERT INTO gonof_common_site_domain(site_url,site_name,dateline) VALUES('{OTHER}','Other',1)"
        ),
    ] {
        execute(site.db(), &sql).await;
    }
    test_support::set_setting(site.db(), "settings.domains.enabled", "true")
        .await
        .unwrap();
    site.services.global.clear_local();
    let other: i64 = scalar(
        site.db(),
        &format!("SELECT domain_id FROM gonof_common_site_domain WHERE site_url='{OTHER}'"),
    )
    .await;
    let form = site
        .get(&format!("/manage/domains/{other}"), Some(&site.admin))
        .await;
    assert!(form.html.contains("data-domain-skin"), "{}", form.html);
    let saved = site
        .post(
            &format!("/manage/domains/{other}/skin"),
            &site.admin,
            &[("choice", "default:default")],
        )
        .await;
    assert_eq!(
        saved.location,
        format!("/manage/domains/{other}?skin=saved"),
        "{}",
        saved.html
    );
    let there = site.get_on(OTHER, "/", &[]).await;
    assert!(
        html_tag(&there.html).contains("data-skin=\"default\""),
        "{}",
        html_tag(&there.html)
    );
    assert!(html_tag(&site.get("/", None).await.html).contains("data-skin=\"ruled\""));
    // Following the site again removes the override.
    site.post(
        &format!("/manage/domains/{other}/skin"),
        &site.admin,
        &[("choice", "")],
    )
    .await;
    assert!(html_tag(&site.get_on(OTHER, "/", &[]).await.html).contains("data-skin=\"ruled\""));
    // Deleting the domain deletes its document.
    site.post(
        &format!("/manage/domains/{other}/skin"),
        &site.admin,
        &[("choice", "default:default")],
    )
    .await;
    let key = format!("settings.domain_layout.{other}.body");
    assert_eq!(
        scalar(
            site.db(),
            &format!("SELECT COUNT(*) FROM gonof_common_settings WHERE skey='{key}'")
        )
        .await,
        1
    );
    let version = scalar(
        site.db(),
        &format!("SELECT version FROM gonof_common_site_domain WHERE domain_id={other}"),
    )
    .await;
    let deleted = site
        .post(
            &format!("/manage/domains/{other}/delete"),
            &site.admin,
            &[("version", &version.to_string())],
        )
        .await;
    assert_eq!(deleted.status, StatusCode::SEE_OTHER, "{}", deleted.html);
    assert_eq!(
        scalar(
            site.db(),
            &format!("SELECT COUNT(*) FROM gonof_common_settings WHERE skey='{key}'")
        )
        .await,
        0
    );
    site.services.cleanup().await.unwrap();
}

#[tokio::test]
async fn a_skin_in_use_cannot_be_deleted_and_a_broken_choice_falls_back_to_the_default() {
    let site = Site::new(&[]).await;
    site.import_ruled().await;
    site.post(
        "/manage/skins/select",
        &site.admin,
        &[("choice", "ruled:main")],
    )
    .await;
    let version = scalar(
        site.db(),
        "SELECT version FROM gonof_common_skin WHERE skin_id='ruled'",
    )
    .await
    .to_string();
    let hash = ruled_column(site.db(), "content_hash").await;
    let refused = site
        .post(
            "/manage/skins/ruled/delete",
            &site.admin,
            &[("version", &version), ("content_hash", &hash)],
        )
        .await;
    assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(
        refused
            .html
            .contains(gono_forum_web::i18n::current().skin_error_in_use())
    );

    // A row edited by hand so that it breaks a safety rule is no longer usable: pages fall back to the default.
    execute(site.db(), "UPDATE gonof_common_skin SET css='.pane { background: url(x.png); }' WHERE skin_id='ruled'").await;
    site.services.global.clear_local();
    let page = site.get("/", None).await;
    assert_eq!(page.status, StatusCode::OK);
    assert!(html_tag(&page.html).contains("data-skin=\"default\""));
    // So does a choice naming a skin that does not exist.
    execute(site.db(), r#"UPDATE gonof_common_settings SET svalue='{"v":1,"skin":"gone","palette":"main","based_on":null,"places":null}' WHERE skey='settings.layout.body'"#).await;
    site.services.global.clear_local();
    assert!(html_tag(&site.get("/", None).await.html).contains("data-skin=\"default\""));
    // And a document that does not parse.
    execute(
        site.db(),
        "UPDATE gonof_common_settings SET svalue='{broken' WHERE skey='settings.layout.body'",
    )
    .await;
    site.services.global.clear_local();
    assert_eq!(site.get("/", None).await.status, StatusCode::OK);

    // Not in use any more: it can be deleted.
    site.post(
        "/manage/skins/select",
        &site.admin,
        &[("choice", "default:default")],
    )
    .await;
    let deleted = site
        .post(
            "/manage/skins/ruled/delete",
            &site.admin,
            &[("version", &version), ("content_hash", &hash)],
        )
        .await;
    assert_eq!(
        deleted.location, "/manage/skins?saved=deleted",
        "{}",
        deleted.html
    );
    assert_eq!(
        scalar(site.db(), "SELECT COUNT(*) FROM gonof_common_skin").await,
        0
    );
    assert_eq!(
        scalar(
            site.db(),
            "SELECT COUNT(*) FROM gonof_common_log WHERE type='skin.delete'"
        )
        .await,
        1
    );
    site.services.cleanup().await.unwrap();
}

#[tokio::test]
async fn a_preview_is_only_seen_by_the_administrator_who_started_it() {
    let site = Site::new(&[("ruled", &ruled_dir())]).await;
    let started = site
        .post(
            "/manage/skins/preview",
            &site.admin,
            &[("choice", "ruled:")],
        )
        .await;
    assert_eq!(started.status, StatusCode::SEE_OTHER, "{}", started.html);
    assert_eq!(started.location, "/");
    let cookie = started
        .cookies
        .iter()
        .find(|cookie| cookie.starts_with("gonof_skin_preview__port58833="))
        .expect("the preview cookie")
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    let admin_cookies = vec![
        format!("gonof_session__port58833={}", site.admin.0),
        cookie.clone(),
    ];
    let previewed = site.get_on(TEST_SITE_URL, "/", &admin_cookies).await;
    assert!(
        html_tag(&previewed.html).contains("data-skin=\"ruled\" data-skin-source=\"instance\"")
    );
    assert!(previewed.html.contains("data-skin-preview"));
    // Pages of a signed-in member are never stored by shared caches, and a skin no page uses is private.
    assert_eq!(previewed.cache, "private, no-store");
    let css = site.get(&skin_href(&previewed.html), None).await;
    assert_eq!(css.cache, "private, max-age=31536000, immutable");
    // Nobody else sees it: visitors, other members with the same cookie, the site's own settings.
    assert!(html_tag(&site.get("/", None).await.html).contains("data-skin=\"default\""));
    let member = site
        .get_on(
            TEST_SITE_URL,
            "/",
            &[
                format!("gonof_session__port58833={}", site.member.0),
                cookie.clone(),
            ],
        )
        .await;
    assert!(html_tag(&member.html).contains("data-skin=\"default\""));
    assert!(!member.html.contains("data-skin-preview"));
    assert!(
        html_tag(&site.get("/", Some(&site.admin)).await.html).contains("data-skin=\"default\"")
    );
    assert_eq!(
        scalar(
            site.db(),
            "SELECT COUNT(*) FROM gonof_common_log WHERE type='skin.select'"
        )
        .await,
        0
    );

    // Exit clears the cookie; publish makes the previewed skin the site's.
    let exit = site
        .post_with(
            "/manage/skins/preview/exit",
            &site.admin,
            std::slice::from_ref(&cookie),
            &[],
        )
        .await;
    assert!(
        exit.cookies
            .iter()
            .any(|c| c.starts_with("gonof_skin_preview__port58833=;") && c.contains("Max-Age=0"))
    );
    let published = site
        .post_with(
            "/manage/skins/preview/publish",
            &site.admin,
            std::slice::from_ref(&cookie),
            &[],
        )
        .await;
    // Logging out ends a preview too.
    let logout = site.post_with("/logout", &site.admin, &[cookie], &[]).await;
    assert!(
        logout
            .cookies
            .iter()
            .any(|c| c.starts_with("gonof_skin_preview__port58833=;") && c.contains("Max-Age=0")),
        "{:?}",
        logout.cookies
    );
    assert_eq!(
        published.location, "/manage/skins?saved=selected",
        "{}",
        published.html
    );
    assert!(html_tag(&site.get("/", None).await.html).contains("data-skin=\"ruled\""));
    site.services.cleanup().await.unwrap();
}

/// A visitor preview (docs/skins.md, "Preview"): an administrator makes a link for a skin, and whoever opens it signed
/// out sees that skin, with a bar that ends it; members never do, and the site's choice stays as it was.
#[tokio::test]
async fn a_visitor_preview_link_shows_a_skin_to_visitors_only() {
    let site = Site::new(&[("ruled", &ruled_dir())]).await;
    let made = site
        .post(
            "/manage/skins/visitor",
            &site.admin,
            &[("choice", "ruled:")],
        )
        .await;
    assert_eq!(made.status, StatusCode::OK, "{}", made.html);
    assert!(made.html.contains("data-skin-visitor"), "{}", made.html);
    let start = made.html.find("/skin-preview?k=").expect("the link");
    let link = &made.html[start..start + made.html[start..].find('"').unwrap()];
    // Nothing changed for anyone yet.
    assert!(html_tag(&site.get("/", None).await.html).contains("data-skin=\"default\""));

    let opened = site.get(link, None).await;
    assert_eq!(opened.status, StatusCode::SEE_OTHER, "{}", opened.html);
    assert_eq!(opened.location, "/");
    let cookie = opened
        .cookies
        .iter()
        .find(|cookie| cookie.starts_with("gonof_skin_visitor__port58833="))
        .expect("the visitor preview cookie")
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    let visitor = site
        .get_on(TEST_SITE_URL, "/", std::slice::from_ref(&cookie))
        .await;
    assert!(
        html_tag(&visitor.html).contains("data-skin=\"ruled\" data-skin-source=\"instance\""),
        "{}",
        html_tag(&visitor.html)
    );
    assert!(visitor.html.contains("data-skin-preview"));
    assert!(visitor.html.contains("/skin-preview/end"));
    assert!(!visitor.html.contains("/manage/skins/preview/publish"));
    assert_eq!(visitor.cache, "private, no-store");
    // A member with the same cookie sees the site's skin, and opening the link signed in is refused.
    let member = site
        .get_on(
            TEST_SITE_URL,
            "/",
            &[
                format!("gonof_session__port58833={}", site.member.0),
                cookie.clone(),
            ],
        )
        .await;
    assert!(html_tag(&member.html).contains("data-skin=\"default\""));
    assert!(!member.html.contains("data-skin-preview"));
    assert_eq!(
        site.get(link, Some(&site.member)).await.status,
        StatusCode::CONFLICT
    );
    // An administrator's own preview cookie holding a visitor preview does nothing for them.
    let value = cookie.split_once('=').unwrap().1;
    let admin = site
        .get_on(
            TEST_SITE_URL,
            "/",
            &[
                format!("gonof_session__port58833={}", site.admin.0),
                format!("gonof_skin_preview__port58833={value}"),
            ],
        )
        .await;
    assert!(html_tag(&admin.html).contains("data-skin=\"default\""));
    // A link that was not sealed here is not found; ending the preview clears the cookie.
    assert_eq!(
        site.get("/skin-preview?k=made-up", None).await.status,
        StatusCode::NOT_FOUND
    );
    let ended = site
        .get_on(
            TEST_SITE_URL,
            "/skin-preview/end",
            std::slice::from_ref(&cookie),
        )
        .await;
    assert_eq!(ended.status, StatusCode::SEE_OTHER);
    assert!(
        ended
            .cookies
            .iter()
            .any(|c| c.starts_with("gonof_skin_visitor__port58833=;") && c.contains("Max-Age=0")),
        "{:?}",
        ended.cookies
    );
    assert!(html_tag(&site.get("/", None).await.html).contains("data-skin=\"default\""));
    site.services.cleanup().await.unwrap();
}

#[tokio::test]
async fn only_administrators_manage_skins() {
    let site = Site::new(&[]).await;
    let guest = site.get("/manage/skins", None).await;
    assert_eq!(guest.status, StatusCode::SEE_OTHER);
    for session in [&site.moderator, &site.member] {
        assert_eq!(
            site.get("/manage/skins", Some(session)).await.status,
            StatusCode::FORBIDDEN
        );
        for (path, fields) in [
            ("/manage/skins/select", vec![("choice", "default:default")]),
            ("/manage/skins/rescan", vec![]),
            ("/manage/skins/preview", vec![("choice", "default:")]),
            ("/manage/skins/default/delete", vec![("version", "1")]),
        ] {
            assert_eq!(
                site.post(path, session, &fields).await.status,
                StatusCode::FORBIDDEN,
                "{path}"
            );
        }
    }
    let upload = site.upload(&site.member, &ruled_pack()).await;
    assert_eq!(upload.status, StatusCode::FORBIDDEN);
    assert_eq!(
        scalar(site.db(), "SELECT COUNT(*) FROM gonof_common_skin").await,
        0
    );
    site.services.cleanup().await.unwrap();
}

#[tokio::test]
async fn personal_styles_sit_in_the_member_layer_after_the_skin() {
    let site = Site::new(&[]).await;
    let css = ".row-title { color: #8b5cf6 !important; }\n@media (max-width: 760px) { .pane { border: 0; } }";
    let saved = site
        .post("/my/style", &site.member, &[("css", css), ("version", "0")])
        .await;
    assert_eq!(saved.status, StatusCode::SEE_OTHER, "{}", saved.html);
    let page = site.get("/", Some(&site.member)).await;
    let skin = page.html.find("data-skin-style").unwrap();
    let personal = page
        .html
        .find("data-custom-style")
        .expect("the personal style link");
    assert!(skin < personal, "the personal style comes after the skin");
    let start = page.html[..personal].rfind("href=\"").unwrap() + 6;
    let href =
        page.html[start..start + page.html[start..].find('"').unwrap()].replace("&amp;", "&");
    let served = site.get(&href, Some(&site.member)).await;
    assert_eq!(served.status, StatusCode::OK);
    assert_eq!(served.html, format!("@layer member {{\n{css}\n}}\n"));
    site.services.cleanup().await.unwrap();
}

#[tokio::test]
async fn built_in_skin_names_come_from_the_translation_files() {
    let site = Site::new(&[("ruled", &ruled_dir())]).await;
    test_support::set_setting(site.db(), "settings.site.language", "zh-CN")
        .await
        .unwrap();
    site.services.global.clear_local();
    let zh = gono_forum_web::i18n::Lang::parse("zh-CN").unwrap();
    let page = site.get("/manage/skins", Some(&site.admin)).await;
    assert_eq!(page.status, StatusCode::OK);
    let builtin = row(&page.html, "default", zh.skin_source_builtin());
    assert!(
        builtin.contains(&format!(
            "<span translate=\"no\">{}</span>",
            zh.skin_builtin_default_name()
        )),
        "{builtin}"
    );
    assert!(!builtin.contains(">Default<"), "{builtin}");
    // The choices of the select use it too; an external skin keeps the name its manifest gives.
    assert!(page.html.contains(&format!(
        "<option value=\"default:default\" selected>{}</option>",
        zh.skin_builtin_default_name()
    )));
    assert!(
        row(&page.html, "ruled", zh.skin_source_instance())
            .contains("<span translate=\"no\">Ruled</span>")
    );
    site.services.cleanup().await.unwrap();
}

/// The site's layout document as stored.
async fn layout_body(db: &Database, key: &str) -> Option<String> {
    db::query_scalar(&format!(
        "SELECT svalue FROM gonof_common_settings WHERE skey='{key}'"
    ))
    .fetch_optional(db.executor())
    .await
    .unwrap()
}

fn seeds(primary: &str, secondary: &str) -> skins::seed::Seeds {
    skins::seed::Seeds::parse(primary, secondary).unwrap()
}

impl Site {
    /// How many colored variants the site's skin catalog has compiled.
    async fn compiled(&self) -> u64 {
        self.services
            .global
            .skins(self.db(), &self.root.join("skins"), 3600)
            .await
            .unwrap()
            .compiled()
    }
}

#[tokio::test]
async fn seed_colors_derive_over_the_skin_and_change_its_stylesheet_address() {
    let site = Site::new(&[]).await;
    let plain = skin_href(&site.get("/", None).await.html);
    assert!(plain.starts_with("/skin/default.css?v="), "{plain}");

    // The page starts from seeds close to the skin's own colors and shows what they derive.
    let page = site
        .get("/manage/appearance/colors", Some(&site.admin))
        .await;
    assert_eq!(page.status, StatusCode::OK, "{}", page.html);
    assert!(
        page.html.contains("value=\"#4f46e5\" maxlength=\"7\""),
        "{}",
        page.html
    );
    assert!(page.html.contains("value=\"#57637a\""));
    assert!(page.html.contains("data-colors-derived"));
    assert!(page.html.contains("data-colors-pair=\"--text --bg\""));
    assert!(!page.html.contains("data-colors-low"));
    assert!(!page.html.contains("data-colors-restore"));

    // Showing derives without saving; a field that is not #rrggbb is refused with what was entered.
    let shown = site
        .post(
            "/manage/appearance/colors/show",
            &site.admin,
            &[("primary", "#e11d48"), ("secondary", "#7c3aed")],
        )
        .await;
    assert_eq!(shown.status, StatusCode::OK);
    assert!(shown.html.contains("#e11d48"), "{}", shown.html);
    for (primary, secondary) in [("red", "#7c3aed"), ("#e11d48", "#7c3aed0"), ("", "#000000")] {
        let refused = site
            .post(
                "/manage/appearance/colors",
                &site.admin,
                &[("primary", primary), ("secondary", secondary)],
            )
            .await;
        assert_eq!(
            refused.status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{primary}"
        );
        assert!(refused.html.contains("data-colors-error"));
    }
    assert_eq!(
        layout_body(site.db(), "settings.layout.body")
            .await
            .as_deref(),
        Some("")
    );

    let saved = site
        .post(
            "/manage/appearance/colors",
            &site.admin,
            &[("primary", "#0F766E"), ("secondary", "#f97316")],
        )
        .await;
    assert_eq!(
        saved.location, "/manage/appearance/colors?saved=saved",
        "{}",
        saved.html
    );
    let body = layout_body(site.db(), "settings.layout.body")
        .await
        .unwrap();
    assert!(
        body.contains(r##""colors":{"primary":"#0f766e","secondary":"#f97316"}"##),
        "{body}"
    );
    assert_eq!(
        scalar(
            site.db(),
            "SELECT COUNT(*) FROM gonof_common_log WHERE type='skin.colors'"
        )
        .await,
        1
    );

    // Every page links the colored variant, under a new hash; visitors get it from shared caches.
    let colored = unescape(&skin_href(&site.get("/", None).await.html));
    assert!(
        colored.starts_with("/skin/default.css?c=0f766ef97316&v="),
        "{colored}"
    );
    assert_ne!(colored.rsplit('=').next(), plain.rsplit('=').next());
    let css = site.get(&colored, None).await;
    assert_eq!(css.cache, "public, max-age=31536000, immutable");
    assert!(
        css.html
            .contains("with the seed colors #0f766e and #f97316")
    );
    assert!(css.html.contains("--primary-bg: #0f766e;"), "{}", css.html);
    // The guard colors of the footer follow the derived palette.
    assert!(!css.html.contains("color: #57637a !important"));
    // The colors in use are compiled once and kept.
    let compiled = site.compiled().await;
    assert!(compiled >= 1);
    site.get(&colored, None).await;
    site.get("/", None).await;
    assert_eq!(site.compiled().await, compiled);
    // Colors no page uses compile nothing, even with their right hash: the skin's own stylesheet, uncached. A
    // malformed code is unknown.
    let unused = skins::DEFAULT_SKIN.colored(seeds("#e11d48", "#7c3aed"));
    for path in [
        format!("/skin/default.css?c=e11d487c3aed&v={}", unused.version_hash),
        "/skin/default.css?c=123456abcdef&v=x".to_owned(),
        "/skin/default.css?c=000000ffffff".to_owned(),
    ] {
        let other = site.get(&path, None).await;
        assert_eq!(other.status, StatusCode::OK, "{path}");
        assert_eq!(other.cache, "no-cache", "{path}");
        assert!(!other.html.contains("with the seed colors"), "{path}");
        assert!(other.html.contains("--primary-bg: #4f46e5;"), "{path}");
    }
    assert_eq!(site.compiled().await, compiled);
    assert_eq!(
        site.get("/skin/default.css?c=nothex000000&v=x", None)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        site.get("/skin/default.css?c=0f766ef97316&v=old", None)
            .await
            .cache,
        "no-cache"
    );
    let page = site
        .get("/manage/appearance/colors?saved=saved", Some(&site.admin))
        .await;
    assert!(page.html.contains("data-colors-restore"));
    assert!(page.html.contains("value=\"#0f766e\""));

    // Changing skins keeps the seeds and derives them again for the new skin.
    site.import_ruled().await;
    site.post(
        "/manage/skins/select",
        &site.admin,
        &[("choice", "ruled:main")],
    )
    .await;
    let body = layout_body(site.db(), "settings.layout.body")
        .await
        .unwrap();
    assert!(body.contains("\"skin\":\"ruled\""), "{body}");
    assert!(body.contains("\"colors\""), "{body}");
    let ruled = unescape(&skin_href(&site.get("/", None).await.html));
    assert!(
        ruled.starts_with("/skin/ruled.css?c=0f766ef97316&v="),
        "{ruled}"
    );
    let css = site.get(&ruled, None).await;
    assert_eq!(css.cache, "public, max-age=31536000, immutable");
    assert!(
        css.html.contains(".pane {"),
        "the skin's own stylesheet stays"
    );

    // Back to the skin's own colors.
    let restored = site
        .post("/manage/appearance/colors/restore", &site.admin, &[])
        .await;
    assert_eq!(
        restored.location,
        "/manage/appearance/colors?saved=restored"
    );
    let body = layout_body(site.db(), "settings.layout.body")
        .await
        .unwrap();
    assert!(!body.contains("colors"), "{body}");
    assert!(skin_href(&site.get("/", None).await.html).starts_with("/skin/ruled.css?v="));
    assert_eq!(
        scalar(
            site.db(),
            "SELECT COUNT(*) FROM gonof_common_log WHERE type='skin.colors'"
        )
        .await,
        2
    );

    // Only administrators.
    assert_eq!(
        site.get("/manage/appearance/colors", None).await.status,
        StatusCode::SEE_OTHER
    );
    for session in [&site.moderator, &site.member] {
        assert_eq!(
            site.get("/manage/appearance/colors", Some(session))
                .await
                .status,
            StatusCode::FORBIDDEN
        );
        for path in [
            "/manage/appearance/colors",
            "/manage/appearance/colors/show",
            "/manage/appearance/colors/preview",
            "/manage/appearance/colors/restore",
            "/manage/domains/1/colors",
        ] {
            assert_eq!(
                site.post(
                    path,
                    session,
                    &[
                        ("primary", "#000000"),
                        ("secondary", "#000000"),
                        ("mode", "skin")
                    ]
                )
                .await
                .status,
                StatusCode::FORBIDDEN,
                "{path}"
            );
        }
    }
    site.services.cleanup().await.unwrap();
}

#[tokio::test]
async fn a_domain_follows_the_site_colors_or_chooses_its_own() {
    let site = Site::new(&[]).await;
    for sql in [
        format!(
            "INSERT INTO gonof_common_site_domain(site_url,dateline) VALUES('{TEST_SITE_URL}',1)"
        ),
        format!(
            "INSERT INTO gonof_common_site_domain(site_url,site_name,dateline) VALUES('{OTHER}','Other',1)"
        ),
    ] {
        execute(site.db(), &sql).await;
    }
    test_support::set_setting(site.db(), "settings.domains.enabled", "true")
        .await
        .unwrap();
    site.services.global.clear_local();
    let other: i64 = scalar(
        site.db(),
        &format!("SELECT domain_id FROM gonof_common_site_domain WHERE site_url='{OTHER}'"),
    )
    .await;
    let key = format!("settings.domain_layout.{other}.body");
    site.post(
        "/manage/appearance/colors",
        &site.admin,
        &[("primary", "#0f766e"), ("secondary", "#f97316")],
    )
    .await;
    let there = || async { skin_href(&site.get_on(OTHER, "/", &[]).await.html) };
    assert!(
        there().await.contains("c=0f766ef97316"),
        "the domain follows the site"
    );
    let form = site
        .get(&format!("/manage/domains/{other}"), Some(&site.admin))
        .await;
    assert!(form.html.contains("data-domain-colors"), "{}", form.html);
    assert!(form.html.contains("name=\"mode\" value=\"site\" checked"));

    // The skin's own colors on this domain only.
    let saved = site
        .post(
            &format!("/manage/domains/{other}/colors"),
            &site.admin,
            &[
                ("mode", "skin"),
                ("primary", "#000000"),
                ("secondary", "#000000"),
            ],
        )
        .await;
    assert_eq!(
        saved.location,
        format!("/manage/domains/{other}?colors=saved"),
        "{}",
        saved.html
    );
    assert_eq!(
        layout_body(site.db(), &key).await.as_deref(),
        Some(r#"{"v":1,"skin":null,"palette":null,"based_on":null,"places":null,"colors":"skin"}"#)
    );
    assert!(there().await.starts_with("/skin/default.css?v="));
    assert!(skin_href(&site.get("/", None).await.html).contains("c=0f766ef97316"));

    // Its own seeds, public because a page uses them; refused fields come back with an error.
    let refused = site
        .post(
            &format!("/manage/domains/{other}/colors"),
            &site.admin,
            &[
                ("mode", "own"),
                ("primary", "e11d48"),
                ("secondary", "#7c3aed"),
            ],
        )
        .await;
    assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(refused.html.contains("data-colors-error"));
    assert!(refused.html.contains("value=\"e11d48\""));
    site.post(
        &format!("/manage/domains/{other}/colors"),
        &site.admin,
        &[
            ("mode", "own"),
            ("primary", "#e11d48"),
            ("secondary", "#7c3aed"),
        ],
    )
    .await;
    let own = there().await;
    assert!(own.contains("c=e11d487c3aed"), "{own}");
    assert_eq!(
        site.get(&unescape(&own), None).await.cache,
        "public, max-age=31536000, immutable"
    );
    // Its own skin keeps its own colors; following the site's colors again keeps its skin.
    site.post(
        &format!("/manage/domains/{other}/skin"),
        &site.admin,
        &[("choice", "default:default")],
    )
    .await;
    assert!(there().await.contains("c=e11d487c3aed"));
    site.post(
        &format!("/manage/domains/{other}/colors"),
        &site.admin,
        &[("mode", "site")],
    )
    .await;
    let body = layout_body(site.db(), &key).await.unwrap();
    assert!(
        body.contains("\"skin\":\"default\"") && !body.contains("colors"),
        "{body}"
    );
    assert!(there().await.contains("c=0f766ef97316"));
    // A document with nothing of its own is deleted.
    site.post(
        &format!("/manage/domains/{other}/skin"),
        &site.admin,
        &[("choice", "")],
    )
    .await;
    assert_eq!(layout_body(site.db(), &key).await, None);
    assert_eq!(
        site.post(
            "/manage/domains/999/colors",
            &site.admin,
            &[("mode", "skin")]
        )
        .await
        .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        scalar(
            site.db(),
            "SELECT COUNT(*) FROM gonof_common_log WHERE type='skin.colors'"
        )
        .await,
        4
    );
    site.services.cleanup().await.unwrap();
}

#[tokio::test]
async fn a_domain_color_preview_shows_on_that_domain_and_publishes_there() {
    let site = Site::new(&[]).await;
    for sql in [
        format!(
            "INSERT INTO gonof_common_site_domain(site_url,dateline) VALUES('{TEST_SITE_URL}',1)"
        ),
        format!(
            "INSERT INTO gonof_common_site_domain(site_url,site_name,dateline) VALUES('{OTHER}','Other',1)"
        ),
    ] {
        execute(site.db(), &sql).await;
    }
    test_support::set_setting(site.db(), "settings.domains.enabled", "true")
        .await
        .unwrap();
    site.services.global.clear_local();
    let other: i64 = scalar(
        site.db(),
        &format!("SELECT domain_id FROM gonof_common_site_domain WHERE site_url='{OTHER}'"),
    )
    .await;
    let form = site
        .get(&format!("/manage/domains/{other}"), Some(&site.admin))
        .await;
    assert!(form.html.contains("name=\"operation\" value=\"preview\""));
    // Previewing saves nothing and sets the preview cookie for this domain.
    let started = site
        .post(
            &format!("/manage/domains/{other}/colors"),
            &site.admin,
            &[
                ("mode", "own"),
                ("primary", "#e11d48"),
                ("secondary", "#7c3aed"),
                ("operation", "preview"),
            ],
        )
        .await;
    assert_eq!(started.location, "/", "{}", started.html);
    assert!(
        layout_body(site.db(), &format!("settings.domain_layout.{other}.body"))
            .await
            .is_none()
    );
    let cookie = started
        .cookies
        .iter()
        .find(|cookie| cookie.starts_with("gonof_skin_preview__port58833="))
        .expect("the preview cookie")
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    let cookies = vec![format!("gonof_session__port58833={}", site.admin.0), cookie];
    // On that domain the administrator sees the colors; on the main domain the page keeps its own, with the bar.
    let there = site.get_on(OTHER, "/", &cookies).await;
    assert!(skin_href(&there.html).contains("c=e11d487c3aed"));
    assert!(there.html.contains("data-skin-preview"));
    let here = site.get_on(TEST_SITE_URL, "/", &cookies).await;
    assert!(
        !skin_href(&here.html).contains("c="),
        "{}",
        skin_href(&here.html)
    );
    assert!(here.html.contains("data-skin-preview"));
    // Nobody else sees them.
    assert!(!skin_href(&site.get_on(OTHER, "/", &[]).await.html).contains("c="));
    // Publishing from the bar saves them as the domain's colors.
    let published = site
        .post_with(
            "/manage/skins/preview/publish",
            &site.admin,
            &cookies[1..],
            &[],
        )
        .await;
    assert_eq!(
        published.location,
        format!("/manage/domains/{other}?colors=saved"),
        "{}",
        published.html
    );
    assert!(skin_href(&site.get_on(OTHER, "/", &[]).await.html).contains("c=e11d487c3aed"));
    assert!(!skin_href(&site.get("/", None).await.html).contains("c="));
    site.services.cleanup().await.unwrap();
}

#[tokio::test]
async fn a_color_preview_is_only_seen_by_the_administrator_who_started_it() {
    let site = Site::new(&[("ruled", &ruled_dir())]).await;
    let started = site
        .post(
            "/manage/appearance/colors/preview",
            &site.admin,
            &[("primary", "#e11d48"), ("secondary", "#7c3aed")],
        )
        .await;
    assert_eq!(started.location, "/", "{}", started.html);
    let cookie = started
        .cookies
        .iter()
        .find(|cookie| cookie.starts_with("gonof_skin_preview__port58833="))
        .expect("the preview cookie")
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    let admin_cookies = vec![
        format!("gonof_session__port58833={}", site.admin.0),
        cookie.clone(),
    ];
    let previewed = site.get_on(TEST_SITE_URL, "/", &admin_cookies).await;
    let href = skin_href(&previewed.html);
    assert!(href.contains("c=e11d487c3aed"), "{href}");
    assert!(previewed.html.contains("data-skin-preview"));
    assert!(
        previewed
            .html
            .contains(&gono_forum_web::i18n::Lang::default().skin_preview_colors_bar("Default"))
    );
    assert_eq!(previewed.cache, "private, no-store");
    // The administrator gets the previewed colors, kept out of shared caches; anyone else the skin's own colors.
    let own = site
        .get_on(TEST_SITE_URL, &unescape(&href), &admin_cookies)
        .await;
    assert_eq!(own.cache, "private, max-age=31536000, immutable");
    assert!(own.html.contains("--primary-bg: #e11d48;"));
    let theirs = site.get(&unescape(&href), None).await;
    assert_eq!(theirs.cache, "no-cache");
    assert!(!theirs.html.contains("with the seed colors"));
    // A preview whose variant was never compiled for a page (another process, or evicted) is compiled for its
    // administrator alone: not for another member holding the same cookie, nor for a cookie of other colors.
    let fresh = site
        .post(
            "/manage/appearance/colors/preview",
            &site.admin,
            &[("primary", "#1e3a8a"), ("secondary", "#fef08a")],
        )
        .await;
    let fresh_cookie = fresh
        .cookies
        .iter()
        .find(|cookie| cookie.starts_with("gonof_skin_preview__port58833="))
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    let fresh_path = format!(
        "/skin/default.css?c=1e3a8afef08a&v={}",
        skins::DEFAULT_SKIN
            .colored(seeds("#1e3a8a", "#fef08a"))
            .version_hash
    );
    let before = site.compiled().await;
    for cookies in [
        vec![
            format!("gonof_session__port58833={}", site.member.0),
            fresh_cookie.clone(),
        ],
        vec![
            format!("gonof_session__port58833={}", site.admin.0),
            cookie.clone(),
        ],
        vec![fresh_cookie.clone()],
    ] {
        let refused = site.get_on(TEST_SITE_URL, &fresh_path, &cookies).await;
        assert_eq!(refused.cache, "no-cache");
        assert!(!refused.html.contains("with the seed colors"));
    }
    assert_eq!(site.compiled().await, before);
    let compiled = site
        .get_on(
            TEST_SITE_URL,
            &fresh_path,
            &[
                format!("gonof_session__port58833={}", site.admin.0),
                fresh_cookie,
            ],
        )
        .await;
    assert_eq!(compiled.cache, "private, max-age=31536000, immutable");
    assert!(compiled.html.contains("--primary-bg: #1e3a8a;"));
    assert_eq!(site.compiled().await, before + 1);
    // Nobody else sees it, and nothing was saved.
    assert!(!skin_href(&site.get("/", None).await.html).contains("c="));
    let member = site
        .get_on(
            TEST_SITE_URL,
            "/",
            &[
                format!("gonof_session__port58833={}", site.member.0),
                cookie.clone(),
            ],
        )
        .await;
    assert!(!skin_href(&member.html).contains("c="));
    assert!(!member.html.contains("data-skin-preview"));
    assert_eq!(
        layout_body(site.db(), "settings.layout.body")
            .await
            .as_deref(),
        Some("")
    );
    // A preview of a skin shows the site's colors over it.
    site.post(
        "/manage/appearance/colors",
        &site.admin,
        &[("primary", "#0f766e"), ("secondary", "#f97316")],
    )
    .await;
    let skin_preview = site
        .post(
            "/manage/skins/preview",
            &site.admin,
            &[("choice", "default:")],
        )
        .await;
    let skin_cookie = skin_preview
        .cookies
        .iter()
        .find(|cookie| cookie.starts_with("gonof_skin_preview__port58833="))
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    let page = site
        .get_on(
            TEST_SITE_URL,
            "/",
            &[
                format!("gonof_session__port58833={}", site.admin.0),
                skin_cookie,
            ],
        )
        .await;
    assert!(skin_href(&page.html).contains("c=0f766ef97316"));
    // So does a preview of another skin; its stylesheet with those colors is the previewing administrator's alone.
    let other_skin = site
        .post(
            "/manage/skins/preview",
            &site.admin,
            &[("choice", "ruled:")],
        )
        .await;
    let other_cookie = other_skin
        .cookies
        .iter()
        .find(|cookie| cookie.starts_with("gonof_skin_preview__port58833="))
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    let other_cookies = vec![
        format!("gonof_session__port58833={}", site.admin.0),
        other_cookie,
    ];
    let page = site.get_on(TEST_SITE_URL, "/", &other_cookies).await;
    let ruled = unescape(&skin_href(&page.html));
    assert!(
        ruled.starts_with("/skin/ruled.css?c=0f766ef97316&v="),
        "{ruled}"
    );
    let own = site.get_on(TEST_SITE_URL, &ruled, &other_cookies).await;
    assert_eq!(own.cache, "private, max-age=31536000, immutable");
    assert!(
        own.html
            .contains("with the seed colors #0f766e and #f97316")
    );
    let theirs = site.get(&ruled, None).await;
    assert_eq!(theirs.cache, "no-cache");
    assert!(!theirs.html.contains("with the seed colors"));
    // Publishing the color preview saves its colors and ends it.
    let published = site
        .post_with(
            "/manage/skins/preview/publish",
            &site.admin,
            std::slice::from_ref(&cookie),
            &[],
        )
        .await;
    assert_eq!(
        published.location, "/manage/appearance/colors?saved=saved",
        "{}",
        published.html
    );
    assert!(
        published
            .cookies
            .iter()
            .any(|c| c.starts_with("gonof_skin_preview__port58833=;") && c.contains("Max-Age=0"))
    );
    assert!(skin_href(&site.get("/", None).await.html).contains("c=e11d487c3aed"));
    assert_eq!(
        scalar(
            site.db(),
            "SELECT COUNT(*) FROM gonof_common_log WHERE type='skin.colors'"
        )
        .await,
        2
    );
    assert_eq!(
        scalar(
            site.db(),
            "SELECT COUNT(*) FROM gonof_common_log WHERE type='skin.select'"
        )
        .await,
        0
    );
    site.services.cleanup().await.unwrap();
}

#[tokio::test]
async fn forms_shown_for_a_deleted_import_leave_a_newer_one_under_the_same_id_alone() {
    let site = Site::new(&[]).await;
    site.import_ruled().await;
    let first = ruled_column(site.db(), "content_hash").await;
    // An administrator opens the skins page (its delete form for Ruled 1.0.0) and the confirmation of importing the
    // same pack again (the row it replaces), and leaves both open.
    let page = site.get("/manage/skins", Some(&site.admin)).await;
    let version = hidden(&page.html, "version");
    assert_eq!(version, "1");
    let again = site.upload(&site.admin, &ruled_pack()).await;
    assert!(again.html.contains("data-skin-confirm"), "{}", again.html);
    // Meanwhile Ruled is deleted and another pack imported under its id: its row starts at version 1 again.
    let deleted = site
        .post(
            "/manage/skins/ruled/delete",
            &site.admin,
            &[("version", "1"), ("content_hash", &first)],
        )
        .await;
    assert_eq!(
        deleted.location, "/manage/skins?saved=deleted",
        "{}",
        deleted.html
    );
    let (mut newer, _) = skins::read_dir(&ruled_dir()).unwrap();
    newer.manifest.version = "2.0.0".into();
    site.import_pack(&skins::pack(&newer)).await;
    assert_eq!(ruled_column(site.db(), "skin_version").await, "2.0.0");
    assert_eq!(
        scalar(
            site.db(),
            "SELECT version FROM gonof_common_skin WHERE skin_id='ruled'"
        )
        .await,
        1
    );
    let second = ruled_column(site.db(), "content_hash").await;
    assert_ne!(second, first);

    // The old delete form names version 1 and the old pack's hash: refused, the newer import stays.
    let stale = site
        .post(
            "/manage/skins/ruled/delete",
            &site.admin,
            &[("version", &version), ("content_hash", &first)],
        )
        .await;
    assert_eq!(stale.status, StatusCode::CONFLICT, "{}", stale.location);
    assert!(
        stale
            .html
            .contains(gono_forum_web::i18n::Lang::EN.skin_error_changed())
    );
    assert_eq!(ruled_column(site.db(), "skin_version").await, "2.0.0");
    // The old confirmation replaces version 1 of the old pack: it asks again instead of replacing 2.0.0.
    let replaced = site
        .post(
            "/manage/skins/import/confirm",
            &site.admin,
            &[
                ("replaces", "1"),
                ("replaces_hash", &first),
                ("digest", &hidden(&again.html, "digest")),
                ("pack", &hidden(&again.html, "pack")),
            ],
        )
        .await;
    assert_eq!(replaced.status, StatusCode::OK, "{}", replaced.location);
    assert!(replaced.html.contains("data-skin-confirm"));
    assert!(
        replaced
            .html
            .contains(&format!("name=\"replaces_hash\" value=\"{second}\""))
    );
    assert_eq!(ruled_column(site.db(), "skin_version").await, "2.0.0");
    assert_eq!(
        scalar(
            site.db(),
            "SELECT COUNT(*) FROM gonof_common_log WHERE type='skin.import'"
        )
        .await,
        2
    );

    // The forms carry the row they were shown for, so the current ones work.
    let page = site.get("/manage/skins", Some(&site.admin)).await;
    assert_eq!(hidden(&page.html, "content_hash"), second);
    let deleted = site
        .post(
            "/manage/skins/ruled/delete",
            &site.admin,
            &[("version", "1"), ("content_hash", &second)],
        )
        .await;
    assert_eq!(
        deleted.location, "/manage/skins?saved=deleted",
        "{}",
        deleted.html
    );
    site.services.cleanup().await.unwrap();
}

/// The skin stylesheet and the static assets are sent compressed when the browser accepts it, with a weak validator
/// where there is one; pages are not (`static_files::compressed`).
#[tokio::test]
async fn stylesheets_and_assets_are_compressed_and_pages_are_not() {
    use std::io::Read;
    let site = Site::new(&[]).await;
    let fetch = |path: &str, accept: Option<&str>| {
        let mut request = Site::base(TEST_SITE_URL, "GET", path, &[]);
        if let Some(accept) = accept {
            request = request.header(header::ACCEPT_ENCODING, accept);
        }
        site.app
            .clone()
            .oneshot(request.body(Body::empty()).unwrap())
    };
    let bytes = |response: axum::response::Response| async move {
        response
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes()
            .to_vec()
    };
    let href = skins::DEFAULT_SKIN.href();
    let plain = fetch(&href, None).await.unwrap();
    assert!(!plain.headers().contains_key(header::CONTENT_ENCODING));
    let plain = bytes(plain).await;

    let gzip = fetch(&href, Some("gzip")).await.unwrap();
    assert_eq!(gzip.status(), StatusCode::OK);
    assert_eq!(gzip.headers()[header::CONTENT_ENCODING], "gzip");
    assert_eq!(gzip.headers()[header::VARY], "accept-encoding");
    assert_eq!(
        gzip.headers()[header::CACHE_CONTROL],
        "public, max-age=31536000, immutable"
    );
    let packed = bytes(gzip).await;
    assert!(
        packed.len() * 3 < plain.len(),
        "{} of {}",
        packed.len(),
        plain.len()
    );
    let mut text = Vec::new();
    flate2::read::GzDecoder::new(&packed[..])
        .read_to_end(&mut text)
        .unwrap();
    assert_eq!(text, plain);

    let br = fetch(&href, Some("gzip, deflate, br")).await.unwrap();
    assert_eq!(br.headers()[header::CONTENT_ENCODING], "br");

    // The generated translation catalog, under /static like the assets (the test instance has no asset directory;
    // static_files' own tests cover the files).
    let catalog = fetch("/static/i18n/en.js", Some("br")).await.unwrap();
    assert_eq!(catalog.status(), StatusCode::OK);
    assert_eq!(catalog.headers()[header::CONTENT_ENCODING], "br");

    // Pages carry tokens beside text visitors can put there, so they stay uncompressed.
    let page = fetch("/", Some("gzip, br")).await.unwrap();
    assert_eq!(page.status(), StatusCode::OK);
    assert!(!page.headers().contains_key(header::CONTENT_ENCODING));
    site.services.cleanup().await.unwrap();
}

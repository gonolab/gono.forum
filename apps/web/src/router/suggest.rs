//! Search suggestions `/api/suggest?q=…` for the search-suggest behavior module (docs/skins.md, "Behavior modules"):
//! the first threads thread search would list for the words and the first members member search would list, for
//! the menu under the header's search box.
use super::extract::Page;
use super::*;
use serde_json::json;

pub(super) fn routes() -> Router<Arc<AppState>> {
    Router::new().route("/api/suggest", get(suggest))
}

#[derive(Default, Deserialize)]
struct SuggestQuery {
    #[serde(default)]
    q: String,
}

/// Threads and members suggested for one query.
const SUGGESTED: usize = 5;
/// Shorter words suggest nothing: almost every title holds a single character.
const SUGGEST_MIN_CHARS: usize = 2;

/// `{"threads": [{"title", "href"}], "members": [{"name", "href"}], "all": "/search?q=…"}`: the first
/// [`SUGGESTED`] threads of `/search` for the words (latest reply first, the same scope, blocks and cache as page 1
/// of thread search, so a visitor's suggestions come from the cached list) and the first [`SUGGESTED`] members of
/// `/search/users` (the same username prefix and visibility). Words shorter than [`SUGGEST_MIN_CHARS`] characters
/// suggest nothing and read nothing; longer than thread search allows, 400. Like every page, the answer is private and
/// not stored.
async fn suggest(Page(state): Page, Query(query): Query<SuggestQuery>) -> Response {
    let q = query.q.trim();
    if q.len() > SEARCH_MAX_BYTES {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let respond = |value: serde_json::Value| {
        let mut response = value.to_string().into_response();
        response.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/json; charset=utf-8"),
        );
        response
    };
    if q.chars().count() < SUGGEST_MIN_CHARS {
        return respond(json!({ "threads": [], "members": [], "all": "" }));
    }
    let viewer_uid = state.viewer.session.as_ref().map(|s| s.member.uid);
    let blocked = match viewer_uid {
        Some(uid) => match content::blocked_authors(&state.db, uid).await {
            Ok(blocked) => blocked,
            Err(error) => return database_error(&state, error),
        },
        None => Vec::new(),
    };
    // As thread search: site-wide, the readable boards minus those the member hid from the timeline or blocked.
    let excluded = state.frame.forum_filters.timeline_excluded();
    let forums = state.frame.listable_forums(&excluded);
    let viewer = content::ListViewer {
        uid: viewer_uid,
        forums: &forums,
        blocked_uids: &blocked,
    };
    let page_size = usize::try_from(state.frame.settings.display.threads_per_page).unwrap_or(0);
    let threads = match content::cached_list_threads_for_viewer(
        &state.db,
        &content::ListScope::All,
        Sort::Latest,
        Some(q),
        None,
        &state.timed_cache(),
        1,
        page_size,
        viewer,
    )
    .await
    {
        Ok(page) => page.threads,
        Err(error) => return database_error(&state, error),
    };
    let flat = state.frame.reading.flat;
    let threads: Vec<serde_json::Value> = threads
        .into_iter()
        .take(SUGGESTED)
        .map(|thread| {
            json!({
                "title": thread.title,
                "href": crate::site::href(urls::thread(thread.id, 1, flat)),
            })
        })
        .collect();
    let members = match content::members::search(&state.db, q, 1, viewer_uid).await {
        Ok(found) => found.members,
        Err(error) => return database_error(&state, error),
    };
    let members: Vec<serde_json::Value> = members
        .into_iter()
        .take(SUGGESTED)
        .map(|member| {
            json!({
                "name": member.username,
                "href": crate::site::href(format!("/space/{}", member.uid)),
            })
        })
        .collect();
    respond(json!({
        "threads": threads,
        "members": members,
        "all": crate::site::href(urls::search(q, Sort::Latest, 1)),
    }))
}

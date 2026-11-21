//! The poster avatars of thread lists (docs/queries.md, "List posters"): a list page reads the authors of its threads'
//! latest floors in one statement on the post primary key, and each thread keeps the distinct authors of its last 30
//! visible floors other than its own author, at most four, the most recent last, without deleted accounts. The check
//! is differential: the reference is computed in code from the raw post and member rows.
use std::sync::Arc;

use gono_forum_web::{
    content::{self, ListScope, ListViewer, posters},
    db::{self, Database},
    debug::trace::{self, QuerySource, RequestProfile},
    test_support::{self, TestFixture},
    urls::Sort,
};

/// The fixture's long thread: 79 floors, so the window leaves its early floors out.
const LONG: i64 = 103;

async fn execute(db: &Database, sql: &str) {
    db::query(sql).execute(db.executor()).await.unwrap();
}

/// The recent posters of `tid` by the rules, from the raw rows: visible floors after the opening post among the last
/// [`posters::WINDOW`], authors that exist and are not deleted, the thread's author left out, distinct by their latest
/// floor, the last [`posters::KEPT`].
async fn reference(db: &Database, tid: i64) -> Vec<i64> {
    let (author, highest): (Option<i64>, i64) = {
        let row = db::query("SELECT authorid,maxposition FROM gonof_forum_thread WHERE tid=?")
            .bind(tid)
            .fetch_one(db.executor())
            .await
            .unwrap();
        (
            row.try_get("authorid").unwrap(),
            row.try_get("maxposition").unwrap(),
        )
    };
    let rows = db::query(
        "SELECT p.position,p.authorid,p.invisible,p.deleted_at,p.erased_at,p.root_invisible,m.account_state FROM gonof_forum_post p LEFT JOIN gonof_common_member m ON m.uid=p.authorid WHERE p.tid=? ORDER BY p.position",
    )
    .bind(tid)
    .fetch_all(db.executor())
    .await
    .unwrap();
    let mut floors = Vec::new();
    for row in rows {
        let position: i64 = row.try_get("position").unwrap();
        let hidden = ["invisible", "deleted_at", "erased_at", "root_invisible"]
            .iter()
            .any(|column| row.try_get::<i64, _>(*column).unwrap() != 0);
        let state: Option<String> = row.try_get("account_state").unwrap();
        let uid: Option<i64> = row.try_get("authorid").unwrap();
        if position > 1
            && position > highest - posters::WINDOW
            && !hidden
            && state.is_some_and(|state| state != "deleted")
            && let Some(uid) = uid
        {
            floors.push(uid);
        }
    }
    let mut latest_first: Vec<i64> = Vec::new();
    for uid in floors.into_iter().rev() {
        if Some(uid) != author && !latest_first.contains(&uid) {
            latest_first.push(uid);
        }
    }
    latest_first.truncate(posters::KEPT);
    latest_first.reverse();
    latest_first
}

#[tokio::test]
async fn a_list_page_reads_its_posters_in_one_statement_on_the_post_primary_key() {
    let f = TestFixture::migrated().await.unwrap();
    let db = &f.db;
    content::seed_forums(db).await.unwrap();
    content::seed_fixture(db).await.unwrap();
    // Among the long thread's latest floors: one hidden, one withdrawn, and the author of the last one deleted, so
    // each rule leaves someone out.
    let highest: i64 = db::query_scalar("SELECT maxposition FROM gonof_forum_thread WHERE tid=?")
        .bind(LONG)
        .fetch_one(db.executor())
        .await
        .unwrap();
    execute(
        db,
        &format!(
            "UPDATE gonof_forum_post SET invisible=1 WHERE tid={LONG} AND position={}",
            highest - 2
        ),
    )
    .await;
    execute(
        db,
        &format!(
            "UPDATE gonof_forum_post SET deleted_at=1 WHERE tid={LONG} AND position={}",
            highest - 4
        ),
    )
    .await;
    let last_author: i64 =
        db::query_scalar("SELECT authorid FROM gonof_forum_post WHERE tid=? AND position=?")
            .bind(LONG)
            .bind(highest)
            .fetch_one(db.executor())
            .await
            .unwrap();
    execute(
        db,
        &format!("UPDATE gonof_common_member SET account_state='deleted' WHERE uid={last_author}"),
    )
    .await;
    test_support::refresh_listing(db).await.unwrap();

    let forums = content::anonymous_forums(db).await.unwrap();
    let viewer = ListViewer {
        forums: &forums,
        ..ListViewer::default()
    };
    let profile = Arc::new(RequestProfile::new());
    let page = trace::scope(
        profile.clone(),
        Box::pin(content::list_scope_for_viewer(
            db,
            &ListScope::All,
            Sort::Latest,
            None,
            None,
            1,
            20,
            viewer,
        )),
    )
    .await
    .unwrap();
    assert!(page.threads.iter().any(|thread| thread.id == LONG as u64));
    let mut with_posters = 0;
    for thread in &page.threads {
        let tid = i64::try_from(thread.id).unwrap();
        let listed: Vec<i64> = thread
            .recent_posters
            .iter()
            .map(|poster| poster.uid)
            .collect();
        assert_eq!(listed, reference(db, tid).await, "thread {tid}");
        assert!(
            thread
                .recent_posters
                .iter()
                .all(|poster| !poster.name.is_empty())
        );
        with_posters += usize::from(!listed.is_empty());
    }
    assert!(with_posters > 1, "the fixture's threads have replies");
    let long = page
        .threads
        .iter()
        .find(|thread| thread.id == LONG as u64)
        .unwrap();
    assert_eq!(long.recent_posters.len(), posters::KEPT);
    assert!(
        long.recent_posters
            .iter()
            .all(|poster| poster.uid != last_author)
    );

    // One statement for the whole page, ranges on the post primary key.
    let statements: Vec<_> = profile
        .snapshot()
        .into_iter()
        .filter(|record| {
            record.source == QuerySource::Application
                && record.sql.contains("FROM gonof_forum_post p")
        })
        .collect();
    assert_eq!(statements.len(), 1, "{statements:?}");
    let record = &statements[0];
    assert!(
        !record.sql.contains("(SELECT") && !record.sql.contains("UNION"),
        "{}",
        record.sql
    );
    if db.backend() == db::Backend::Sqlite {
        let plan = test_support::sqlite_plan(db, &record.expanded_sql)
            .await
            .unwrap();
        assert!(
            plan.iter().any(|step| step.starts_with("SEARCH p USING ")
                && (step.contains("PRIMARY KEY")
                    || step.contains("sqlite_autoindex_gonof_forum_post_1"))
                && step.contains("tid=? AND position>?")),
            "{plan:?}"
        );
        assert!(
            !plan
                .iter()
                .any(|step| step.contains("TEMP B-TREE") || step == "SCAN p"),
            "{plan:?}"
        );
    } else {
        let plan = db::query(&format!("EXPLAIN {}", record.expanded_sql))
            .fetch_all(db.executor())
            .await
            .unwrap();
        let mut seen = false;
        for row in plan {
            let text = |column: &str| {
                let ordinal = row
                    .columns()
                    .iter()
                    .position(|c| c.name() == column)
                    .unwrap();
                row.try_get::<Option<Vec<u8>>, _>(ordinal)
                    .unwrap()
                    .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
                    .unwrap_or_default()
            };
            match text("table").as_str() {
                "p" => {
                    seen = true;
                    assert_eq!(
                        (text("type"), text("key")),
                        ("range".into(), "PRIMARY".into())
                    );
                    assert!(!text("Extra").contains("filesort"), "{}", text("Extra"));
                }
                "m" => assert_eq!(
                    (text("type"), text("key")),
                    ("eq_ref".into(), "PRIMARY".into())
                ),
                other => panic!("unexpected table {other}"),
            }
        }
        assert!(seen);
    }
    f.cleanup().await.unwrap();
}

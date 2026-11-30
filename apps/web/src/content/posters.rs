//! The members who wrote a listed thread's latest floors, for the poster avatars of thread lists (docs/queries.md,
//! "List posters"; docs/skins.md, "List rows").
//!
//! - A list page reads them in one statement after its rows ([`attach`]): for every thread on the page with replies,
//!   the range of its last [`WINDOW`] floors on the post primary key `(tid, position)`, the ranges joined with `OR`, and
//!   each floor's author by the member primary key for the name and the account state. A page reads at most
//!   [`WINDOW`] floors per thread, however long the threads are. The statement has no `ORDER BY`: SQLite reads the
//!   ranges one index search each and would sort their union in a temporary B-tree, so the rows, bounded by the
//!   window, are put in floor order in code.
//! - Floors that are hidden, withdrawn or erased, under a hidden floor, or without an author do not count; neither do
//!   deleted accounts.
//! - The posters go into the anonymous list cache with the rows. A reply moves the thread's `lastpost` and the list
//!   version; moderation and account changes advance the site-wide content version; so the cache key changes with
//!   every change that can change them. What depends on the visitor (members they blocked) is left out when the row is
//!   shown.
use crate::db::{self, Database};
use anyhow::Result;
use serde::{Deserialize, Serialize};

/// How many of a thread's latest floors are read for its posters.
pub const WINDOW: i64 = 30;

/// How many recent posters a thread keeps, besides its author: a row shows at most five avatars, the author first.
pub const KEPT: usize = 4;

/// How many of a thread's members the thread summary shows ([`participants`]).
pub const SUMMARY_PEOPLE: i64 = 5;

/// The likes and the most active members of a thread, for the thread summary under a skin with
/// `frame.thread_participants` (docs/skins.md, "Optional elements").
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Participants {
    /// The likes of the thread's floors that count (neither hidden, withdrawn nor erased, nor under a hidden floor),
    /// the opening post's included.
    pub likes: i64,
    /// The members with the most posts in the thread that count (`gonof_forum_thread_poster`), most first and ties
    /// by uid, at most [`SUMMARY_PEOPLE`]; deleted accounts and members the reader blocked are left out.
    pub people: Vec<Poster>,
}

/// The thread summary's likes and people in one statement (docs/queries.md, "Thread page"): the thread row by its
/// primary key; the likes as the sum of `reactions` over the thread's floors on the post primary key `(tid,
/// position)`; and the people from the thread's rows of `gonof_forum_thread_poster` (its primary key `(tid, uid)`),
/// each joined to the member by primary key, without those the reader (`reader`, 0 for a visitor) blocked, sorted by
/// their posts and cut to [`SUMMARY_PEOPLE`] in a derived table that the thread row joins, so a thread without people
/// still answers its likes.
pub async fn participants(database: &Database, tid: i64, reader: i64) -> Result<Participants> {
    let sql = format!(
        "SELECT x.uid,x.username,(SELECT COALESCE(CAST(SUM(p.reactions) AS SIGNED),0) FROM gonof_forum_post p WHERE p.tid=t.tid AND {}) AS likes \
         FROM gonof_forum_thread t LEFT JOIN (SELECT c.uid,m.username,c.posts FROM gonof_forum_thread_poster c \
         JOIN gonof_common_member m ON m.uid=c.uid WHERE c.tid=? AND c.posts>0 AND m.account_state<>'deleted' \
         AND NOT EXISTS (SELECT 1 FROM gonof_home_member_block b WHERE b.uid=? AND b.blocked_uid=c.uid) \
         ORDER BY c.posts DESC,c.uid LIMIT {SUMMARY_PEOPLE}) x ON 1=1 WHERE t.tid=? ORDER BY x.posts DESC,x.uid",
        super::post_visible("p")
    );
    let rows = db::query(&sql)
        .bind(tid)
        .bind(reader)
        .bind(tid)
        .fetch_all(database.executor())
        .await?;
    let mut found = Participants::default();
    for row in rows {
        found.likes = row.try_get::<i64, _>("likes")?.max(0);
        if let Some(uid) = row.try_get::<Option<i64>, _>("uid")? {
            found.people.push(Poster {
                uid,
                name: row.try_get("username")?,
            });
        }
    }
    Ok(found)
}

/// How much a thread holds to read, for the thread summary's reading time and link count under a skin with
/// `frame.thread_participants` (docs/skins.md, "Optional elements").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reading {
    /// The characters of the floors that count (neither hidden, withdrawn nor erased, nor under a hidden floor), in
    /// their Markdown source.
    pub characters: i64,
    /// The addresses in those floors: each `://` of their source.
    pub links: i64,
    /// The replies among them with likes, which the most liked replies show (`content::load_top_replies`, at most
    /// `content::TOP_REPLIES` of them).
    pub liked_replies: i64,
}

/// The characters read in a minute for the summary's reading time: between English (some 230 words, about 1,200
/// characters) and Chinese (about 400 characters), as Discourse estimates a topic's reading time from its length.
pub const CHARACTERS_PER_MINUTE: i64 = 500;

impl Reading {
    /// The whole minutes the thread takes to read, rounded up; 0 for a thread without words.
    pub fn minutes(self) -> i64 {
        (self.characters.max(0) + CHARACTERS_PER_MINUTE - 1) / CHARACTERS_PER_MINUTE
    }
}

/// The length, the links and the liked replies of a thread's floors that count, in one statement over the thread's
/// range of the post primary key `(tid, position)` (docs/queries.md, "Thread page"). MySQL's `LENGTH` counts bytes
/// and SQLite's characters, so the SQLite text is written here: `CHAR_LENGTH` on MySQL, `length` on SQLite.
pub async fn reading(database: &Database, tid: i64) -> Result<Reading> {
    let visible = super::post_visible("p");
    let mysql = format!(
        "SELECT COALESCE(CAST(SUM(CHAR_LENGTH(p.message)) AS SIGNED),0) AS characters,\
         COALESCE(CAST(SUM((CHAR_LENGTH(p.message)-CHAR_LENGTH(REPLACE(p.message,'://',''))) DIV 3) AS SIGNED),0) AS links,\
         COALESCE(CAST(SUM(CASE WHEN p.first=0 AND p.reactions>0 THEN 1 ELSE 0 END) AS SIGNED),0) AS liked_replies \
         FROM gonof_forum_post p WHERE p.tid=? AND {visible}"
    );
    let sqlite = format!(
        "SELECT COALESCE(CAST(SUM(length(p.message)) AS INTEGER),0) AS characters,\
         COALESCE(CAST(SUM((length(p.message)-length(replace(p.message,'://','')))/3) AS INTEGER),0) AS links,\
         COALESCE(CAST(SUM(CASE WHEN p.first=0 AND p.reactions>0 THEN 1 ELSE 0 END) AS INTEGER),0) AS liked_replies \
         FROM gonof_forum_post p WHERE p.tid=? AND {visible}"
    );
    let row = db::query(&mysql)
        .sqlite(&sqlite)
        .bind(tid)
        .fetch_one(database.executor())
        .await?;
    Ok(Reading {
        characters: row.try_get::<i64, _>("characters")?.max(0),
        links: row.try_get::<i64, _>("links")?.max(0),
        liked_replies: row.try_get::<i64, _>("liked_replies")?.max(0),
    })
}

/// A member who wrote one of a thread's latest floors.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct Poster {
    pub uid: i64,
    pub name: String,
}

/// Adds the recent posters to a page of threads (`Thread::recent_posters`): the distinct authors of each thread's
/// last [`WINDOW`] floors other than the thread's author, at most [`KEPT`], ordered by their latest floor with the most
/// recent last. Threads without replies, withdrawn and erased threads get none, and when no thread qualifies nothing
/// is queried.
pub async fn attach(database: &Database, threads: &mut [super::Thread]) -> Result<()> {
    let mut ranges = Vec::new();
    for thread in threads.iter() {
        if thread.withdrawn || thread.erased || thread.max_position < 2 {
            continue;
        }
        ranges.push((
            i64::try_from(thread.id)?,
            (thread.max_position - WINDOW).max(1),
        ));
    }
    if ranges.is_empty() {
        return Ok(());
    }
    let sql = format!(
        "SELECT p.tid,p.position,p.authorid,m.username,m.account_state FROM gonof_forum_post p FORCE INDEX (PRIMARY) JOIN gonof_common_member m ON m.uid=p.authorid WHERE ({}) AND {}",
        vec!["(p.tid=? AND p.position>?)"; ranges.len()].join(" OR "),
        super::post_visible("p")
    );
    let mut query = db::query(&sql);
    for (tid, after) in &ranges {
        query = query.bind(*tid).bind(*after);
    }
    let rows = query.fetch_all(database.executor()).await?;
    let mut floors = Vec::with_capacity(rows.len());
    for row in rows {
        if db::text(&row, "account_state")? == "deleted" {
            continue;
        }
        floors.push((
            (
                row.try_get::<i64, _>("tid")?,
                row.try_get::<i64, _>("position")?,
            ),
            Poster {
                uid: row.try_get("authorid")?,
                name: row.try_get("username")?,
            },
        ));
    }
    floors.sort_by_key(|(floor, _)| *floor);
    for thread in threads.iter_mut() {
        let Ok(tid) = i64::try_from(thread.id) else {
            continue;
        };
        thread.recent_posters = recent(
            floors
                .iter()
                .filter(|((of, _), _)| *of == tid)
                .map(|(_, poster)| poster),
            thread.authorid,
        );
    }
    Ok(())
}

/// The distinct posters of floors given in floor order, without `author`, ordered by their latest floor (most recent
/// last), the last [`KEPT`] of them.
fn recent<'a>(
    floors: impl DoubleEndedIterator<Item = &'a Poster>,
    author: Option<i64>,
) -> Vec<Poster> {
    let mut latest_first: Vec<Poster> = Vec::new();
    for poster in floors.rev() {
        if Some(poster.uid) == author || latest_first.iter().any(|seen| seen.uid == poster.uid) {
            continue;
        }
        latest_first.push(poster.clone());
        if latest_first.len() == KEPT {
            break;
        }
    }
    latest_first.reverse();
    latest_first
}

#[cfg(test)]
mod tests {
    use super::*;

    fn poster(uid: i64) -> Poster {
        Poster {
            uid,
            name: format!("m{uid}"),
        }
    }

    #[test]
    fn posters_are_distinct_without_the_author_and_end_with_the_latest() {
        let floors: Vec<Poster> = [1, 2, 3, 2, 1, 4, 5, 6, 5].map(poster).to_vec();
        let uids = |author| {
            recent(floors.iter(), author)
                .into_iter()
                .map(|poster| poster.uid)
                .collect::<Vec<_>>()
        };
        // 5 wrote the last floor; 1 is the author; the four most recent others are 2, 4, 6 and 5.
        assert_eq!(uids(Some(1)), [2, 4, 6, 5]);
        assert_eq!(uids(None), [1, 4, 6, 5]);
        assert!(recent([].iter(), Some(1)).is_empty());
        assert!(recent([poster(1)].iter(), Some(1)).is_empty());
    }
}

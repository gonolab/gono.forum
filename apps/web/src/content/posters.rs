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

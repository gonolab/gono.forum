# Queries

How thread lists (home page, forum pages, search, sidebars, the pinned block, feeds) and the thread page read the
database, and the copied columns and count tables that keep those reads simple. The general SQL rules are in
[architecture.md](architecture.md), "Data"; the cache layers mentioned here are described in
[settings-and-caching.md](settings-and-caching.md).

In the code and the schema a board is a *forum* (`gonof_forum_forum`, `fid`). Forums have two levels: top-level
forums and their child forums.

## Principles

- A list is one single-table statement on `gonof_forum_thread`, forced onto a narrow index that starts with the
  scope's forum id (nothing for the whole site), then `displayorder`, then the sort time. List, total and sidebar
  statements have no `UNION`, no derived table and no subquery; the capped count for search is the one exception.
- Everything that depends on the visitor (signed in or not, readable forums, blocked members) is worked out in Rust
  and written into the statement as equalities and `IN` lists, which the index's trailing columns (`visibility`,
  `fid`, `authorid`) evaluate without reading the table row.
- Page totals come from count tables maintained by the write paths, and lists stop at 1,000 pages.
- What a list row shows is on the thread row: the author name, the last replier and the top-level forum are copies.
  Forum names and URLs come from the process forum cache by `fid`, avatars by uid (`/avatar/<uid>`), so list
  statements join nothing. A page reads two more things by thread id after its rows, each in one bounded statement:
  the thumbnails and the recent posters ("Scopes and filters", "List posters").
- Counters the thread page shows live on the rows they count and change in the transaction that writes the detail
  rows.
- These rules are for read paths. Statements that recheck permissions under a lock inside write transactions keep
  the joined form (`content::PUBLIC_THREAD`, `content::readable_thread_sql`, `organization::forum_readable_sql`,
  which checks the parent forum with `EXISTS`).

## Whether a thread is listed

`displayorder` is both the pin level and the listing switch. Lists read `displayorder >= 0`.

| Value | Meaning | Written by |
| --- | --- | --- |
| 3, 2, 1 | pinned: on every forum page, in the forum family, in its own forum | pin actions in `content/edits.rs` |
| 0 | listed, not pinned | posting, unpinning, unhiding |
| −1 (`copies::HIDDEN_ORDER`) | the first post is hidden by moderation | `copies::sync_first_hidden` |
| −2 (`copies::RESERVED_ORDER`) | reserved state: not published, private, or read-restricted (`publication_state`, `visibility`, `readperm`); no write path sets these states yet | `copies::sync_first_hidden`, `copies::rebuild_listing` |

The pin actions only accept a thread whose current value is 0–3, so a hidden thread cannot be pinned. Unhiding sets
the value back to 0; the earlier pin level is not kept.

- **Thread visibility.** `visibility` is `public` or `members`; anonymous visitors get `t.visibility = 'public'`.
- **Forum readability is not on the thread row.** Readable forums come from the process forum cache (see "Process
  caches") and are written as `t.fid IN (…)`. Disabling a forum or changing its visibility rewrites no thread rows
  and no counts; it takes effect when the forum cache is cleared.
- **Withdrawn threads stay listed.** A withdrawn thread (`deleted_at`, always written in the same transaction as the
  first post's `deleted_at`) stays in lists and totals with its title replaced by a placeholder. Search, feeds, the
  sitemap and the statistics add `deleted_at = 0`.
- **Single threads.** `content::thread_visible_sql` (`t.fid IN (readable) AND t.displayorder >= 0 AND
  t.visibility …`) is the readability condition of the thread page, floor links, thread cards, member pages,
  rankings, statistics and the sitemap, so a thread with a negative `displayorder` is not found there either.
  Statements that already join the forum table (favorite, follow and notification lists) use
  `content::thread_visible_by_forum_sql`.
- **Posts.** Outside the thread page, a post is visible when `content::post_visible` holds: `invisible = 0 AND
  deleted_at = 0 AND erased_at = 0 AND root_invisible = 0`. `root_invisible` copies the parent reply's hidden flag
  onto nested replies, so the parent is not looked up.

## List indexes

| Index | Columns | Used for |
| --- | --- | --- |
| `gonof_thread_global_latest`, `_created` | `displayorder, lastpost` or `dateline`, `tid, visibility, fid, authorid` | home page, search, sidebar latest, the pin index, site feeds |
| `gonof_thread_family_latest`, `_created` | `family_fid, displayorder, …, tid, visibility, fid, authorid` | top-level forum pages (with their child forums), their feeds |
| `gonof_thread_forum_latest`, `_created` | `fid, displayorder, …, tid, visibility, authorid` | child forum pages, their feeds, forum statistics |
| `gonof_thread_category_*`, `gonof_thread_family_category_*`, `gonof_thread_forum_category_*` | as above, with `category` after the scope column | category filter |
| `gonof_thread_featured` | `digest, displayorder, lastpost, tid, visibility, family_fid, fid, authorid` | highlighted threads |
| `gonof_thread_global_active` | `lastpost, displayorder, replies, tid, visibility, family_fid, fid, authorid` | sidebar hot threads |

`*_latest` sorts by last reply (`lastpost`), `*_created` by post time (`dateline`). `ListQuery::index` in `content.rs`
picks the index from scope, category and sort, and the statement names it with `FORCE INDEX`; on SQLite the rewriter
turns that into `INDEXED BY gonof_forum_thread__<name>`, so both backends read the same index. The
`gonof_thread_forum_*` indexes start with `fid` and also serve the forum foreign key; there is no separate `fid` index.

A member's threads and replies (the personal space lists, their recent posts and the member's own list) are read from
the post table instead, forced onto `gonof_post_author_created (authorid, first, dateline)` and joined to the thread
and forum by primary key. They sort by `dateline DESC, tid DESC, position DESC`: ties go by the primary key that every
secondary index ends with, so a page with `first` fixed is read in index order. Without the hint MySQL starts from
the threads of every readable forum when there are many of them.

## Scopes and filters

`content::ListScope` is the forum scope:

- `All`: the home page, search and the member area's sidebar.
- `Family(fid)`: a top-level forum page, its own threads and its child forums' in one range, `t.family_fid = ?`.
- `Forum(fid)`: a child forum page, `t.fid = ?`.

`ListScope::of_forum` picks between the last two. `content::ListViewer` carries what depends on the visitor:

- `uid`: `None` adds `t.visibility = 'public'`.
- `forums`: forum ids this visitor may see in the scope, written as `t.fid IN (…)` (not for `Forum`). For the home
  page and search, the readable forums of this site's domain minus those the member hid from the timeline or blocked
  (`SiteFrame::listable_forums`); for a top-level forum page, the forum and its readable child forums the member has
  not blocked. When it is empty, no statement is sent.
- `blocked_uids`: members the viewer blocked, read once per page by `content::blocked_authors` (a primary-key range
  on `gonof_home_member_block`) and shared by the list, the total, the sidebar and the pinned block. Written as
  `(t.authorid IS NULL OR t.authorid NOT IN (…))`, and left out when empty.

Forum and member ids come from the database as integers and are written into the SQL text; other values are bound.
A member's page of a top-level forum:

```sql
SELECT t.tid, t.fid, t.authorid, … FROM gonof_forum_thread t FORCE INDEX (gonof_thread_family_latest)
WHERE 1=1 AND t.family_fid = ? AND t.displayorder >= 0 AND t.fid IN (3,7,8)
  AND (t.authorid IS NULL OR t.authorid NOT IN (42))
ORDER BY t.displayorder DESC, t.lastpost DESC, t.tid DESC LIMIT ? OFFSET ?
```

- **Sorts** (`urls::Sort`): `Latest` by `lastpost`, `Created` by `dateline`, `Pinned` with `displayorder > 0`,
  `Featured` with `digest = 1` on `gonof_thread_featured`. All order by `displayorder DESC` first, so pinned threads
  of every level come first.
- **Category** (0–5, the thread's activity kind) adds `t.category = ?` and combines only with `Latest` and
  `Created`; other combinations redirect.
- **Search** adds `t.deleted_at = 0 AND LOWER(t.subject) LIKE LOWER(?) ESCAPE '!'`, which needs the table row.
  `LOWER` is MySQL's mapping on both backends (`db/lower.rs`). A search whose capped count is 0 runs no list
  statement.
- **Thumbnails**: `thread_images::attach` reads the page's thumbnails in one `IN` query on
  `gonof_forum_thread_image`, skipping withdrawn and erased threads.
- **Posters**: `posters::attach` reads the authors of the page's latest floors in one more statement (see "List
  posters"). `thread_images::rewrite` rewrites a thread's set
  when the thread is posted or its first post edited; erasing the first post deletes it.

## List posters

The poster avatars of list rows ([skins.md](skins.md), "Optional elements") show the author and up to four members
who wrote the thread's latest floors. The thread row only has the last replier, so a page of the home page, a board
or search reads the others in one statement after its rows (`content::posters::attach`), for every thread on the
page with replies that is neither withdrawn nor erased (none when no thread qualifies):

```sql
SELECT p.tid,p.position,p.authorid,m.username,m.account_state
FROM gonof_forum_post p FORCE INDEX (PRIMARY) JOIN gonof_common_member m ON m.uid=p.authorid
WHERE ((p.tid=? AND p.position>?) OR (p.tid=? AND p.position>?) OR …)
  AND p.invisible = 0 AND p.deleted_at = 0 AND p.erased_at = 0 AND p.root_invisible = 0
```

- Each thread's range is its last 30 floors (`position > maxposition − 30`, never the opening post) on the post
  primary key `(tid, position)`, so a page reads at most 30 floors per thread however long its threads are; the
  member is read by primary key for the name and the account state. MySQL 8.4: `range` on `PRIMARY` and `eq_ref` on
  the member; SQLite: a multi-index `OR` with one `SEARCH … (tid=? AND position>?)` per thread on the primary key's
  index and the member by `rowid`.
- No `ORDER BY`: SQLite would sort the union of the searches in a temporary B-tree, and the rows are few, so the code
  puts them in floor order. It keeps per thread the distinct authors other than the thread's author, by their latest
  floor, the most recent four; hidden, withdrawn and erased floors, floors under a hidden floor and deleted accounts do
  not count.
- The posters go into the anonymous list cache with the rows. A reply changes the list version, and moderation,
  renames and account deletion advance the site-wide content version, so the key changes with whatever can change
  them. Members the viewer blocked are left out when the row is shown; the cross-forum pins do not read posters and
  show the author and the last replier from the thread row.
- `tests/list_posters.rs` compares the posters with a reference computed from the raw rows and checks that the page
  sends one such statement with these plans.

## Page totals and the page cap

`content::list_scope_for_viewer` computes the total first; it is used only for the page count.

- **Latest, created and category lists**: `counted_threads` sums `gonof_forum_thread_count.threads` over the
  visitor's forums (the scope forum for `Forum`), only the `visibility = 'public'` rows for anonymous visitors, and
  only the category's rows when filtering. When the member blocks people, a single-table count of those members'
  listed threads on the `authorid` index is subtracted.
- **Pinned and highlighted**: `COUNT(*)` over their own index range; few threads match.
- **Search**: `SELECT COUNT(*) FROM (SELECT 1 … LIMIT ?) capped`, reading at most the cap.

`content::MAX_LIST_PAGES` is 1,000, a constant rather than a setting. The total is capped at 1,000 × threads per page;
a page past the last one returns no rows and the handler answers 404. Paging uses `OFFSET`, whose depth the cap
bounds.

A member's lists follow the same cap (`content::member_list_pages`). The personal space's threads and replies take
their total from `gonof_common_member_count` and show it as it is, but stop at page 1,000 (later pages are 404); the
member's own lists (`/my/threads`, `/my/posts`) count with the capped `SELECT COUNT(*) FROM (SELECT 1 … LIMIT ?)`,
so their total reads at most 1,000 pages of the member's posts and shows at most that many.

Notification lists (`notifications::list_in_category`) stop at `notifications::MAX_PAGES`, 100 pages of 20: the total
is the capped `SELECT COUNT(*) FROM (SELECT 1 … LIMIT ?)` over the member's notifications of the category, and later
pages are 404. What a page lists and "Mark all as read" marks is bounded by the site's newest notification id, read
from the primary key when the page is read (no index gives a member's own newest id). Whether the listed category has
anything unread, which decides whether "Mark all as read" is shown, is one `LIMIT 1` lookup on
`gonof_notification_unread`. Old notifications are deleted by the retention cleanup ("Notification retention" below).

## Sidebars, the pinned block and feeds

The asides of the home and board pages, of the member center and of the site's member lists (the leaderboard, the
friend links, the verified members and member search) show hot and latest threads as `threads` blocks of their layout
([data.md](data.md); [skins.md](skins.md), "Places and blocks": `home.aside`, `board.aside`, `member.aside`,
`site.aside`), read by `content::sources` with the statements below and cached in `data-threads`; a layout that
empties the place reads nothing. The page for an address the site does not have keeps
`content::layered_sidebar_for_viewer` (`sidebar-topics`) and lists them under its search (`errors/status.html`; from
the shared cache for visitors, so a stream of unknown addresses reads nothing more).

- **Hot threads** (`content::hot_topics`): `gonof_thread_global_active` takes the range `lastpost >= now − hot days`,
  filters `displayorder >= 0`, `replies > 0`, the scope and the viewer in the index, then sorts by `replies DESC,
  tid DESC`, a filesort over the threads active in the window (bounded by the display settings).
- **Latest threads** (`content::latest_topics`): the first N of the `*_created` list, without a total.
- **Pinned block** (`content/pins.rs`): on page 1 of a forum page, level 2 pins of the same family and level 3 pins
  of the whole site, shown above the list and outside its total; pins the list already contains are skipped. The pin
  index (`tid, fid, displayorder` with `displayorder IN (2,3)`, read from `gonof_thread_global_latest`) is a process
  cache, and `Scope::applicable` picks the thread ids in code; when none apply, nothing is queried. Otherwise the rows
  are read by primary key and every condition (level, forum, the viewer's forums, visibility and blocks) is checked
  again in that statement, so a stale index can only make a new pin appear late.
- **Feeds** (`content/feeds.rs`): two single-table statements on the scope's `*_created` index, joined to the first
  post for the body: `displayorder = 0` in index order, and `displayorder > 0` (a handful, sorted). The code merges
  them by post time and keeps the first N. Both run in one read-only snapshot, so a thread pinned or unpinned in
  between is in one of them, and the merge keeps a thread once. Withdrawn threads are left out; personal feeds add
  the owner's blocks, excluded forums and, when chosen, members-only threads.
- **Statistics** (`content::statistics_in`, `content::forum_statistics_at`) are aggregate counts over public content,
  cached by time period, not count-table reads; their thread counts leave out withdrawn threads. The site and scoped
  statistics, which count every public post, are read ahead by a background task when their segment changes, so no
  request waits for them ([settings-and-caching.md](settings-and-caching.md), "The process cache"); board
  statistics are still read by the first request of their segment.

## Data sources

The data sources ([data.md](data.md)) read through the same paths as lists and pages, so most of their statements
are listed above; the new ones are below. Plans are from MySQL 8.4 and 5.7 on the development fixture.

- **`threads`** (`content::sources::threads`): the list statements above without the total, `LIMIT` 1 to 20 and no
  `OFFSET`: `latest`, `pinned` and a category on the scope's `*_latest` (or `*_category_latest`) index, `created` on
  `*_created`, `featured` on `gonof_thread_featured`, `hot` on `gonof_thread_global_active` as the sidebar's hot
  threads (a window of 1, 3, 7 or 30 days, the 30-day window being the largest sort, as the sidebar's
  `settings.display.hot_days` allows today; snapshots like the leaderboards' would replace it on very busy sites).
  The list thumbnails are one more `IN` statement when the site shows them. Anonymous results are cached in Redis
  (`data-threads`, keyed by the list version).
- **`boards` with `last_post`** (`content::sources::board_last_posts`): for each board, one statement per pin level,
  3 to 0, an index seek to the newest row of that level, the newest of the four kept in code:

  ```sql
  SELECT … FROM gonof_forum_thread t FORCE INDEX (gonof_thread_family_latest)   -- a child board: gonof_thread_forum_latest, t.fid = ?
  WHERE t.family_fid = ? AND t.displayorder = ? AND t.visibility = 'public' AND t.fid IN (…)
  ORDER BY t.lastpost DESC, t.tid DESC LIMIT 1
  ```

  `ref` on the index with the scope and the pin level as equalities, read backwards, `Using index` for the
  conditions (8.4: `Backward index scan; Using index`). The result is kept in the process cache per view (anonymous,
  members) until the list version changes (`board-last-posts`); a page with the boards' block reads at most four
  statements per board on a miss. The forum directory (`/forums`) reads the top-level boards' latest threads the same
  way (`data_sources::top_board_last_posts`), sharing that cache with the home page's board directory, for its
  optional teasers.
- **`thread.outline`** (`content::sources`): outside the thread's own page, `outline_head` reads the thread row by
  primary key under `content::thread_visible_sql` (`const`); `outline_floors` reads `(position, dateline)` on the post
  primary key, `FORCE INDEX (PRIMARY)` (`range` on `PRIMARY`; without the hint 8.4 takes `gonof_post_root_position`
  and sorts): every floor up to 5,000, a sample of at most 201 floors by `position IN (…)` past that. Cached in Redis
  by thread and `cache_revision` (`thread-outline`).
- **`members.honors`** (`honors::listed_holders`): `gonof_member_honor_group (honor_id, granted_at, uid)` with the group
  as an equality, read backwards (`ref`), and the member by primary key (`eq_ref`), at most the limit plus up to 20
  members the viewer blocked, who are removed in code.
- **`members.verified`** (`directory::listed`): `gonof_verification_directory (category, granted_at, uid)` with the
  category as an equality (`ref`), the member by primary key (`eq_ref`), as the verified members page reads it but
  without the viewer's blocks, which are removed in code.
- **`members.rank`** (`ranks::read_listed`): the leaderboard page's two statements without the viewer's blocks.
- **`me.card`**: the growth account by primary key, besides the member card's summary.

`members.rank`, `members.honors` and `members.verified` keep one copy per visitor class (anonymous, signed in) in
Redis (`data-members`, keyed by the content revision and segmented by the list lifetime, so a member who makes their
profile private leaves the copies at once) and remove each viewer's blocks in code, so a block costs a Redis read for
every visitor. `members.recent`, `moderators`, `site.stats` and `site.links` read process caches only.

## Thread page

`topic_response` in `router.rs` makes these reads:

- **Thread**: `content::thread_for_viewer`, one statement: the thread row, the first post by its unique `first_tid`
  and the author's member row by uid, under `content::thread_visible_sql` with the page frame's readable forums. The
  counters are columns: `favorites`, `tips` and `tip_total` on the thread, `downvotes` on the first post, and
  `replies` (flat view) or `root_replies` (nested view) for the page count. The author's `freeze` and
  `account_state` decide whether tipping is offered; when everything else allows a tip, one more read of the author's
  data requests by `uid` (`privacy::close_or_erase_pending`) checks that no account deletion or content erasure is
  pending, which the tip transaction would refuse.
- **Floors**: `content::load_replies` reads one range on the post primary key `(tid, position)` in flat view, or on
  `gonof_post_root_position (tid, root_position)` in nested view; each row joins its parent, its reply target, the
  target's parent and their authors by primary key. Posts are not filtered in SQL: hidden, withdrawn and erased ones keep their floor and
  render as placeholders. The reply target's body and state come with it, for the excerpt of the post a reply
  answers (`Post::parent_excerpt`, left empty when the target is hidden, itself or with the floor it is nested under,
  withdrawn or erased, or its author's account is deleted).
- **Blocks**: `content::apply_blocks` reads which of the page's authors, and of the authors their posts answer, the
  reader blocked, from one table; an answered author the reader blocked loses the excerpt.
- **Nested replies**: one more statement on `gonof_post_sub_position (root_pid, sub_position)`: the first page of
  every top-level reply on the page as `root_pid IN (…) AND sub_position < 1 + per page`, plus one range for the reply
  whose nested replies are being paged. Their page counts come from `sub_replies_count`.
- **Moderator check**: no query. Role, frozen flag and account state come from the member row that authentication
  read; appointments come from the moderator roster (`identity::manages_forum`, see "Process caches").
- **Activity card**: `activities::card_for_thread` reads nothing for an ordinary thread (category 0); otherwise the
  activity row and the detail table of its kind, then the kind's counts and the viewer's own ballot or claim, all in
  one read-only transaction so the totals and the viewer's status come from the same moment. The bounty accept button
  reuses that row.
- **Reader state** (members only): `interaction::viewer_thread_state` reads favorite, follow, blocked by the thread
  author, downvote and tipped in one statement anchored on the thread's primary key, each join a primary- or
  unique-key lookup:

  ```sql
  SELECT fav.tid AS favorited, fol.tid AS followed, blk.uid AS blocked_by_author, dv.uid AS downvoted, tip.id AS tipped
  FROM gonof_forum_thread t
  LEFT JOIN gonof_home_favorite fav ON fav.uid=? AND fav.tid=t.tid
  LEFT JOIN gonof_home_thread_follow fol ON fol.uid=? AND fol.tid=t.tid
  LEFT JOIN gonof_home_member_block blk ON blk.uid=t.authorid AND blk.blocked_uid=?
  LEFT JOIN gonof_forum_post_downvote dv ON dv.pid=? AND dv.uid=?
  LEFT JOIN gonof_common_credit_ledger tip ON tip.event_key=?
  WHERE t.tid=?
  ```

- **Likes**: `interaction::reactions` reads `reactions` for the first post and the page's posts by primary key in
  batches; for a member the same statement joins their own like row. Highlighted replies are ranked from that result
  in code.
- **Authors**: `growth::page_authors` reads the page's authors by member primary key with their growth account,
  frozen flag and account state. Verification badges (`directory::badges_of_active`) and honor grants
  (`honors::badges_of_active`) are single-table reads for active authors only, matched against the cached honor group
  directory; expired and disabled entries are dropped in code.
- **Tips**: `activities::tip_summary` takes count and total from the thread row and reads the recent tippers only
  when `tips > 0`.
- **Thread cards**: `content::cards::topic_cards` reads the threads that links standing alone in the page's bodies
  point to (at most 20, deduplicated in floor order) by primary key with their first posts, under the reader's
  permissions; no query when the page has no such link.
- **Participants** (only under a skin with `frame.thread_participants`, and for the reply fragment only in a thread
  with ten replies or more, whose summary comes again after the floors inside it, docs/skins.md, "Optional elements"):
  `content::posters::participants` reads the thread summary's likes and people in one statement anchored on the
  thread row by primary key: the likes as `SUM(reactions)` over the thread's floors that count, a range of the post
  primary key `(tid, position)`, and the people from the thread's rows of `gonof_forum_thread_poster` (primary key
  `(tid, uid)`), each joined to its member by primary key and checked against the reader's blocks by primary key,
  sorted by their posts and cut to five in a derived table. Alongside it `content::posters::reading` reads, over the
  same range of the post primary key, the characters of the floors that count (`CHAR_LENGTH`, SQLite's `length`, for
  the reading time), their addresses (each `://`) and their replies with likes, in one statement whose SQLite text is
  written at the call site.
- **Quote heads**: when the page's bodies quote posts (`[…](post:N)`), `content::quote_heads` reads the author and
  floor of those that are the thread's own and count, at most 100, in one statement by the post's unique `pid`, each
  joined to its member by primary key, to name the heads of their quotes; anonymous views keep them in the render
  cache with the bodies. No statement without quotes.
- **Most liked replies** (`?view=top`): `content::load_top_replies` reads, in place of a page of floors, the thread's
  replies that count with likes over the range of the post primary key `(tid, position)`, sorted by `reactions` and
  cut to 20, with the same joins as a page of floors; never from the floor cache. The page has no highlights to rank.
- **Thread foot**: a `threads` block in `thread.foot` reads as it would in the aside ("Data sources"), and the page's
  own thread is dropped from its rows in code.

For anonymous visitors with Redis enabled, floors and rendered bodies come from Redis, keyed by the site-wide content
version and the thread's `cache_revision` (see "Cache versions"); members always read the database. The rendered
bodies keep the places of their thread cards, not the cards: those show the linked threads' reply counts, titles and
excerpts, which change without touching this thread, so every view reads them.

## Process caches

These process caches replace per-request queries; [settings-and-caching.md](settings-and-caching.md) describes their
lifetimes, clearing and broadcasting.

- **Readable forums** (`GlobalCache::forums`, one copy for anonymous visitors and one for members):
  `organization::forums` reads the whole forum table once and keeps a forum when it and its parent are enabled and
  visible to the visitor, judging the parent in code. The page frame narrows it to the site's domain; the thread page
  uses the full readable set and redirects threads outside the domain.
- **Moderator roster** (`GlobalCache::moderators`): read-only checks only, namely the thread page's moderation entries
  and moderators downloading attachments of hidden or withdrawn posts (`media.rs`). A revoked appointment may still
  apply there for up to one cache lifetime; moderation actions recheck the appointment row with a locking read
  (`organization::moderator_locked`). See [roles.md](roles.md), "Moderators and boards".
- **Pin index** (`GlobalCache::pins`) and **honor group directory** (`GlobalCache::honors`), described above.

## Copy columns

| Column | Holds | Written by |
| --- | --- | --- |
| `gonof_forum_thread.author` | the author's username; for a deleted account a fixed marker (`copies::DELETED_AUTHOR`, translated when shown by `copies::shown_name`) | the INSERT (`copies::ThreadCopies`); `copies::member_changed` on renames and account deletion |
| `last_reply_pid`, `last_reply_author`, `last_reply_summary`, `lastpost`, `valid_replies` | the latest visible reply and the number of visible replies | the reply statement in `content/writes.rs`; `content::reply_visibility_changed` after moderation and erasure; `copies::member_changed` for the name |
| `last_reply_uid` | the uid of the latest visible reply's author; `NULL` without a reply, for a reply without an author and once that account is deleted (indexed, foreign key to the member) | the same statements as `last_reply_author`, in the same `UPDATE`: the reply statement, `content::reply_visibility_changed`, and `copies::member_changed`, which finds a member's threads by `WHERE last_reply_uid = ?` on its index and writes `NULL` on account deletion; migration 0004 filled it from `last_reply_pid` |
| `opening_summary` | the first 255 characters of the opening post's Markdown source (cut in code, as `last_reply_summary` is), which lists write as an optional excerpt of pinned threads ([skins.md](skins.md), "Optional elements"); hidden from public models while the thread is withdrawn or erased, like the title | the INSERT (`writes.rs`, `insert_thread`); the edit of the opening post (`edits.rs`, beside the list thumbnail); erasure of the opening post empties it (`privacy/worker.rs`); `copies::rebuild_listing` writes it again where it differs |
| `family_fid` | the parent forum's id, or the forum's own id for a top-level forum | the INSERT (`copies::ForumCopies`); `copies::move_thread`, in the statement that changes `fid`; `copies::resync_forum` when a forum gets another parent (`copies::forum_saved`) |
| `displayorder` (negative values) | first post hidden, or a reserved state | `copies::sync_first_hidden` |
| `gonof_forum_post.root_invisible` | the parent reply's `invisible` on nested replies; 0 on top-level replies and first posts | `copies::sync_root_invisible` when a top-level reply is hidden or unhidden |

Moderation and erasure change one post at a time, and its thread's visible-reply copies move with it instead of being
counted again (`content::reply_visibility_changed`, under the thread row lock): `valid_replies` moves by whether the
post itself became visible or not, plus the nested replies a top-level reply's hiding reached, which
`copies::sync_root_invisible` takes from the affected rows of a rewrite limited to the nested replies that are neither
hidden nor withdrawn themselves. The last reply is looked for again only when the change can have moved it: the
reply that stopped being visible was the last one (or the last one is a nested reply under the hidden floor), or a
reply after the last one became visible. That search reads the thread's floors backwards on the primary key `(tid,
position)` and stops at the first visible one, so "last" is by floor number. Fixture imports and tests that wrote
posts with raw SQL recount a thread from scratch (`content::recount_effective_replies`).

`replies`, `root_replies` and `maxposition` on the thread and `sub_replies_count` on the parent reply are incremented
by the reply statements. `copies::update_keys` is the pattern for rewriting many rows: read the keys inside the
transaction, then update by key in chunks of 500, one statement for both backends.

## Count tables

| Table | Holds | Changed by |
| --- | --- | --- |
| `gonof_forum_thread_count (fid, visibility, category, threads)` | listed threads (`displayorder >= 0`) per forum, thread visibility and category | `copies::count_thread`, an upsert by delta: posting a thread (+1); `copies::move_thread` for a listed thread (moving and merging forums use it); editing the first post's visibility moves it between rows; `copies::sync_first_hidden` when hiding or unhiding takes it out or puts it back. An empty forum's rows are deleted with the forum (`organization.rs`). |
| `gonof_common_member_count (uid, threads, replies, digests)` | the member's own threads and replies that are neither hidden nor withdrawn, and the highlighted threads among them | `copies::count_member` and `copies::post_counted_changed`: posting a thread or reply; hiding, unhiding, withdrawing and restoring (`content/edits.rs`); erasure (`privacy/worker.rs`); highlighting or unhighlighting while the first post counts. Posts without an author are not counted. |
| `gonof_forum_thread_poster (tid, uid, posts)`, and `gonof_forum_thread.posters` | the member's posts in the thread that count as the member counts count them (neither hidden nor withdrawn, the opening post included), and on the thread row the number of members with at least one | `copies::count_poster`, under the thread row lock, wherever the member count moves for a post: posting a thread or reply, hiding, unhiding, withdrawing and restoring (`content/edits.rs`), erasure (`privacy/worker.rs`). A new post writes the member's row by upsert and reads it back; a post that stops counting updates the row by primary key; no row is read with a lock before it exists, so no gap lock is taken. A member whose posts all stopped counting keeps a row with 0. `posters` moves by one when a member's count there leaves or reaches 0, in an UPDATE that also moves `cache_revision`. Migration 0012 filled both from the posts. |
| `gonof_rank_member (uid, threads, replies, likes)` | what the all-time threads, replies and likes boards count for the member: threads and replies anonymous visitors can read (not hidden, withdrawn or erased, floor not hidden; thread listed and public; board and parent board public and enabled), and the likes members other than the author gave them | `ranks::counts`, by delta, ascending uid when several members move: posting (`post_added`); a like or unlike (`liked`, from `counters::set_mark`); hiding, unhiding, withdrawing and restoring, erasure and a thread visibility edit, as the difference of two tallies of what the change reaches (the post; a top-level floor and its nested replies; the whole thread when the first post is hidden or unhidden); a move between a readable and an unreadable board (`thread_moved`); a board save that changes whether the board or its child boards are readable (`forum_saved`, which tallies their threads). Members with nothing counted have no row. |

The leaderboard totals are read only by the all-time boards ("Leaderboards"). Their writes are an UPDATE of the
member's row, which exists once anything of theirs has counted; only a member's first counted content inserts it,
since an insert's foreign-key check share-locks the member row, which the writers otherwise lock before the board path.

The member count is read by the profile page (its numbers and the page totals of its threads and replies tabs) and the
member card in the home sidebar. Every visitor sees the same number, except that a visitor who blocked the member sees
0; entries the visitor cannot read are still left out of the pages, so the last pages may be short.

## Counter columns

| Column | Kept by |
| --- | --- |
| `gonof_forum_post.reactions`, `downvotes` | `counters::set_mark` |
| `gonof_forum_thread.favorites` | `counters::set_mark` |
| `gonof_forum_thread.likes` | `counters::set_mark`: a copy of the opening post's `reactions`, for thread lists, which read only thread rows. A like or unlike of a post reads the post's `first_tid` by primary key (set on opening posts only, so a reply's likes leave the thread alone) and moves the column in the same transaction by the thread's primary key, a row the caller already holds; two plain statements rather than an `UPDATE` with a subquery, whose plan MySQL 5.7 does not promise. That `UPDATE` leaves `cache_revision` alone, like the view count's ("Cache versions"): only lists show the column, so a like flushes none of the thread's caches, and a cached list shows the count as of its last fill. Migration 0013 filled it from the opening posts. |
| `gonof_forum_thread.tips`, `tip_total` | `counters::add_tip` |

All in `interaction/counters.rs`, in the transaction that writes the detail rows; the caller holds an exclusive lock
on the thread row (`interaction::lock_target`, or the tip transaction), so writes to one thread queue up.

- **Likes, downvotes, favorites** are counted incrementally: the member's own detail row is read by primary key with a
  current read (`FOR UPDATE`, dropped on SQLite, where the single writer serializes), and only when the state really
  changes is the row inserted or deleted and the counter moved by one, so a like costs the same however many likes the
  post has. It does not rely on upsert affected-row counts: the connection reports found rows, so an insert and an
  existing row both return 1. A like removes the member's downvote on the same post and the reverse, each moving its
  own counter. On MySQL the read of a missing row takes a gap lock, so marks on adjacent posts of different threads
  can deadlock; the like, downvote and favorite transactions are retried up to twice on a lock conflict.
- **Growth points** read the like counter: a post's likes are `reactions` less the author's own like, found by primary
  key (`growth::sync_posts`, run after likes and after posting, hiding, accepting, highlighting, erasing and the
  rest), instead of counting the post's likes.
- **Leaderboard totals** move with a like too: `set_mark` adds or takes one from the author's `gonof_rank_member.likes`
  when the post counts on the boards and the like is not the author's own (`ranks::counts::liked`).
- **Tips** only grow: after the payment and receipt ledger rows are written, `tips + 1` and `tip_total + amount`.
- **Account deletion** leaves the member's likes, downvotes and favorites in place, so these counts do not change.

## Views

`gonof_forum_thread.views` is approximate. It is not kept in the transaction of a detail row, because there is none:
`content/views.rs` counts a view in memory and adds the counts to the column in batches.

- **What counts** is a `GET` of a thread page that answers 200 with the thread, opened directly or by an HTMX boosted
  navigation: not `HEAD`, other HTMX requests, browser prefetches (`Sec-Purpose` or `Purpose` with `prefetch`),
  requests without a `User-Agent`, or one containing a crawler word (`bot`, `crawl`, `spider`, `slurp`, `headless`,
  `curl`, `wget`, `python`, `http-client`, `httpclient`, `libwww`, `java/`). Anonymous thread pages are never served
  whole from a cache (only their floors and bodies are), so every view passes the handler.
- **Once per visitor and thread every 30 minutes**: a member by uid, anyone else by a digest of the address, the
  `User-Agent` and a key that changes daily ([settings-and-caching.md](settings-and-caching.md), "View counting").
  Visitors behind one address with the same browser count once; a visitor who changes networks counts again.
- **Buffered.** A counted view adds one to the process's buffer (tid → count). Every 60 seconds the process writes its
  buffer in one write transaction, one statement per thread in `tid` order, and once more when it shuts down normally;
  a crash loses at most a minute of views. A failed transaction puts its counts back for the next minute. A thread
  that no longer exists matches no row, which is not an error.
- **No new versions.** The statement does not raise `cache_revision`, one of the two thread `UPDATE`s that leave it
  alone (the other is a like's copy of the opening post's likes, "Counter columns"), so no cached page or list is
  invalidated by views. A thread page shows the column as read for that request; a cached list shows it as of its
  last fill, up to `settings.cache.list_ttl_seconds` old.

```sql
UPDATE gonof_forum_thread SET views=views+? WHERE tid=?
```

The same plan on MySQL 8.4.11 and 5.7.44 (`tests/thread_views.rs` pins it), a primary-key update of one row. `views` is
in no index, so no index is rewritten:

| id | select_type | table | type | possible_keys | key | key_len | ref | rows | filtered | Extra |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | UPDATE | gonof_forum_thread | range | PRIMARY,tid | PRIMARY | 8 | const | 1 | 100 | Using where |

## Cache versions

Every `UPDATE` of a thread row increments `cache_revision`, counter updates included (`copies::touch_thread` does it
when only a post changed), except the view count's (see "Views") and a like's copy of the opening post's likes (see
"Counter columns"); `copies::bump_site` raises the site-wide content
version on structural events only. List keys carry `content::list_revision`, the site-wide version plus `MAX(pid)` of
the post table, so new threads and replies change them without touching the version row. The keys are described in
[settings-and-caching.md](settings-and-caching.md), "The Redis cache".

## Leaderboards

The 12 boards (growth, threads, replies and likes, each for 24 hours, 30 days and all time) are snapshots, not live
queries. A background task in every process aggregates them every `settings.ranks.refresh_seconds` and replaces a
board's rows in `gonof_rank_snapshot` (one row per place) in a short transaction. `gonof_rank_board` keeps one row per
board and period with the time it was last computed, written in the same transaction, so a board that came out empty
still has its time: its page says nobody is on it yet rather than that it is being built. A board computed less than
half an interval ago, by this process or another, is skipped. The replacement locks the board's `gonof_rank_board` row
and gives up when the time there changed since the refresh read it, so a refresh that started earlier but finished
later never overwrites a newer snapshot. A board that fails does not stop the others, and a round with a failure is
tried again at the task's next wake-up (10 seconds) instead of a full interval later.

The 24-hour and 30-day boards aggregate their window. The all-time boards read per-member totals kept by the write
paths instead of aggregating all history: growth from `gonof_common_growth_account`, threads, replies and likes from
`gonof_rank_member` ("Count tables"), each through its `(total, uid)` index (`gonof_growth_rank`,
`gonof_rank_member_threads`, `_replies`, `_likes`). MySQL 5.7 has no descending indexes, so `ranks::top_by_index` reads
the index backwards (`ORDER BY total DESC, uid DESC LIMIT n`), keeps the places above the last total read, and reads
the members tied at that total forwards (`WHERE total = ? ORDER BY uid LIMIT …`): ties stay in ascending uid order, as
on the other boards, and each read stops after `n` index entries. On a MySQL 8.4 test database with 932,972 posts by
100,000 members the all-time threads and replies boards took 2.3–2.5 seconds each when aggregated and 0.01 seconds from the
totals; the migration that adds the table (0009) fills it in 2.6–3.4 seconds there.

A refresh keeps only members someone may see (active, not frozen, a profile space other than "Only me"), taking
candidates in board order until anonymous visitors and signed-in members each have 100 places (so a snapshot holds up
to 200 rows); when the first 400 candidates do not fill them, the aggregation is asked for four times as many. Reading
a board filters the snapshot again by each member's current state (frozen, deleted, private space, blocked by the
viewer) and closes up the places.

## Rules enforced by the source scan

`db/source_guards.rs` (`content_copies_versions_and_identities_change_only_through_their_code`) scans the production
source and fails when:

| Statement | Fails when |
| --- | --- |
| `INSERT INTO gonof_forum_thread` | outside `content/writes.rs` and `content/seed.rs`, or without `author` and `family_fid` (which has no default); with `views` outside `content/seed.rs` (the fixture and sample import) |
| `UPDATE gonof_forum_thread` | without `cache_revision`, apart from `content/views.rs`, whose statement must assign `views` and nothing else, and the like statement in `interaction/counters.rs` that assigns `likes` and nothing else; `views` anywhere else; `fid` without `family_fid`; `author` or `family_fid` outside `content/copies.rs`; `displayorder` outside `copies.rs` and `content/edits.rs`; `last_reply_author` or `last_reply_uid` outside `content/writes.rs`, `content.rs` and `copies.rs`; `favorites`, `tips`, `tip_total`, `likes` outside `interaction/counters.rs`; `category` or `authorid` anywhere |
| `UPDATE gonof_forum_post` | `root_invisible` outside `copies.rs`; `reactions`, `downvotes` outside `counters.rs`; `authorid`, `dateline` or an identity column (`pid`, `tid`, `first`, `position`, …) anywhere (erasure walks a member's posts by author and time) |
| the two count tables and `gonof_forum_thread_poster` | written outside `copies.rs`, apart from deleting an empty forum's rows in `organization.rs` |
| `gonof_rank_member` | written outside `ranks/counts.rs` |
| like, downvote and favorite rows | written outside `interaction.rs`, `interaction/counters.rs` and `growth.rs` |
| thread and post rows | deleted anywhere |

## Last online

Requests do not write last-online times. `Identity::touch_online` writes the session table `gonof_common_session` at
most once a minute per sign-in and process. The per-minute cleanup (`Identity::cleanup_online`) takes up to 1,000
sessions idle for more than 15 minutes, writes their latest activity into `gonof_common_member_presence` for active
accounts (with `GREATEST`, so it only moves forward), then deletes them. The profile page (`content::member_presence`)
reads the session table first and the presence table only when the member is not online, taking the later time. A data
export flushes the member's own session time first (`Identity::flush_presence`). The `online-status` behavior module
asks `/api/presence` about up to 50 members at once ([skins.md](skins.md), "Behavior modules"): one query reads the
session table through its member index (`gonof_session_member`) and joins the member rows by primary key, and only
the members active within the online window whose space the visitor may see are named.

The `likers` behavior module asks `/api/likers` about up to 50 posts at once, for signed-in members only
(`interaction::likers`): one statement reads the posts by primary key, each joined to its thread by primary key under
the thread readability of every list (`thread_visible_sql`), keeping live posts with likes (not hidden, withdrawn or
erased, not under a hidden floor); a second statement takes each kept post's eight latest likers as one part of a
`UNION ALL`, a range of the reaction table's primary key (`pid`, `uid`) sorted by time, joined to the member rows by
primary key. The handler reads the member's blocks (`content::blocked_authors`) and names at most three likers per
post whose space the member may see; the counts come from `reactions`. Thread pages run none of these statements.

The `repliers` module asks `/api/repliers` the same way, for visitors too (`interaction::repliers`): the readable live
posts as for `likers`; then each one's number of members with a live reply, one `COUNT(DISTINCT authorid)` grouped by
`reply_to_pid` on its index (`gonof_forum_post__reply_to_pid`, `reply_to_pid, tid, fid`), reading the replies' rows
for their state; then each answered post's eight latest live replies by an active account as one part of a `UNION
ALL`, on the same index sorted by `pid`, joined to the member rows by primary key. The handler reads a member's blocks
and names at most three members per post, one reply each.

The `search-suggest` module's `/api/suggest` reads what page 1 of `/search` reads for the same words (the capped count
and the page of threads, from the anonymous list cache for visitors; "Page totals and the page cap"), of which it keeps five, and what
page 1 of `/search/users` reads (`content::members::search`, a range of the unique username index), of which it keeps
five; words shorter than two characters read nothing.

The `new-threads` module fetches the first page of the list being read once a minute while the page is in view, as an
HTMX request: it reads what that page reads, from the anonymous list cache for visitors and from the database for
members, so a member with the list open adds one list read a minute. `header-title`, `side-sections`,
`quote-selection`, `shortcuts` and `floor-position` read nothing; `side-sections` keeps its state in a cookie the
request carries.

The `user-card` module reads a member's space page (`/space/<uid>`) as an HTMX request when a name is pressed, the
statements that page reads for the visitor, and keeps only its head; the `account-notifications` module reads the
first page of `/my/notifications` each time the account menu opens, as `notification-menu` does when its bell opens.
Neither reads anything while the page only loads. `like-count` asks `/api/likers` about one post when its line first
opens, where `likers` asks about the page's posts with likes at once.

On MySQL the session table uses the MEMORY engine: a database restart empties it, and last-online times from up to
15 minutes before the restart are lost.

## Notification retention

Site notifications are kept for a time and then deleted by the retention cleanup (`maintenance.rs`, once a minute): a
read notification `settings.maintenance.notification_read_retention_days` (30 by default) after it was read
(`read_at`), an unread one `settings.maintenance.notification_unread_retention_days` (180 by default, never shorter
than the read period) after it arrived (`dateline`). Both are set under Tools & maintenance › Maintenance, and the
built-in privacy notice states them.

Every index of `gonof_home_notification` starts with the member, so the cleanup walks the members: each round takes
the next 1,000 uids from `gonof_common_member` in key order and looks up their expired notifications with
`FORCE INDEX (gonof_notification_unread)`, one `(uid, read_at, dateline)` range per member, at most 500 of each kind.
Read ones are deleted by primary key with the condition checked again. Unread ones are deleted member by member under
the member row lock (the lock that marking read and new notifications take), with `read_at=0` checked again, and the
member's `unread_notifications` goes down by the rows deleted. A round that finds a full batch stays on the same
members; otherwise the next round carries on after the last uid, and a pass starts again at the beginning, so a
notification can outlive its period by the time a pass takes.

## Outbox claims

Each background worker claims its own kinds of event from `gonof_common_outbox`: mail (account and moderation mail
first, content notification and private message mail only when there is none), content notifications, media jobs,
data requests and forum merges. A claim takes the event that has been due longest, by `available_at` and then
`eventid`, whether it is pending or processing under a lease that ran out (its worker stopped). A retry is due again
only after its backoff, so it queues by that time, not by when the event was written.

Claims read `gonof_outbox_claim (event_type, status, available_at, eventid)`. `outbox::next_due_sql` gives every type
and status its own branch, which reads that range in index order and stops at the first row that is due and not
leased (`LIMIT 1`); `UNION ALL` with `ORDER BY available_at, eventid LIMIT 1` keeps the earliest. A claim therefore
reads a few index entries per type, however long the backlog of its own or other queues is and however many sent
events are kept. As one condition with `IN` lists over the types or statuses, both planners would read and sort the
whole due backlog (filesort, temporary B-tree), and without the hint MySQL walks the primary key through every
historical row. The candidate is read without a lock; the claim then locks that row by primary key and checks its
status, due time and lease again, since another process may have claimed it meanwhile, and tries the next candidate
a few times at most. The media worker's turn among uploaders is a condition in each branch (`a.uid NOT IN (…)`).
Looking up the forum merges in progress reads the same index, on type and status.

Closing an account finds the member's events through `gonof_outbox_aggregate (aggregate_type, aggregate_id)`: the
update that empties their payloads and stops the unsent ones, and the walk, by `eventid` in batches of 100 with the
hint, that removes their mail files. Media and data request events are never cleaned up, so without the index both
would read the whole table (`tests/data_requests.rs` checks both plans).

`gonof_outbox_delivery (status, available_at, lease_until, eventid)` stays for the cleanup of sent events, which walks
it in index order (`maintenance.rs`), and for the size of the queue on the admin home page.

`outbox::tests` checks the order. Each worker has a test that claims from a backlog of sent events and of other
queues and checks the plan on both backends (`test_support::assert_outbox_claim_plans`): every read of the outbox is a
range of `gonof_outbox_claim` on type, status and due time, and nothing sorts outbox rows.

## Checking consistency

- `apps/web/tests/consistency/content.sql` holds read-only checks that must all be 0: the copies (the last replier's
  name and uid against the author of `last_reply_pid` among them), `displayorder`
  against the first post's hidden flag and the reserved states, thread and first-post withdrawal, `root_invisible`,
  both count tables, a thread's posters against its posts, the leaderboard totals against the public posts and like rows, the counter columns against the
  detail rows and the tip ledger, a thread's likes against its opening post's, reply counts and post shapes.
  `test_support::content_drift` runs it (MySQL only); `tests/thread_copies.rs` runs it after every test.
- A test that writes threads or posts with raw SQL calls `test_support::refresh_listing` (`copies::rebuild_listing`,
  also used by the development fixture import, which also rebuilds the leaderboard totals, plus `counters::rebuild`)
  or the narrower `resync_thread`,
  `sync_forum_copies` and `sync_member_copies`; after changing process-cached data directly it calls
  `GlobalCache::clear_local`.
- `tests/thread_list_queries.rs` compares every scope, sort, category, search and viewer page by page, and the totals,
  with a reference computed in code from the raw columns; it also asserts no `UNION` or nested query (search's count
  aside), no filesort on the thread table (hot threads aside) and the 1,000-page cap.
- `tests/thread_page_queries.rs` checks the counters against the detail rows and that, in the usual state, the thread
  page sends no `UNION`, subquery or `EXISTS`, no counting over likes, favorites, downvotes or tips, no activity or
  moderator table query for an ordinary thread, one reader-state statement for a member, and at most 12 statements
  for a member (13 for one who may still tip: the default skin's timeline block reads as the member, so it adds the
  member's block list) and 8 for an anonymous visitor.

-- The likes of a thread's opening post on the thread row (docs/queries.md, "Counter columns"): a copy of the first
-- post's `reactions`, so that thread lists, which read only thread rows, can write it as an optional count. The like
-- transaction moves both in step (counters::set_mark), under the thread row lock.
ALTER TABLE `gonof_forum_thread`
  ADD `likes` bigint(20) NOT NULL DEFAULT '0';

-- Backfill from the opening posts, found through the unique index on `first_tid`.
UPDATE `gonof_forum_thread` t
  JOIN `gonof_forum_post` p ON p.`first_tid` = t.`tid`
   SET t.`likes` = p.`reactions`
 WHERE p.`reactions` <> 0;

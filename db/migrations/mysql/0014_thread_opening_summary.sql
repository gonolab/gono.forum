-- The start of a thread's opening post on the thread row (docs/queries.md, "Counter columns"): the first 255
-- characters of its Markdown source, like `last_reply_summary` for the last reply, so that thread lists, which read
-- only thread rows, can write a pinned thread's excerpt as an optional element. Creating the thread writes it, editing
-- the opening post rewrites it, and erasing the opening post empties it, each in the same transaction.
ALTER TABLE `gonof_forum_thread`
  ADD `opening_summary` varchar(255) COLLATE utf8mb4_bin NOT NULL DEFAULT '';

-- Backfill from the opening posts, found through the unique index on `first_tid`; LEFT counts characters, as the
-- code that writes it does.
UPDATE `gonof_forum_thread` t
  JOIN `gonof_forum_post` p ON p.`first_tid` = t.`tid`
   SET t.`opening_summary` = LEFT(p.`message`, 255)
 WHERE p.`message` <> '';

-- The members who posted in a thread (docs/queries.md, "Count tables"): one row per thread and member with the number
-- of that member's posts in the thread that count (neither hidden nor withdrawn, the opening post included), and on
-- the thread row the number of members with at least one such post, which the thread page writes as an optional
-- count. The write paths keep both in step in their own transactions (copies::count_poster), under the thread row
-- lock. A member whose posts in a thread all stopped counting keeps a row with 0, so only a member's first post in a
-- thread inserts a row and everything later is an update of it.
CREATE TABLE `gonof_forum_thread_poster` (
  `tid` bigint(20) NOT NULL,
  `uid` bigint(20) NOT NULL,
  `posts` bigint(20) NOT NULL DEFAULT '0',
  PRIMARY KEY (`tid`,`uid`),
  CONSTRAINT `gonof_thread_poster_ibfk_1` FOREIGN KEY (`tid`) REFERENCES `gonof_forum_thread` (`tid`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_bin ROW_FORMAT=DYNAMIC;

ALTER TABLE `gonof_forum_thread`
  ADD `posters` bigint(20) NOT NULL DEFAULT '0';

-- Backfill from the posts, counted as the member counts count them.
INSERT INTO `gonof_forum_thread_poster` (`tid`, `uid`, `posts`)
SELECT p.`tid`, p.`authorid`, COUNT(*)
  FROM `gonof_forum_post` p
 WHERE p.`authorid` IS NOT NULL AND p.`invisible` = 0 AND p.`deleted_at` = 0
 GROUP BY p.`tid`, p.`authorid`;

UPDATE `gonof_forum_thread` t
  JOIN (SELECT `tid`, COUNT(*) AS `posters` FROM `gonof_forum_thread_poster` GROUP BY `tid`) c ON c.`tid` = t.`tid`
   SET t.`posters` = c.`posters`;

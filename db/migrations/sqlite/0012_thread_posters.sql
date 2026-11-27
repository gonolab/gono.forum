-- The members who posted in a thread and their number on the thread row; same structure and backfill as
-- db/migrations/mysql/0012_thread_posters.sql.
CREATE TABLE `gonof_forum_thread_poster` (
  `tid` INTEGER NOT NULL,
  `uid` INTEGER NOT NULL,
  `posts` INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (`tid`, `uid`),
  CONSTRAINT `gonof_thread_poster_ibfk_1` FOREIGN KEY (`tid`) REFERENCES `gonof_forum_thread` (`tid`)
) STRICT;

ALTER TABLE `gonof_forum_thread` ADD COLUMN `posters` INTEGER NOT NULL DEFAULT 0;

INSERT INTO `gonof_forum_thread_poster` (`tid`, `uid`, `posts`)
SELECT p.`tid`, p.`authorid`, COUNT(*)
  FROM `gonof_forum_post` p
 WHERE p.`authorid` IS NOT NULL AND p.`invisible` = 0 AND p.`deleted_at` = 0
 GROUP BY p.`tid`, p.`authorid`;

UPDATE `gonof_forum_thread`
   SET `posters` = (SELECT COUNT(*) FROM `gonof_forum_thread_poster` c WHERE c.`tid` = `gonof_forum_thread`.`tid`);

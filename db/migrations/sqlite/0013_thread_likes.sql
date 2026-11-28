-- The likes of a thread's opening post on the thread row; same structure and backfill as
-- db/migrations/mysql/0013_thread_likes.sql.
ALTER TABLE `gonof_forum_thread` ADD COLUMN `likes` INTEGER NOT NULL DEFAULT 0;

UPDATE `gonof_forum_thread`
   SET `likes` = (SELECT p.`reactions` FROM `gonof_forum_post` p WHERE p.`first_tid` = `gonof_forum_thread`.`tid`)
 WHERE EXISTS (SELECT 1 FROM `gonof_forum_post` p WHERE p.`first_tid` = `gonof_forum_thread`.`tid` AND p.`reactions` <> 0);

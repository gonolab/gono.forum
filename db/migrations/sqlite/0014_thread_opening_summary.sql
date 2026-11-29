-- The start of a thread's opening post on the thread row; same structure and backfill as
-- db/migrations/mysql/0014_thread_opening_summary.sql (substr counts characters).
ALTER TABLE `gonof_forum_thread` ADD COLUMN `opening_summary` TEXT NOT NULL DEFAULT '' CHECK (length(`opening_summary`) <= 255);

UPDATE `gonof_forum_thread`
   SET `opening_summary` = (SELECT substr(p.`message`, 1, 255) FROM `gonof_forum_post` p WHERE p.`first_tid` = `gonof_forum_thread`.`tid`)
 WHERE EXISTS (SELECT 1 FROM `gonof_forum_post` p WHERE p.`first_tid` = `gonof_forum_thread`.`tid` AND p.`message` <> '');

-- Heat thresholds of thread lists; same rows as db/migrations/mysql/0011_list_heat.sql.
INSERT INTO `gonof_common_settings` (`skey`, `svalue`) VALUES ('settings.display.heat_replies','20,50,100');
INSERT INTO `gonof_common_settings` (`skey`, `svalue`) VALUES ('settings.display.heat_views','1000,2000,3500');

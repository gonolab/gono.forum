-- Heat thresholds of thread lists (docs/skins.md, "List rows"): from these reply and view counts a list row marks its
-- reply or view count as busy, levels 1 to 3 (data-heat), which skins may color. Both are settings of
-- Appearance › Display; the default look does not use them.
INSERT INTO `gonof_common_settings` (`skey`, `svalue`) VALUES ('settings.display.heat_replies','20,50,100');
INSERT INTO `gonof_common_settings` (`skey`, `svalue`) VALUES ('settings.display.heat_views','1000,2000,3500');

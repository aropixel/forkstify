-- The test suite runs on its own database, app_test (doctrine's
-- dbname_suffix): the app user may create and drop it.
GRANT ALL PRIVILEGES ON `app_test`.* TO 'app'@'%';

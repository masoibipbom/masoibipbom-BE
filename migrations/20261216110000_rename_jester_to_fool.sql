-- Đổi tên mã của Gã hề từ jester sang fool (anh trai chốt ngày 2026-12-16), gồm cả ván đã lưu.
-- Giao diện vẫn ghi "Gã hề". Sau migration này, BE bản cũ không lưu được ván có Gã hề.
-- Tài liệu: docs/features/game-history.md.

ALTER TABLE game_players DROP CONSTRAINT game_players_role_check;

UPDATE game_players SET role = 'fool' WHERE role = 'jester';

ALTER TABLE game_players
    ADD CONSTRAINT game_players_role_check
    CHECK (role IN ('werewolf', 'villager', 'seer', 'guard', 'witch', 'hunter', 'cupid', 'half_wolf', 'fool',
                    'traitor', 'bear_tamer', 'elder', 'piper'));

ALTER TABLE games DROP CONSTRAINT games_winner_check;

UPDATE games SET winner = 'fool' WHERE winner = 'jester';

ALTER TABLE games
    ADD CONSTRAINT games_winner_check
    CHECK (winner IN ('village', 'werewolves', 'lovers', 'fool', 'piper'));

-- Cài đặt phòng lưu công tắc vai ở settings.roles.
UPDATE games
SET settings = jsonb_set(settings #- '{roles,jester}', '{roles,fool}', settings #> '{roles,jester}')
WHERE (settings #> '{roles,jester}') IS NOT NULL;

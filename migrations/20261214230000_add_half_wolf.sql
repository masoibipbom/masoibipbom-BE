-- Vai Bán sói (anh trai chốt ngày 2026-12-14): thêm giá trị role mới và cờ đã hóa Sói.
-- turned chỉ có thể true với Bán sói. Tài liệu: docs/features/game-history.md.

ALTER TABLE game_players DROP CONSTRAINT game_players_role_check;

ALTER TABLE game_players
    ADD CONSTRAINT game_players_role_check
    CHECK (role IN ('werewolf', 'villager', 'seer', 'guard', 'witch', 'hunter', 'cupid', 'half_wolf'));

ALTER TABLE game_players
    ADD COLUMN turned BOOLEAN NOT NULL DEFAULT false,
    ADD CONSTRAINT game_players_turned_check CHECK (NOT turned OR role = 'half_wolf');

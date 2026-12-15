-- Vai Gã hề (anh trai chốt ngày 2026-12-15): thêm giá trị role và phe thắng mới.
-- Gã hề thắng một mình khi bị làng treo cổ. Tài liệu: docs/features/game-history.md.

ALTER TABLE game_players DROP CONSTRAINT game_players_role_check;

ALTER TABLE game_players
    ADD CONSTRAINT game_players_role_check
    CHECK (role IN ('werewolf', 'villager', 'seer', 'guard', 'witch', 'hunter', 'cupid', 'half_wolf', 'jester'));

ALTER TABLE games DROP CONSTRAINT games_winner_check;

ALTER TABLE games
    ADD CONSTRAINT games_winner_check
    CHECK (winner IN ('village', 'werewolves', 'lovers', 'jester'));

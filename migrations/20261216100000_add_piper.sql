-- Vai Kẻ thổi sáo (anh trai chốt ngày 2026-12-16): thêm giá trị role và phe thắng mới.
-- Kẻ thổi sáo thắng một mình khi mọi người khác còn sống đều đã bị mê hoặc. Tài liệu: docs/features/game-history.md.

ALTER TABLE game_players DROP CONSTRAINT game_players_role_check;

ALTER TABLE game_players
    ADD CONSTRAINT game_players_role_check
    CHECK (role IN ('werewolf', 'villager', 'seer', 'guard', 'witch', 'hunter', 'cupid', 'half_wolf', 'jester',
                    'traitor', 'bear_tamer', 'elder', 'piper'));

ALTER TABLE games DROP CONSTRAINT games_winner_check;

ALTER TABLE games
    ADD CONSTRAINT games_winner_check
    CHECK (winner IN ('village', 'werewolves', 'lovers', 'jester', 'piper'));

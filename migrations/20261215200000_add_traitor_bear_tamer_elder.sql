-- Vai Kẻ phản bội, Người nuôi gấu, Già làng (anh trai chốt ngày 2026-12-15): thêm giá trị role mới.
-- Phe thắng không đổi: Kẻ phản bội thắng cùng 'werewolves'. Tài liệu: docs/features/game-history.md.

ALTER TABLE game_players DROP CONSTRAINT game_players_role_check;

ALTER TABLE game_players
    ADD CONSTRAINT game_players_role_check
    CHECK (role IN ('werewolf', 'villager', 'seer', 'guard', 'witch', 'hunter', 'cupid', 'half_wolf', 'jester',
                    'traitor', 'bear_tamer', 'elder'));

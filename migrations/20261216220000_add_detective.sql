-- Vai Thám tử (anh trai chốt ngày 2026-12-16): thêm giá trị role mới.
-- Kết quả điều tra nằm trong data của night_resolved (detective_check), không cần đổi bảng. Tài liệu: docs/features/game-history.md.

ALTER TABLE game_players DROP CONSTRAINT game_players_role_check;

ALTER TABLE game_players
    ADD CONSTRAINT game_players_role_check
    CHECK (role IN ('werewolf', 'villager', 'seer', 'guard', 'witch', 'hunter', 'cupid', 'half_wolf', 'fool',
                    'traitor', 'bear_tamer', 'elder', 'piper', 'beast_hunter', 'headhunter', 'detective'));

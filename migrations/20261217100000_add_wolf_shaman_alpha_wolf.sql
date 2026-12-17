-- Vai Sói Pháp Sư và Sói Đầu Đàn (anh trai chốt ngày 2026-12-17): thêm hai giá trị role mới.
-- Người bị yểm nằm trong data của night_resolved (hexed), không cần đổi bảng. Tài liệu: docs/features/game-history.md.

ALTER TABLE game_players DROP CONSTRAINT game_players_role_check;

ALTER TABLE game_players
    ADD CONSTRAINT game_players_role_check
    CHECK (role IN ('werewolf', 'villager', 'seer', 'guard', 'witch', 'hunter', 'cupid', 'half_wolf', 'fool',
                    'traitor', 'bear_tamer', 'elder', 'piper', 'beast_hunter', 'headhunter', 'detective',
                    'wolf_shaman', 'alpha_wolf'));

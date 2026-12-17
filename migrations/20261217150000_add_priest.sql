-- Vai Mục Sư (anh trai chốt ngày 2026-12-17): thêm giá trị role và loại nhật ký holy_water mới.
-- Nước thánh vẩy ban ngày, mỗi ván tối đa một lần. Tài liệu: docs/features/game-history.md.

ALTER TABLE game_players DROP CONSTRAINT game_players_role_check;

ALTER TABLE game_players
    ADD CONSTRAINT game_players_role_check
    CHECK (role IN ('werewolf', 'villager', 'seer', 'guard', 'witch', 'hunter', 'cupid', 'half_wolf', 'fool',
                    'traitor', 'bear_tamer', 'elder', 'piper', 'beast_hunter', 'headhunter', 'detective',
                    'wolf_shaman', 'alpha_wolf', 'priest'));

ALTER TABLE game_events DROP CONSTRAINT game_events_kind_check;

ALTER TABLE game_events
    ADD CONSTRAINT game_events_kind_check
    CHECK (kind IN ('headhunter_target', 'lovers_paired', 'night_resolved', 'vote_resolved', 'hunter_shot',
                    'holy_water'));

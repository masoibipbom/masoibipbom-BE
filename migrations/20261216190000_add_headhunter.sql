-- Vai Thợ săn người (anh trai chốt ngày 2026-12-16): thêm giá trị role, phe thắng và loại nhật ký mới.
-- Thợ săn người thắng một mình khi làng treo cổ đúng mục tiêu máy chọn đầu ván. Tài liệu: docs/features/game-history.md.

ALTER TABLE game_players DROP CONSTRAINT game_players_role_check;

ALTER TABLE game_players
    ADD CONSTRAINT game_players_role_check
    CHECK (role IN ('werewolf', 'villager', 'seer', 'guard', 'witch', 'hunter', 'cupid', 'half_wolf', 'fool',
                    'traitor', 'bear_tamer', 'elder', 'piper', 'beast_hunter', 'headhunter'));

ALTER TABLE games DROP CONSTRAINT games_winner_check;

ALTER TABLE games
    ADD CONSTRAINT games_winner_check
    CHECK (winner IN ('village', 'werewolves', 'lovers', 'fool', 'piper', 'headhunter'));

ALTER TABLE game_events DROP CONSTRAINT game_events_kind_check;

ALTER TABLE game_events
    ADD CONSTRAINT game_events_kind_check
    CHECK (kind IN ('headhunter_target', 'lovers_paired', 'night_resolved', 'vote_resolved', 'hunter_shot'));

-- Vai Thợ săn quái thú (anh trai chốt ngày 2026-12-16): thêm giá trị role mới. Vai này thắng cùng phe Dân nên không thêm phe thắng.
-- game_events.kind giữ 'hunter_shot' cho các ván đã lưu: từ bản này Thợ săn kéo người chết theo ngay, không còn pha bắn riêng.
-- Tài liệu: docs/features/game-history.md.

ALTER TABLE game_players DROP CONSTRAINT game_players_role_check;

ALTER TABLE game_players
    ADD CONSTRAINT game_players_role_check
    CHECK (role IN ('werewolf', 'villager', 'seer', 'guard', 'witch', 'hunter', 'cupid', 'half_wolf', 'fool',
                    'traitor', 'bear_tamer', 'elder', 'piper', 'beast_hunter'));

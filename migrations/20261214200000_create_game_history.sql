-- Lịch sử ván đã kết thúc (M4, anh trai chốt ngày 2026-12-14): tóm tắt ván, người chơi và nhật ký diễn biến.
-- Ván đang chơi chỉ nằm trong RAM; mỗi ván chỉ được ghi một lần khi vào game_over.
-- Tài liệu: docs/features/game-history.md. Giá trị chữ khớp với src/repository/games.rs.

CREATE TABLE games (
    id              UUID        PRIMARY KEY,
    room_code       TEXT        NOT NULL CHECK (room_code ~ '^[0-9]{6}$'),
    started_at      TIMESTAMPTZ NOT NULL,
    ended_at        TIMESTAMPTZ NOT NULL,
    moderator_mode  TEXT        NOT NULL
                                CHECK (moderator_mode IN ('host_plays', 'host_spectates', 'auto')),
    settings        JSONB       NOT NULL CHECK (jsonb_typeof(settings) = 'object'),
    winner          TEXT        CHECK (winner IN ('village', 'werewolves', 'lovers')),
    ended_by        TEXT        NOT NULL CHECK (ended_by IN ('rules', 'moderator')),
    nights          SMALLINT    NOT NULL CHECK (nights >= 0),
    player_count    SMALLINT    NOT NULL CHECK (player_count BETWEEN 5 AND 15),
    CHECK (ended_at >= started_at),
    -- Chủ phòng kết thúc ván (end_game) thì không ai thắng.
    CHECK (ended_by = 'rules' OR winner IS NULL)
);

-- Phục vụ truy vấn ván mới nhất trước, thứ tự ổn định khi trùng thời gian.
CREATE INDEX games_ended_at_id_idx ON games (ended_at DESC, id DESC);

-- seat là thứ tự trong ván (0..player_count-1), không tính quản trò đứng ngoài.
-- player_id là id phiên trong phòng, không phải tài khoản: cùng một người ở hai phòng có hai id khác nhau.
CREATE TABLE game_players (
    game_id      UUID     NOT NULL REFERENCES games (id) ON DELETE CASCADE,
    seat         SMALLINT NOT NULL CHECK (seat BETWEEN 0 AND 14),
    player_id    UUID     NOT NULL,
    nickname     TEXT     NOT NULL CHECK (char_length(nickname) BETWEEN 1 AND 10),
    role         TEXT     NOT NULL
                          CHECK (role IN ('werewolf', 'villager', 'seer', 'guard', 'witch', 'hunter', 'cupid')),
    alive_at_end BOOLEAN  NOT NULL,
    is_lover     BOOLEAN  NOT NULL,
    won          BOOLEAN  NOT NULL,
    PRIMARY KEY (game_id, seat),
    UNIQUE (game_id, player_id)
);

-- Nhật ký theo thứ tự xảy ra. Cấu trúc data của từng kind mô tả trong docs/features/game-history.md.
CREATE TABLE game_events (
    game_id UUID        NOT NULL REFERENCES games (id) ON DELETE CASCADE,
    seq     INTEGER     NOT NULL CHECK (seq >= 0),
    at      TIMESTAMPTZ NOT NULL,
    kind    TEXT        NOT NULL
                        CHECK (kind IN ('lovers_paired', 'night_resolved', 'vote_resolved', 'hunter_shot')),
    data    JSONB       NOT NULL CHECK (jsonb_typeof(data) = 'object'),
    PRIMARY KEY (game_id, seq)
);

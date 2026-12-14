-- Phòng chơi Ma Sói. Ràng buộc CHECK khớp với kiểm tra trong `src/domain/room.rs`.
CREATE TABLE rooms (
    id          UUID        PRIMARY KEY,
    name        TEXT        NOT NULL CHECK (char_length(name) BETWEEN 1 AND 50),
    max_players SMALLINT    NOT NULL CHECK (max_players BETWEEN 5 AND 20),
    status      TEXT        NOT NULL DEFAULT 'waiting'
                            CHECK (status IN ('waiting', 'playing', 'finished')),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Phục vụ danh sách phòng mới nhất trước, thứ tự ổn định khi trùng thời gian.
CREATE INDEX rooms_created_at_id_idx ON rooms (created_at DESC, id DESC);

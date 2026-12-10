DROP TABLE IF EXISTS visits;
DROP TABLE IF EXISTS sessions;
DROP TABLE IF EXISTS rooms;
CREATE TABLE rooms (id BIGINT PRIMARY KEY, name TEXT NOT NULL);
CREATE TABLE sessions (
 id BIGSERIAL PRIMARY KEY,
 title TEXT NOT NULL,
 seats INTEGER NOT NULL,
 room_id BIGINT NOT NULL REFERENCES rooms(id)
);
CREATE TABLE visits (id INTEGER PRIMARY KEY, count INTEGER NOT NULL);
INSERT INTO rooms VALUES (1,'Lab A'), (2,'Lab B');
INSERT INTO sessions (title,seats,room_id) VALUES
 ('Rust basics',5,1), ('SQL clinic',2,1), ('API workshop',8,2);
INSERT INTO visits VALUES (1,0);

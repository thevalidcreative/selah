-- Stage 4: songs and plans shared with other computers through a folder.
--
-- What each shared item looked like when this computer and the folder last
-- agreed, so a later difference tells which of the two was changed.
CREATE TABLE shared_items (
    kind   TEXT NOT NULL,
    id     TEXT NOT NULL,
    agreed TEXT NOT NULL,

    PRIMARY KEY (kind, id)
);

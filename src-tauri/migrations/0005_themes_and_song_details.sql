-- Stage 2: a look per plan item, and the details a church must show with a song.

-- The theme an item is drawn with. NULL follows the choice made in Settings.
ALTER TABLE presentation_items ADD COLUMN theme_id TEXT;

ALTER TABLE songs ADD COLUMN copyright TEXT;
ALTER TABLE songs ADD COLUMN ccli_number TEXT;
-- JSON array of 1-based section positions in the order they are sung. Empty
-- means straight through.
ALTER TABLE songs ADD COLUMN verse_order TEXT NOT NULL DEFAULT '[]';

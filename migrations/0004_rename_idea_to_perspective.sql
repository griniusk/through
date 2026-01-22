-- Rename idea_inputs table to lenses
ALTER TABLE idea_inputs RENAME TO lenses;

-- Rename idea_input_id column in narrative_options to lens_id
ALTER TABLE narrative_options RENAME COLUMN idea_input_id TO lens_id;

-- Rename lens_blocks table to lens_chapters
ALTER TABLE lens_blocks RENAME TO lens_chapters;

-- Update the foreign key constraint name (optional, for clarity)
-- The constraint will automatically follow the column rename

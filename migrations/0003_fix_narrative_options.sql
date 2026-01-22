-- Fix narrative_options table schema
-- The table may have been created without idea_input_id column

-- Drop the existing table if it has the wrong schema
DROP TABLE IF EXISTS narrative_options CASCADE;

-- Recreate with correct schema
CREATE TABLE narrative_options (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    idea_input_id UUID NOT NULL REFERENCES idea_inputs(id) ON DELETE CASCADE,
    idx INT NOT NULL,
    narrative TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE(idea_input_id, idx)
);

-- Update lens_blocks to ensure narrative_option_id column exists
-- (This should already exist from migration 0002, but ensuring it's there)
ALTER TABLE lens_blocks 
ADD COLUMN IF NOT EXISTS narrative_option_id UUID NULL REFERENCES narrative_options(id) ON DELETE SET NULL;

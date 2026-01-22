-- Enable extensions
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- Users (MVP: can stub auth later; for now a single user or device-id)
CREATE TABLE IF NOT EXISTS users (
                                     id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
    );

-- Raw idea inputs
CREATE TYPE idea_kind AS ENUM ('lens_ready', 'outcome', 'factual', 'ambiguous');

CREATE TABLE IF NOT EXISTS idea_inputs (
                                           id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    raw_text TEXT NOT NULL,
    kind idea_kind NOT NULL DEFAULT 'ambiguous',
    source TEXT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
    );

-- Blocks (Through "lens blocks")
CREATE TYPE block_state AS ENUM ('draft', 'committed', 'completed', 'discarded');

CREATE TABLE IF NOT EXISTS lens_blocks (
                                           id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    idea_input_id UUID NULL REFERENCES idea_inputs(id) ON DELETE SET NULL,

    title TEXT NULL, -- optional user label

    narrative TEXT NOT NULL DEFAULT '',
    duration_days INT NOT NULL DEFAULT 14,
    starts_at TIMESTAMPTZ NULL,
    ends_at TIMESTAMPTZ NULL,

    state block_state NOT NULL DEFAULT 'draft',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
    );

-- Stances
CREATE TABLE IF NOT EXISTS stances (
                                       id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    block_id UUID NOT NULL REFERENCES lens_blocks(id) ON DELETE CASCADE,
    idx INT NOT NULL,
    text TEXT NOT NULL,
    riddle TEXT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE(block_id, idx)
    );

-- Reflections (micro logs)
CREATE TABLE IF NOT EXISTS reflections (
                                           id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    block_id UUID NOT NULL REFERENCES lens_blocks(id) ON DELETE CASCADE,
    tested BOOLEAN NOT NULL,
    note TEXT NULL,
    tags TEXT[] NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
    );

-- Reviews (end-of-block)
CREATE TYPE review_verdict AS ENUM ('yes', 'neutral', 'no');
CREATE TYPE review_decision AS ENUM ('keep', 'modify', 'discard', 'extend');

CREATE TABLE IF NOT EXISTS reviews (
                                       id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    block_id UUID NOT NULL UNIQUE REFERENCES lens_blocks(id) ON DELETE CASCADE,
    verdict review_verdict NOT NULL,
    decision review_decision NOT NULL,
    note TEXT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
    );

-- Summary docs
CREATE TABLE IF NOT EXISTS summary_docs (
                                            id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    block_id UUID NOT NULL UNIQUE REFERENCES lens_blocks(id) ON DELETE CASCADE,
    content TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
    );

-- Keep updated_at fresh
CREATE OR REPLACE FUNCTION set_updated_at() RETURNS TRIGGER AS $$
BEGIN
  NEW.updated_at = now();
RETURN NEW;
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS lens_blocks_updated_at ON lens_blocks;
CREATE TRIGGER lens_blocks_updated_at
    BEFORE UPDATE ON lens_blocks
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- Add reflection signal enum
CREATE TYPE reflection_signal AS ENUM ('some', 'none');

-- Add signal column to reflections (nullable for backward compatibility)
ALTER TABLE reflections 
ADD COLUMN IF NOT EXISTS signal reflection_signal NULL;

-- Add seek_eligible flag to users (user-level seek eligibility)
ALTER TABLE users 
ADD COLUMN IF NOT EXISTS seek_eligible BOOLEAN NOT NULL DEFAULT false;

-- Create manifestos table to store dynamically generated manifestos
CREATE TABLE IF NOT EXISTS manifestos (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    text TEXT NOT NULL,
    lines TEXT[] NOT NULL DEFAULT '{}',
    generated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Index for fetching latest manifesto per user
CREATE INDEX IF NOT EXISTS idx_manifestos_user_generated ON manifestos(user_id, generated_at DESC);

-- Create seeks table to track seek invitations
CREATE TABLE IF NOT EXISTS seeks (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    text TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending', -- pending, opened, ignored
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    consumed_at TIMESTAMPTZ NULL
);

CREATE INDEX IF NOT EXISTS idx_seeks_user_status ON seeks(user_id, status);

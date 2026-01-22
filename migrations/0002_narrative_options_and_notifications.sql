-- Narrative options (generated from idea inputs)
CREATE TABLE IF NOT EXISTS narrative_options (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    idea_input_id UUID NOT NULL REFERENCES idea_inputs(id) ON DELETE CASCADE,
    idx INT NOT NULL,
    narrative TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE(idea_input_id, idx)
);

-- Add narrative_option_id to lens_blocks
ALTER TABLE lens_blocks 
ADD COLUMN IF NOT EXISTS narrative_option_id UUID NULL REFERENCES narrative_options(id) ON DELETE SET NULL,
ADD COLUMN IF NOT EXISTS committed_at TIMESTAMPTZ NULL;

-- Notifications (scheduler source of truth)
CREATE TABLE IF NOT EXISTS notifications (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    lens_block_id UUID NULL REFERENCES lens_blocks(id) ON DELETE CASCADE,
    kind TEXT NOT NULL, -- daily_primer, eod_reflection, end_block_prompt
    due_at TIMESTAMPTZ NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending', -- pending, sent, canceled
    payload JSONB NOT NULL DEFAULT '{}',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_notifications_due ON notifications(due_at, status) WHERE status = 'pending';
CREATE INDEX IF NOT EXISTS idx_notifications_user ON notifications(user_id);
CREATE INDEX IF NOT EXISTS idx_notifications_block ON notifications(lens_block_id);

-- Notification outbox (what mobile will poll)
CREATE TABLE IF NOT EXISTS notification_outbox (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    notification_id UUID NOT NULL REFERENCES notifications(id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    kind TEXT NOT NULL,
    payload JSONB NOT NULL DEFAULT '{}',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_outbox_user_created ON notification_outbox(user_id, created_at DESC);

-- Update reflections to include kind
ALTER TABLE reflections 
ADD COLUMN IF NOT EXISTS kind TEXT NOT NULL DEFAULT 'daily';

-- Update lens_blocks state enum to include 'active' and 'ended'
ALTER TYPE block_state ADD VALUE IF NOT EXISTS 'active';
ALTER TYPE block_state ADD VALUE IF NOT EXISTS 'ended';

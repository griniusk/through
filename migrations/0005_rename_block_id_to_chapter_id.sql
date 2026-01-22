-- Rename block_id columns to chapter_id in related tables
ALTER TABLE reflections RENAME COLUMN block_id TO chapter_id;
ALTER TABLE reviews RENAME COLUMN block_id TO chapter_id;
ALTER TABLE stances RENAME COLUMN block_id TO chapter_id;
ALTER TABLE summary_docs RENAME COLUMN block_id TO chapter_id;

-- Rename lens_block_id to lens_chapter_id in notifications
ALTER TABLE notifications RENAME COLUMN lens_block_id TO lens_chapter_id;

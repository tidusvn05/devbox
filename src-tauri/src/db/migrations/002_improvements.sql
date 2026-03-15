-- Add read_only mode for production safety
ALTER TABLE connections ADD COLUMN read_only INTEGER DEFAULT 0;

-- Add pinned field for connection favorites
ALTER TABLE connections ADD COLUMN pinned INTEGER DEFAULT 0;

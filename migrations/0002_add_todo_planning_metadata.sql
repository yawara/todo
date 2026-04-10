ALTER TABLE todos
ADD COLUMN priority TEXT NOT NULL DEFAULT 'medium'
CHECK (priority IN ('low', 'medium', 'high'));

ALTER TABLE todos
ADD COLUMN due_date TEXT NULL;

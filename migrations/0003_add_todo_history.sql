CREATE TABLE IF NOT EXISTS todo_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    action_type TEXT NOT NULL CHECK (
        action_type IN (
            'create',
            'edit',
            'toggle',
            'delete',
            'clear_completed',
            'toggle_all',
            'undo'
        )
    ),
    entity_scope TEXT NOT NULL CHECK (entity_scope IN ('single', 'batch')),
    before_state_json TEXT NOT NULL,
    after_state_json TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    undo_target_id INTEGER NULL REFERENCES todo_history(id)
);

CREATE UNIQUE INDEX IF NOT EXISTS todo_history_undo_target_id_unique
ON todo_history (undo_target_id)
WHERE undo_target_id IS NOT NULL;

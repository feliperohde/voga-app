-- What changed in the public money followed (alerts.rs): a new contract or tender, an aditivo, a
-- contract ending, a signal on a recent record. Shown in the app and, on Android, notified by the
-- background job.
CREATE TABLE alerts (
    id TEXT PRIMARY KEY NOT NULL,
    investigation_id TEXT NOT NULL REFERENCES investigations(id) ON DELETE CASCADE,
    key TEXT NOT NULL,              -- what it is about, so it is raised once
    kind TEXT NOT NULL,             -- contract | purchase | term | ending | signal
    title TEXT NOT NULL,
    body TEXT NOT NULL,
    spending_id TEXT REFERENCES spending(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    notified_at TEXT,
    seen_at TEXT,
    UNIQUE (investigation_id, key)
);
CREATE INDEX idx_alerts_new ON alerts (seen_at, created_at);

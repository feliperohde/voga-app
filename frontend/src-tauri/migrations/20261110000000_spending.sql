-- Public money as records (spending.rs): purchases (licitações), contracts and budget lines, each
-- with what was planned and what happened, in value (planned/actual) and in time (due_at/ends_at).
-- investigations.kind gains spending (a city's public money): no news, videos or claim analysis.

CREATE TABLE spending (
    id TEXT PRIMARY KEY NOT NULL,
    investigation_id TEXT NOT NULL REFERENCES investigations(id) ON DELETE CASCADE,
    source_id TEXT REFERENCES sources(id) ON DELETE CASCADE,
    kind TEXT NOT NULL,              -- purchase | contract | budget
    reference TEXT NOT NULL,         -- PNCP numeroControlePNCP; "ibge/year/função" for a budget line
    parent TEXT,                     -- a contract's purchase (numeroControlePncpCompra)
    body_cnpj TEXT,
    body TEXT,
    supplier_cnpj TEXT,              -- never a CPF: a person supplier keeps only the name
    supplier TEXT,
    label TEXT NOT NULL,             -- the object, or the budget's função
    modality TEXT,
    status TEXT,
    planned REAL,                    -- estimated, initial value, dotação atualizada
    actual REAL,                     -- awarded, with the aditivos, liquidado
    published_at TEXT,
    started_at TEXT,
    due_at TEXT,                     -- the end first published
    ends_at TEXT,                    -- the end now (aditivos)
    url TEXT NOT NULL,
    data TEXT NOT NULL DEFAULT '{}',
    updated_at TEXT NOT NULL,
    UNIQUE (investigation_id, kind, reference)
);
CREATE INDEX idx_spending_list ON spending (investigation_id, kind, published_at);
CREATE INDEX idx_spending_supplier ON spending (supplier_cnpj);

-- The city halls collected so far come again from the term's start, to fill the table; their
-- documents are not saved twice (same URL) and the contracts' ties are drawn again, one per
-- supplier and year (two contracts signed the same day no longer collapse into one).
DELETE FROM relations WHERE label IN ('CONTRACTED', 'FUNDS');
UPDATE sources SET cursor = json_remove(cursor, '$.day') WHERE kind = 'pncp_prefeitura';

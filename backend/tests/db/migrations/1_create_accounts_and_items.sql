CREATE TABLE orm_accounts (
    id BIGSERIAL PRIMARY KEY,
    email TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL CHECK (char_length(name) > 0),
    team_name TEXT,
    points BIGINT NOT NULL DEFAULT 0,
    meta JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE orm_items (
    account_id BIGINT NOT NULL REFERENCES orm_accounts(id) ON DELETE CASCADE,
    code TEXT NOT NULL,
    label TEXT NOT NULL,
    PRIMARY KEY (account_id, code)
);

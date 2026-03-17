CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    username CITEXT NOT NULL,
    email CITEXT NOT NULL,
    password TEXT NOT NULL,
    invite_id INT NOT NULL REFERENCES invites(id),
    avatar_url TEXT,
    is_private BOOL NOT NULL DEFAULT false,
    is_admin BOOL NOT NULL DEFAULT false,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
)

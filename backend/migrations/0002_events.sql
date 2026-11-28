CREATE TABLE events (
 id UUID PRIMARY KEY,
 title TEXT NOT NULL,
 description TEXT NOT NULL DEFAULT '',
 starts_at TIMESTAMPTZ NOT NULL,
 location TEXT NOT NULL,
 address TEXT NOT NULL DEFAULT '',
 capacity INTEGER NOT NULL CHECK (capacity > 0),
 status TEXT NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'published')),
 created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE registrations (
 id UUID PRIMARY KEY,
 event_id UUID NOT NULL REFERENCES events(id) ON DELETE CASCADE,
 user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
 team_name TEXT NOT NULL,
 member_count INTEGER NOT NULL CHECK (member_count > 0),
 created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
 UNIQUE (event_id,user_id)
);

ALTER TABLE registrations ADD COLUMN score_half INTEGER CHECK (score_half >= 0 AND score_half <= 200000);
ALTER TABLE events ADD COLUMN results_announced_at TIMESTAMPTZ;
CREATE TABLE event_publications (
 event_id UUID PRIMARY KEY REFERENCES events(id) ON DELETE CASCADE,
 published_at TIMESTAMPTZ NOT NULL DEFAULT now(),
 quiz JSONB NOT NULL,
 questions JSONB NOT NULL
);
CREATE TABLE event_publication_images (
 event_id UUID NOT NULL REFERENCES event_publications(event_id) ON DELETE CASCADE,
 question_id UUID NOT NULL,
 slot TEXT NOT NULL,
 image_data BYTEA NOT NULL,
 image_type TEXT NOT NULL,
 PRIMARY KEY(event_id, question_id, slot)
);

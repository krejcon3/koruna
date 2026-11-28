CREATE TABLE questions (
 id UUID PRIMARY KEY,
 kind TEXT NOT NULL CHECK (kind IN ('choice','text')),
 prompt TEXT NOT NULL DEFAULT '',
 answers JSONB NOT NULL DEFAULT '[]',
 correct_answer TEXT NOT NULL,
 tags TEXT[] NOT NULL DEFAULT '{}',
 created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
 updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE question_images (
 question_id UUID NOT NULL REFERENCES questions(id) ON DELETE CASCADE,
 slot TEXT NOT NULL CHECK (slot IN ('prompt','a','b','c','d','answer')),
 image_data BYTEA NOT NULL,
 image_type TEXT NOT NULL,
 PRIMARY KEY(question_id,slot)
);
CREATE TABLE quizzes (
 id UUID PRIMARY KEY,
 title TEXT NOT NULL,
 description TEXT NOT NULL DEFAULT '',
 timeline JSONB NOT NULL DEFAULT '[]',
 created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
 updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
ALTER TABLE events ADD COLUMN quiz_id UUID REFERENCES quizzes(id) ON DELETE SET NULL;

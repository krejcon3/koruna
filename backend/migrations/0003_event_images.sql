ALTER TABLE events ADD COLUMN image_data BYTEA;
ALTER TABLE events ADD COLUMN image_type TEXT;
ALTER TABLE events ADD CONSTRAINT event_image_pair CHECK ((image_data IS NULL AND image_type IS NULL) OR (image_data IS NOT NULL AND image_type IN ('image/jpeg', 'image/png', 'image/webp')));

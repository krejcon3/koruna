ALTER TABLE events ADD COLUMN quiz_state TEXT NOT NULL DEFAULT 'ready' CHECK (quiz_state IN ('ready','running','finished','closed'));
UPDATE events e SET quiz_state = CASE
 WHEN EXISTS(SELECT 1 FROM event_publications p WHERE p.event_id=e.id) THEN 'closed'
 WHEN e.results_announced_at IS NOT NULL OR EXISTS(SELECT 1 FROM registrations r WHERE r.event_id=e.id AND r.score_half IS NOT NULL) THEN 'finished'
 ELSE 'ready' END;

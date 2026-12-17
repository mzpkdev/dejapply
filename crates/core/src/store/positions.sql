-- Select and count positions before loading their source payloads. Filtering
-- by one board still keeps a matched position's other live links available.
WITH matches AS (
    SELECT position_id, min(first_seen) AS created, max(last_seen) AS seen,
           max(salary_changed_at) AS changed,
           min(coalesce(julianday(expires_at) <= julianday(:now), 0)) AS expired,
           max((:board IS NULL OR board = :board) AND (NOT :remote OR remote)
               AND (:keyword = '' OR instr(search_text, :keyword) > 0 OR EXISTS (
                   SELECT 1 FROM listing_keywords WHERE keyword = :keyword AND listing_id = l.id
               ))
               AND (:include_expired OR coalesce(julianday(expires_at) > julianday(:now), 1))) AS hit
    FROM position_listings l GROUP BY position_id
), selected AS (
    SELECT p.id, m.created, m.seen, m.changed, p.dismissed, m.expired, count(*) OVER () AS total
    FROM matches m JOIN positions p ON p.id = m.position_id
    WHERE m.hit AND p.dismissed = :dismissed AND (:dismissed OR m.expired = :expired)
      AND (NOT :recent OR julianday(m.created) >= julianday(:now, '-1 day'))
      AND (NOT :salary_changed OR m.changed IS NOT NULL)
      AND p.id NOT IN (SELECT value FROM json_each(:excluded))
    ORDER BY m.created DESC, p.id
    LIMIT :rows
)
SELECT s.id, s.created, s.seen, s.changed, s.dismissed, s.expired, s.total,
       l.company_key, l.title_key, l.payload
FROM selected s JOIN position_listings l ON l.position_id = s.id
WHERE :include_expired OR coalesce(julianday(l.expires_at) > julianday(:now), 1)
ORDER BY s.created DESC, s.id, l.id

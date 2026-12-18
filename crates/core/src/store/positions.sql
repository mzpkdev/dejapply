-- Select and count positions before loading their source payloads. Filtering
-- by one board still keeps a matched position's other live links available.
WITH matches AS (
    SELECT position_id, min(first_seen) AS created, max(last_seen) AS seen,
           max(salary_changed_at) AS changed,
           min(coalesce(julianday(expires_at) <= julianday(:now), 0)) AS expired,
           -- Require one listing to satisfy every filter, then show that listing first.
           min(CASE WHEN (:board IS NULL OR board = :board)
               AND (:include_expired OR coalesce(julianday(expires_at) > julianday(:now), 1))
               AND (:keyword = '' OR instr(search_text, :keyword) > 0 OR EXISTS (
                   SELECT 1 FROM listing_keywords WHERE keyword = :keyword AND listing_id = l.id
               ))
               AND (:mode IS NULL OR payload ->> 'workMode' = :mode)
               AND (:company = '' OR instr(fold(payload ->> 'company'), :company) > 0)
               AND (:city = '' OR EXISTS (
                   SELECT 1 FROM json_each(l.payload, '$.cities') WHERE instr(fold(value), :city) > 0
               ))
               AND (:skill = '' OR EXISTS (
                   SELECT 1 FROM json_each(l.payload, '$.skills') WHERE value = :skill COLLATE NOCASE
               ))
               AND (:level = '' OR EXISTS (
                   SELECT 1 FROM json_each(l.payload, '$.seniority') WHERE value = :level COLLATE NOCASE
               ))
               AND (:contract IS NULL OR payload ->> '$.salary.contract' = :contract)
               AND (NOT :paid OR payload ->> '$.salary.max' IS NOT NULL OR payload ->> '$.salary.min' IS NOT NULL
                    OR payload ->> 'salaryText' IS NOT NULL)
               AND (:minimum IS NULL OR (
                   payload ->> '$.salary.currency' = 'PLN' AND payload ->> '$.salary.period' = :period
                   AND coalesce(payload ->> '$.salary.max', payload ->> '$.salary.min') >= :minimum
               ))
               THEN l.id END) AS match_id
    FROM position_listings l GROUP BY position_id
), eligible AS MATERIALIZED (
    SELECT p.id, m.match_id, m.created, m.seen, m.changed, p.dismissed, m.expired
    FROM matches m JOIN positions p ON p.id = m.position_id
    WHERE m.match_id IS NOT NULL AND p.dismissed = :dismissed AND (:dismissed OR m.expired = :expired)
      AND (NOT :recent OR julianday(m.created) >= julianday(:now, '-1 day'))
      AND (NOT :salary_changed OR m.changed IS NOT NULL)
      AND p.id NOT IN (SELECT value FROM json_each(:excluded))
), selected AS (
    SELECT * FROM eligible
    WHERE :after_time IS NULL OR created < :after_time OR (created = :after_time AND id > :after_id)
    ORDER BY created DESC, id
    LIMIT :rows
)
SELECT s.id, s.created, s.seen, s.changed, s.dismissed, s.expired, counts.total,
       l.company_key, l.title_key, l.payload
FROM (SELECT count(*) AS total FROM eligible) counts
LEFT JOIN selected s ON true
LEFT JOIN position_listings l ON l.position_id = s.id
    AND (:include_expired OR coalesce(julianday(l.expires_at) > julianday(:now), 1))
ORDER BY s.created DESC, s.id, (l.id = s.match_id) DESC, l.id

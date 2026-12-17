-- Compare visible jobs only with earlier listings at the same employer.
CREATE INDEX listings_employer_seen ON position_listings(company_key, first_seen, position_id);

-- Synthetic designation, outside the setup client's write authority.
CREATE TABLE designation (
    installation text PRIMARY KEY CHECK (installation = 'fixture'),
    sid text NOT NULL,
    UNIQUE (installation, sid)
);
INSERT INTO designation VALUES ('fixture','S-1-5-21-111-222-333-1001');
CREATE TABLE owner_record (
    installation text PRIMARY KEY,
    sid text NOT NULL,
    verifier text NOT NULL,
    nonce bytea NOT NULL CHECK (octet_length(nonce) = 12),
    sealed_seed bytea NOT NULL CHECK (octet_length(sealed_seed) = 48),
    FOREIGN KEY (installation, sid) REFERENCES designation(installation, sid)
);
GRANT SELECT ON designation TO enrol_fixture;
GRANT SELECT, INSERT ON owner_record TO enrol_fixture;

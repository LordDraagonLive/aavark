-- Disposable values only. No authentication service or live connector.
CREATE TABLE sessions (sid text PRIMARY KEY, galaxy text NOT NULL, active boolean NOT NULL);
INSERT INTO sessions VALUES ('s1','shop',true), ('s2','personal',true), ('s3','shop',true);
CREATE TABLE inventory (galaxy text, sku text, units int NOT NULL, PRIMARY KEY(galaxy,sku));
CREATE TABLE ledger (galaxy text, sku text, units int NOT NULL, PRIMARY KEY(galaxy,sku));
INSERT INTO inventory VALUES ('shop','demo-1',7), ('personal','demo-1',91),
  ('shop','missing-proof',2), ('shop','bad-proof',3);
INSERT INTO ledger VALUES ('shop','demo-1',7), ('personal','demo-1',91), ('shop','bad-proof',4);
CREATE TABLE tasks (
  galaxy text, sid text REFERENCES sessions, retry text, fingerprint bytea NOT NULL,
  state text NOT NULL CHECK (state IN ('queued','cancelled','verified','unverified')),
  units int, PRIMARY KEY (galaxy,sid,retry)
);
CREATE TABLE events (
  galaxy text, sid text, retry text, seq int CHECK (seq IN (1,2)), outcome text NOT NULL,
  PRIMARY KEY (galaxy,sid,retry,seq), FOREIGN KEY(galaxy,sid,retry) REFERENCES tasks
);
CREATE FUNCTION permitted(text,text) RETURNS boolean LANGUAGE sql SECURITY DEFINER
SET search_path = pg_catalog AS $$
  SELECT active FROM public.sessions WHERE sid=$1 AND galaxy=$2 FOR SHARE
$$;
REVOKE ALL ON FUNCTION permitted(text,text) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION permitted(text,text) TO fixture_client;
GRANT SELECT ON inventory,ledger,tasks,events TO fixture_client;
GRANT INSERT ON tasks,events TO fixture_client;
GRANT UPDATE(state,units) ON tasks TO fixture_client;

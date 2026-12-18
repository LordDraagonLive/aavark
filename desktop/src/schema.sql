CREATE TABLE IF NOT EXISTS turns (
  owner text NOT NULL,
  galaxy text NOT NULL CHECK (galaxy IN ('personal','helagen','osusala','development')),
  id text NOT NULL,
  seq bigint GENERATED ALWAYS AS IDENTITY,
  prompt bytea NOT NULL,
  answer bytea,
  model text NOT NULL,
  state text NOT NULL CHECK (state IN ('pending','complete','cancelled','failed','interrupted')),
  PRIMARY KEY(owner,galaxy,id),
  UNIQUE(owner,galaxy,seq),
  CHECK ((state='complete') = (answer IS NOT NULL))
);
GRANT SELECT, INSERT, UPDATE(answer,state) ON turns TO aarvak_chat;

-- The limited chat role defaults to zero visible rows without both settings.
ALTER TABLE turns ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS scoped_turns ON turns;
CREATE POLICY scoped_turns ON turns TO aarvak_chat
  USING (owner = current_setting('aarvak.owner', true)
     AND galaxy = current_setting('aarvak.galaxy', true))
  WITH CHECK (owner = current_setting('aarvak.owner', true)
     AND galaxy = current_setting('aarvak.galaxy', true));

CREATE TABLE IF NOT EXISTS library (
  owner text NOT NULL,
  galaxy text NOT NULL CHECK (galaxy IN ('personal','helagen','osusala','development')),
  kind text NOT NULL CHECK (kind IN ('memory','archive')),
  id text NOT NULL,
  version integer NOT NULL CHECK (version > 0),
  seq bigint GENERATED ALWAYS AS IDENTITY,
  saved timestamptz NOT NULL DEFAULT now(),
  payload bytea NOT NULL,
  PRIMARY KEY(owner,galaxy,kind,id,version)
);
CREATE INDEX IF NOT EXISTS library_order ON library(owner,galaxy,kind,seq DESC);
GRANT SELECT, INSERT ON library TO aarvak_chat;
ALTER TABLE library ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS scoped_library ON library;
CREATE POLICY scoped_library ON library TO aarvak_chat
  USING (owner=current_setting('aarvak.owner',true) AND galaxy=current_setting('aarvak.galaxy',true))
  WITH CHECK (owner=current_setting('aarvak.owner',true) AND galaxy=current_setting('aarvak.galaxy',true));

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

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

CREATE TABLE IF NOT EXISTS chat_models (
  owner text NOT NULL,
  galaxy text NOT NULL CHECK (galaxy IN ('personal','helagen','osusala','development')),
  model text NOT NULL,
  digest text NOT NULL,
  PRIMARY KEY(owner,galaxy)
);
GRANT SELECT, INSERT, UPDATE(model,digest) ON chat_models TO aarvak_chat;
ALTER TABLE chat_models ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS scoped_chat_models ON chat_models;
CREATE POLICY scoped_chat_models ON chat_models TO aarvak_chat
  USING (owner=current_setting('aarvak.owner',true) AND galaxy=current_setting('aarvak.galaxy',true))
  WITH CHECK (owner=current_setting('aarvak.owner',true) AND galaxy=current_setting('aarvak.galaxy',true));

CREATE TABLE IF NOT EXISTS foundry_projects (
  owner text NOT NULL,
  galaxy text NOT NULL CHECK (galaxy='development'),
  id text NOT NULL,
  seq bigint GENERATED ALWAYS AS IDENTITY,
  payload bytea NOT NULL,
  PRIMARY KEY(owner,galaxy,id)
);
CREATE INDEX IF NOT EXISTS foundry_projects_order
  ON foundry_projects(owner,galaxy,seq DESC);
GRANT SELECT, INSERT, UPDATE(payload) ON foundry_projects TO aarvak_chat;
ALTER TABLE foundry_projects ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS scoped_foundry_projects ON foundry_projects;
CREATE POLICY scoped_foundry_projects ON foundry_projects TO aarvak_chat
  USING (owner=current_setting('aarvak.owner',true) AND galaxy=current_setting('aarvak.galaxy',true))
  WITH CHECK (owner=current_setting('aarvak.owner',true) AND galaxy=current_setting('aarvak.galaxy',true));

CREATE TABLE IF NOT EXISTS foundry_tasks (
  owner text NOT NULL,
  galaxy text NOT NULL CHECK (galaxy='development'),
  id text NOT NULL,
  project_id text NOT NULL,
  seq bigint GENERATED ALWAYS AS IDENTITY,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  payload bytea NOT NULL,
  PRIMARY KEY(owner,galaxy,id),
  UNIQUE(owner,galaxy,project_id,id)
);
CREATE INDEX IF NOT EXISTS foundry_tasks_project_order
  ON foundry_tasks(owner,galaxy,project_id,seq DESC);
GRANT SELECT, INSERT, UPDATE(payload,updated_at), DELETE ON foundry_tasks TO aarvak_chat;
ALTER TABLE foundry_tasks ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS scoped_foundry_tasks ON foundry_tasks;
CREATE POLICY scoped_foundry_tasks ON foundry_tasks TO aarvak_chat
  USING (owner=current_setting('aarvak.owner',true) AND galaxy=current_setting('aarvak.galaxy',true))
  WITH CHECK (owner=current_setting('aarvak.owner',true) AND galaxy=current_setting('aarvak.galaxy',true));

CREATE TABLE IF NOT EXISTS foundry_task_events (
  owner text NOT NULL,
  galaxy text NOT NULL CHECK (galaxy='development'),
  project_id text NOT NULL,
  task_id text NOT NULL,
  id text NOT NULL,
  seq bigint GENERATED ALWAYS AS IDENTITY,
  created_at timestamptz NOT NULL DEFAULT now(),
  payload bytea NOT NULL,
  PRIMARY KEY(owner,galaxy,project_id,task_id,id),
  FOREIGN KEY(owner,galaxy,project_id,task_id)
    REFERENCES foundry_tasks(owner,galaxy,project_id,id)
);
CREATE INDEX IF NOT EXISTS foundry_task_events_order
  ON foundry_task_events(owner,galaxy,project_id,task_id,seq DESC);
GRANT SELECT, INSERT, DELETE ON foundry_task_events TO aarvak_chat;
ALTER TABLE foundry_task_events ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS scoped_foundry_task_events ON foundry_task_events;
CREATE POLICY scoped_foundry_task_events ON foundry_task_events TO aarvak_chat
  USING (owner=current_setting('aarvak.owner',true) AND galaxy=current_setting('aarvak.galaxy',true))
  WITH CHECK (owner=current_setting('aarvak.owner',true) AND galaxy=current_setting('aarvak.galaxy',true));

CREATE TABLE IF NOT EXISTS foundry_task_checkpoints (
  owner text NOT NULL,
  galaxy text NOT NULL CHECK (galaxy='development'),
  project_id text NOT NULL,
  task_id text NOT NULL,
  id text NOT NULL,
  seq bigint GENERATED ALWAYS AS IDENTITY,
  created_at timestamptz NOT NULL DEFAULT now(),
  payload bytea NOT NULL,
  PRIMARY KEY(owner,galaxy,project_id,task_id,id)
);
CREATE INDEX IF NOT EXISTS foundry_task_checkpoints_order
  ON foundry_task_checkpoints(owner,galaxy,project_id,seq DESC);
GRANT SELECT, INSERT ON foundry_task_checkpoints TO aarvak_chat;
ALTER TABLE foundry_task_checkpoints ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS scoped_foundry_task_checkpoints ON foundry_task_checkpoints;
CREATE POLICY scoped_foundry_task_checkpoints ON foundry_task_checkpoints TO aarvak_chat
  USING (owner=current_setting('aarvak.owner',true) AND galaxy=current_setting('aarvak.galaxy',true))
  WITH CHECK (owner=current_setting('aarvak.owner',true) AND galaxy=current_setting('aarvak.galaxy',true));

CREATE TABLE IF NOT EXISTS foundry_task_runs (
  owner text NOT NULL,
  galaxy text NOT NULL CHECK (galaxy='development'),
  project_id text NOT NULL,
  task_id text NOT NULL,
  updated_at timestamptz NOT NULL DEFAULT now(),
  payload bytea NOT NULL,
  PRIMARY KEY(owner,galaxy,project_id,task_id),
  FOREIGN KEY(owner,galaxy,project_id,task_id)
    REFERENCES foundry_tasks(owner,galaxy,project_id,id) ON DELETE CASCADE
);
GRANT SELECT, INSERT, UPDATE(payload,updated_at) ON foundry_task_runs TO aarvak_chat;
ALTER TABLE foundry_task_runs ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS scoped_foundry_task_runs ON foundry_task_runs;
CREATE POLICY scoped_foundry_task_runs ON foundry_task_runs TO aarvak_chat
  USING (owner=current_setting('aarvak.owner',true) AND galaxy=current_setting('aarvak.galaxy',true))
  WITH CHECK (owner=current_setting('aarvak.owner',true) AND galaxy=current_setting('aarvak.galaxy',true));

CREATE TABLE IF NOT EXISTS foundry_notes (
  owner text NOT NULL,
  galaxy text NOT NULL CHECK (galaxy='development'),
  id text NOT NULL,
  project_id text NOT NULL DEFAULT '00000000000000000000000000000001',
  seq bigint GENERATED ALWAYS AS IDENTITY,
  payload bytea NOT NULL,
  PRIMARY KEY(owner,galaxy,id)
);
ALTER TABLE foundry_notes
  ADD COLUMN IF NOT EXISTS project_id text NOT NULL DEFAULT '00000000000000000000000000000001';
CREATE INDEX IF NOT EXISTS foundry_notes_project_order
  ON foundry_notes(owner,galaxy,project_id,seq DESC);
GRANT SELECT, INSERT ON foundry_notes TO aarvak_chat;
ALTER TABLE foundry_notes ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS scoped_foundry_notes ON foundry_notes;
CREATE POLICY scoped_foundry_notes ON foundry_notes TO aarvak_chat
  USING (owner=current_setting('aarvak.owner',true) AND galaxy=current_setting('aarvak.galaxy',true))
  WITH CHECK (owner=current_setting('aarvak.owner',true) AND galaxy=current_setting('aarvak.galaxy',true));

CREATE TABLE IF NOT EXISTS foundry_repair_attempts (
  owner text NOT NULL,
  galaxy text NOT NULL CHECK (galaxy='development'),
  id text NOT NULL,
  project_id text NOT NULL DEFAULT '00000000000000000000000000000001',
  seq bigint GENERATED ALWAYS AS IDENTITY,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  payload bytea NOT NULL,
  PRIMARY KEY(owner,galaxy,id)
);
ALTER TABLE foundry_repair_attempts
  ADD COLUMN IF NOT EXISTS project_id text NOT NULL DEFAULT '00000000000000000000000000000001';
CREATE INDEX IF NOT EXISTS foundry_repair_attempts_order
  ON foundry_repair_attempts(owner,galaxy,seq DESC);
CREATE INDEX IF NOT EXISTS foundry_repair_attempts_project_order
  ON foundry_repair_attempts(owner,galaxy,project_id,seq DESC);
GRANT SELECT, INSERT, UPDATE(payload,updated_at), DELETE ON foundry_repair_attempts TO aarvak_chat;
ALTER TABLE foundry_repair_attempts ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS scoped_foundry_repair_attempts ON foundry_repair_attempts;
CREATE POLICY scoped_foundry_repair_attempts ON foundry_repair_attempts TO aarvak_chat
  USING (owner=current_setting('aarvak.owner',true) AND galaxy=current_setting('aarvak.galaxy',true))
  WITH CHECK (owner=current_setting('aarvak.owner',true) AND galaxy=current_setting('aarvak.galaxy',true));

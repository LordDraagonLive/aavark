BEGIN;
CREATE EXTENSION vector;
CREATE ROLE fixture_reader LOGIN;
CREATE TABLE galaxy(id int PRIMARY KEY);
CREATE TABLE item(scope int REFERENCES galaxy, id int, label text NOT NULL,
  PRIMARY KEY(scope,id));
CREATE TABLE chunk(scope int, id int, item_id int NOT NULL, embedding vector(2) NOT NULL,
  PRIMARY KEY(scope,id), FOREIGN KEY(scope,item_id) REFERENCES item(scope,id));
CREATE TABLE event(scope int REFERENCES galaxy, key text, payload text NOT NULL, PRIMARY KEY(scope,key));
CREATE TABLE effect(scope int, key text, PRIMARY KEY(scope,key), FOREIGN KEY(scope,key) REFERENCES event);
INSERT INTO galaxy VALUES (1),(2);
INSERT INTO item VALUES (1,11,'shared'),(1,12,'other'),(2,11,'shared'),(2,21,'other');
INSERT INTO chunk VALUES (1,111,11,'[5,0]'),(1,112,11,'[6,0]'),(1,121,12,'[7,0]'),(1,122,12,'[8,0]'),
 (2,211,11,'[0,0]'),(2,212,11,'[1,0]'),(2,221,21,'[2,0]'),(2,222,21,'[3,0]');
GRANT SELECT ON galaxy,item,chunk,event,effect TO fixture_reader;
GRANT INSERT ON chunk,event,effect TO fixture_reader;
CREATE FUNCTION apply_fixture(p_scope int,p_key text,p_payload text) RETURNS text LANGUAGE plpgsql AS $$
BEGIN
  INSERT INTO event VALUES (p_scope,p_key,p_payload) ON CONFLICT DO NOTHING;
  IF FOUND THEN
    INSERT INTO effect VALUES (p_scope,p_key);
    RETURN 'applied';
  END IF;
  IF (SELECT payload FROM event WHERE scope=p_scope AND key=p_key) IS DISTINCT FROM p_payload THEN
    RAISE EXCEPTION USING ERRCODE='22000', MESSAGE='fixture payload conflict';
  END IF;
  RETURN 'replayed';
END;
$$;
COMMIT;

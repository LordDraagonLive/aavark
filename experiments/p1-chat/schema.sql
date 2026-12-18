-- All identities, names, example messages and bounds belong to this fixture only.
CREATE TABLE devices (
    token_hash bytea PRIMARY KEY, device text UNIQUE NOT NULL,
    active boolean NOT NULL DEFAULT true, selected text NOT NULL,
    revision bigint NOT NULL DEFAULT 1
);
CREATE TABLE threads (
    galaxy text PRIMARY KEY, thread text NOT NULL, UNIQUE(galaxy, thread)
);
CREATE TABLE membership (
    device text REFERENCES devices(device), galaxy text REFERENCES threads(galaxy),
    enabled boolean NOT NULL DEFAULT true, generation bigint NOT NULL DEFAULT 1,
    PRIMARY KEY(device, galaxy)
);
CREATE FUNCTION advance_grant() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
  NEW.generation := OLD.generation+1;
  RETURN NEW;
END $$;
CREATE TRIGGER grant_change BEFORE UPDATE OF enabled ON membership
FOR EACH ROW WHEN (OLD.enabled IS DISTINCT FROM NEW.enabled) EXECUTE FUNCTION advance_grant();
CREATE TABLE turns (
    galaxy text, thread text, seq bigint CHECK(seq > 0),
    device text NOT NULL, request_id text NOT NULL, body text NOT NULL,
    PRIMARY KEY(galaxy, thread, seq),
    FOREIGN KEY(galaxy, thread) REFERENCES threads(galaxy, thread),
    FOREIGN KEY(device, galaxy) REFERENCES membership(device, galaxy),
    UNIQUE(galaxy, thread, device, request_id)
);
INSERT INTO threads VALUES ('studio','drafts'),('garden','notes');

-- Serialize a switch against all operations of that device. The membership
-- and thread locks serialize revocation and concurrent per-thread appends.
CREATE FUNCTION chat(auth text, op text, requested text, conversation text,
                     expected bigint, cursor_seq bigint, retry text, message text)
RETURNS jsonb LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog AS $$
DECLARE
    d public.devices%ROWTYPE;
    target text;
    channel text;
    previous public.turns%ROWTYPE;
    ordinal bigint;
    page jsonb;
BEGIN
    SELECT * INTO d FROM public.devices
      WHERE token_hash = sha256(convert_to(auth,'UTF8')) AND active FOR UPDATE;
    IF NOT FOUND THEN RETURN '401'; END IF;
    IF op <> 'open' AND expected IS DISTINCT FROM d.revision THEN RETURN '409'; END IF;
    target := CASE WHEN op='open' THEN d.selected ELSE requested END;
    IF op NOT IN ('open','switch') AND target IS DISTINCT FROM d.selected THEN RETURN '403'; END IF;
    PERFORM 1 FROM public.membership
      WHERE device=d.device AND galaxy=target AND enabled FOR SHARE;
    IF NOT FOUND THEN RETURN '403'; END IF;
    SELECT thread INTO channel FROM public.threads WHERE galaxy=target FOR UPDATE;
    IF NOT FOUND THEN RETURN '403'; END IF;
    IF op IN ('open','switch') THEN
        IF op='switch' THEN
            UPDATE public.devices SET selected=target, revision=revision+1
              WHERE token_hash=d.token_hash AND active RETURNING * INTO d;
        END IF;
        RETURN jsonb_build_object('galaxy',target,'thread',channel,'revision',d.revision,
          'choices',(SELECT jsonb_agg(galaxy ORDER BY galaxy)
                     FROM public.membership WHERE device=d.device AND enabled));
    END IF;
    IF conversation IS DISTINCT FROM channel THEN RETURN '403'; END IF;
    IF op='access' THEN RETURN jsonb_build_object('device',d.device,'generation',
      (SELECT generation FROM public.membership WHERE device=d.device AND galaxy=target)); END IF;
    IF op='page' THEN
        SELECT coalesce(jsonb_agg(t ORDER BY t.seq),'[]') INTO page FROM (
            SELECT seq,body FROM public.turns
            WHERE galaxy=target AND thread=channel AND seq>cursor_seq ORDER BY seq LIMIT 32
        ) t;
        RETURN jsonb_build_object('turns',page);
    END IF;
    IF op <> 'send' OR message IS NULL OR octet_length(message) NOT BETWEEN 1 AND 2048
       OR retry IS NULL OR retry !~ '^[a-zA-Z0-9-]{1,64}$' THEN RETURN '422'; END IF;
    SELECT * INTO previous FROM public.turns
       WHERE galaxy=target AND thread=channel AND device=d.device AND request_id=retry;
    IF FOUND THEN
        IF previous.body IS DISTINCT FROM message THEN RETURN '409'; END IF;
        RETURN jsonb_build_object('seq',previous.seq);
    END IF;
    SELECT coalesce(max(seq),0)+1 INTO ordinal FROM public.turns
       WHERE galaxy=target AND thread=channel;
    INSERT INTO public.turns VALUES (target,channel,ordinal,d.device,retry,message);
    RETURN jsonb_build_object('seq',ordinal);
END $$;
REVOKE ALL ON FUNCTION chat(text,text,text,text,bigint,bigint,text,text) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION chat(text,text,text,text,bigint,bigint,text,text) TO chat_client;

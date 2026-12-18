-- All quantities, lifetimes, model IDs and checks here are disposable fixture inputs.
CREATE TABLE budget (
    scope text PRIMARY KEY, ceiling int NOT NULL, reserved int DEFAULT 0, spent int DEFAULT 0,
    CHECK(reserved >= 0 AND spent >= 0 AND reserved+spent <= ceiling)
);
INSERT INTO budget(scope,ceiling) VALUES ('global',100),('studio',80),('garden',80);
CREATE TABLE jobs (
    galaxy text, thread text, device text, task text, argument text NOT NULL,
    model text NOT NULL, digest text NOT NULL, valid_until timestamptz NOT NULL,
    grant_version bigint NOT NULL,
    state text NOT NULL, events jsonb NOT NULL DEFAULT '[]', receipt jsonb,
    PRIMARY KEY(galaxy,thread,device,task),
    FOREIGN KEY(galaxy,thread) REFERENCES threads(galaxy,thread),
    FOREIGN KEY(device,galaxy) REFERENCES membership(device,galaxy)
);
CREATE TABLE fixture_models (scope text PRIMARY KEY, model text NOT NULL);
INSERT INTO fixture_models VALUES ('global','offline-v1');

CREATE FUNCTION work(auth text, g text, channel text, rev bigint, job_id text, action text,
                     arg text, proof text, since_seq bigint)
RETURNS jsonb LANGUAGE plpgsql SECURITY DEFINER SET search_path=pg_catalog AS $$
DECLARE
    grant_info jsonb;
    actor text;
    j public.jobs%ROWTYPE;
    pin text;
    fingerprint text;
    launch boolean := false;
    entry jsonb;
    charge int := 0;
BEGIN
    grant_info := public.chat(auth,'access',g,channel,rev,0,NULL,NULL);
    actor := grant_info->>'device';
    IF actor IS NULL THEN RETURN grant_info; END IF;
    IF job_id !~ '^[a-zA-Z0-9-]{1,64}$' OR since_seq < 0 THEN RETURN '422'; END IF;
    SELECT * INTO j FROM public.jobs
      WHERE galaxy=g AND thread=channel AND device=actor AND task=job_id FOR UPDATE;
    IF NOT FOUND THEN
        IF action <> 'plan' THEN RETURN '403'; END IF;
        IF arg NOT IN ('sample','alternate') THEN RETURN '422'; END IF;
        SELECT model INTO pin FROM public.fixture_models WHERE scope='global';
        IF pin IS DISTINCT FROM 'offline-v1' THEN RETURN '403'; END IF;
        fingerprint := encode(sha256(convert_to(
            jsonb_build_array(g,channel,actor,job_id,'preview',arg,pin,60,grant_info->'generation')::text,'UTF8')),'hex');
        INSERT INTO public.jobs(galaxy,thread,device,task,argument,model,digest,valid_until,state,grant_version)
        VALUES(g,channel,actor,job_id,arg,pin,fingerprint,clock_timestamp()+interval '5 minutes','pending',
               (grant_info->>'generation')::bigint)
        RETURNING * INTO j;
        entry := jsonb_build_object('type','pending');
    ELSIF j.argument IS DISTINCT FROM arg THEN
        RETURN '409';
    ELSIF action NOT IN ('events','cancel') AND j.grant_version <> (grant_info->>'generation')::bigint THEN
        RETURN '409';
    ELSIF action IN ('approve','dispatch') THEN
        IF j.digest IS DISTINCT FROM proof OR j.valid_until <= clock_timestamp()
            OR j.state <> (CASE WHEN action='approve' THEN 'pending' ELSE 'approved' END)
            THEN RETURN '409'; END IF;
        IF action='approve' THEN
            j.state := 'approved';
        ELSE
            PERFORM 1 FROM public.budget WHERE scope IN ('global',g) ORDER BY scope FOR UPDATE;
            IF (SELECT count(*) FROM public.budget WHERE scope IN ('global',g)
                  AND reserved+spent+60 <= ceiling) <> 2 THEN RETURN '429'; END IF;
            UPDATE public.budget SET reserved=reserved+60 WHERE scope IN ('global',g);
            j.state := 'running';
            launch := true;
        END IF;
        entry := jsonb_build_object('type',j.state);
    ELSIF action IN ('delta1','delta2') THEN
        IF j.state <> 'running' OR jsonb_array_length(j.events) <>
           (CASE WHEN action='delta1' THEN 3 ELSE 4 END) THEN RETURN '409'; END IF;
        entry := jsonb_build_object('type','text_delta','text',
            CASE WHEN action='delta1' THEN 'Local ' ELSE 'reply.' END);
    ELSIF action IN ('cancel','complete','failed') THEN
        IF j.state NOT IN ('pending','approved','running')
            OR (action <> 'cancel' AND j.state <> 'running') THEN RETURN '409'; END IF;
        IF j.state='running' THEN
            IF action='complete' THEN charge := 10; END IF;
            PERFORM 1 FROM public.budget WHERE scope IN ('global',g) ORDER BY scope FOR UPDATE;
            UPDATE public.budget SET reserved=reserved-60,spent=spent+charge WHERE scope IN ('global',g);
        END IF;
        j.state := CASE action WHEN 'cancel' THEN 'cancelled' WHEN 'complete' THEN 'succeeded' ELSE 'failed' END;
        j.receipt := jsonb_build_object('execution',j.state,'model',j.model,'units',charge,
           'verification', CASE WHEN j.state='succeeded' AND
             (SELECT string_agg(e->>'text','' ORDER BY n) FROM jsonb_array_elements(j.events)
              WITH ORDINALITY AS delta(e,n) WHERE e->>'type'='text_delta')='Local reply.'
             THEN 'verified' ELSE 'unverified' END);
        entry := jsonb_build_object('type',j.state);
    ELSIF action NOT IN ('plan','events') THEN RETURN '422';
    END IF;
    IF entry IS NOT NULL THEN
        j.events := j.events || jsonb_build_array(entry || jsonb_build_object(
            'v',1,'task_id',job_id,'seq',jsonb_array_length(j.events)+1));
        UPDATE public.jobs SET events=j.events, state=j.state,receipt=j.receipt
          WHERE galaxy=g AND thread=channel AND device=actor AND task=job_id;
    END IF;
    RETURN jsonb_build_object('state',j.state,'digest',j.digest,'model',j.model,
       'launch',launch,'receipt',j.receipt,'events',
       (SELECT coalesce(jsonb_agg(e ORDER BY n),'[]')
        FROM jsonb_array_elements(j.events) WITH ORDINALITY AS delta(e,n) WHERE n>since_seq));
END $$;
REVOKE ALL ON FUNCTION work(text,text,text,bigint,text,text,text,text,bigint) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION work(text,text,text,bigint,text,text,text,text,bigint) TO chat_client;

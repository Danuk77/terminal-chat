CREATE SEQUENCE message_id_seq;

ALTER TABLE messages DROP CONSTRAINT messages_pkey;

ALTER TABLE messages ADD COLUMN message_id_new INTEGER;

UPDATE messages SET message_id_new = nextval('message_id_seq');

ALTER TABLE messages DROP COLUMN message_id;

ALTER TABLE messages RENAME COLUMN message_id_new TO message_id;

ALTER TABLE messages 
  ALTER COLUMN message_id SET DEFAULT nextval('message_id_seq'),
  ALTER COLUMN message_id SET NOT NULL,
  ADD PRIMARY KEY (message_id);

ALTER SEQUENCE message_id_seq OWNED BY messages.message_id;

CREATE TABLE telegraph_bots (
 id BIGSERIAL PRIMARY KEY,
 token VARCHAR(255) NOT NULL UNIQUE,
 name VARCHAR(255),
 created_at TIMESTAMP(0),
 updated_at TIMESTAMP(0)
);
CREATE TABLE telegraph_chats (
 id BIGSERIAL PRIMARY KEY,
 chat_id VARCHAR(255) NOT NULL,
 name VARCHAR(255) NOT NULL,
 type VARCHAR(255),
 from_user JSONB,
 telegraph_bot_id BIGINT NOT NULL REFERENCES telegraph_bots(id) ON DELETE CASCADE,
 created_at TIMESTAMP(0),
 updated_at TIMESTAMP(0),
 UNIQUE(chat_id, telegraph_bot_id)
);
CREATE TABLE users (
 id UUID PRIMARY KEY,
 telegraph_chat_id BIGINT REFERENCES telegraph_chats(id) ON DELETE CASCADE
);
CREATE TABLE jobs (
 id BIGSERIAL PRIMARY KEY,
 queue VARCHAR(255) NOT NULL,
 payload TEXT NOT NULL,
 attempts INTEGER NOT NULL DEFAULT 0,
 reserved_at TIMESTAMP,
 available_at TIMESTAMP NOT NULL,
 created_at TIMESTAMP NOT NULL
);
CREATE TABLE failed_jobs (
 id BIGSERIAL PRIMARY KEY,
 job_id VARCHAR(36) NOT NULL UNIQUE,
 connection VARCHAR(255) NOT NULL,
 queue VARCHAR(255) NOT NULL,
 payload TEXT NOT NULL,
 error TEXT NOT NULL,
 failed_at TIMESTAMP NOT NULL
);

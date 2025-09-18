create table config (
    key string not null primary key,
    value string not null
);

create table user (
    id string not null primary key,
    key string not null,
    name string not null,
    role string not null,
    created_at datetime not null,
    visited_at datetime,
    deleted_at datetime
);

create unique index user_key on user (key);
create unique index user_name on user (name);

create table bot (
    id string not null primary key,
    name string,
    hash string not null,
    owner string not null,
    created_at datetime not null,
    deleted_at datetime,
    foreign key (owner) references user (id)
);

create index bot_owner on bot (owner);
create unique index bot_hash_owner on bot (hash, owner);

create table match (
    id string not null primary key,
    mode string not null,
    theme string not null,
    seed string not null,
    started_at datetime not null,
    finished_at datetime
);

create table match_queue (
    id string not null primary key,
    match_mode string not null,
    match_theme string not null,
    bot_id string not null,
    bot_src string not null,
    foreign key (bot_id) references bot (id)
);

create unique index match_queue_entry on match_queue (match_mode, match_theme, bot_id);

create table match_score (
    id string not null primary key,
    match_id string not null,
    bot_id string not null,
    score int not null,
    foreign key (match_id) references match (id),
    foreign key (bot_id) references bot (id)
);

create unique index match_score_entry on match_score (match_id, bot_id);

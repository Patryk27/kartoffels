create table config (
    key string not null primary key,
    value string not null
);

create table user (
    id string not null primary key,
    key string,
    name string not null,
    role string not null,
    created_at datetime not null,
    visited_at datetime,
    deleted_at datetime
);

insert into user (
    id,
    name,
    role,
    created_at
) values (
    '0000-0000-0000-0001',
    'system',
    'player',
    '2000-01-01T12:00:00Z[UTC]'
);

create unique index user_key
                 on user (key);

create unique index user_name
                 on user (name);

create table bot (
    id string not null primary key,
    name string not null,
    hash string not null,
    owner integer not null,
    created_at datetime not null,
    deleted_at datetime,
    foreign key (owner) references user (id)
);

create index bot_owner
          on bot (owner);

create table match (
    id string not null primary key,
    mode string not null,
    theme string not null,
    seed integer not null,
    started_at datetime not null,
    finished_at datetime
);

create unique index match_active
                 on match (mode, theme)
              where finished_at is null;

create table match_bot (
    id integer not null primary key autoincrement,
    match_id string not null,
    bot_id string not null,
    bot_src blob,
    bot_score integer not null,
    foreign key (match_id) references bot (id),
    foreign key (bot_id) references bot (id)
);

create unique index match_bot_entry
                 on match_bot (match_id, bot_id);

create table match_queue (
    id integer not null primary key autoincrement,
    match_mode string not null,
    match_theme string not null,
    bot_id string not null,
    bot_src blob not null,
    uploaded_at datetime,
    foreign key (bot_id) references bot (id)
);

create unique index match_queue_entry
                 on match_queue (match_mode, match_theme, bot_id);

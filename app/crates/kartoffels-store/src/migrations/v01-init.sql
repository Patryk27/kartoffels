create table config (
    key string not null primary key,
    value string not null
);

create table user (
    id string not null primary key,
    key string not null,
    name string not null,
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

create table tournament (
    id string not null primary key,
    kind string not null,
    started_at datetime not null,
    finished_at datetime
);

create table tournament_score (
    id string not null primary key,
    tour_id string not null,
    bot_id string not null,
    score int not null,
    foreign key (tour_id) references tournament (id),
    foreign key (bot_id) references bot (id)
);

create unique index tournament_score_entry on tournament_score (tour_id, bot_id);

create table tournament_queue (
    id string not null primary key,
    tour_id string not null,
    bot_id string not null,
    bot_src string not null,
    foreign key (tour_id) references tournament (id),
    foreign key (bot_id) references bot (id)
);

create unique index tournament_queue_entry on tournament_queue (tour_id, bot_id);

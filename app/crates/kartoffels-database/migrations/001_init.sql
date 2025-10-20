create table config (
    key string not null primary key,
    value string not null
);

create table user (
    id string not null primary key,
    key string,
    name string not null,
    created_at datetime not null,
    visited_at datetime,
    deleted_at datetime
);

create unique index user_key
                 on user (key);

create unique index user_name
                 on user (name);

create table bot (
    id string not null primary key,
    name string not null,
    hash string not null,
    owner int not null,
    created_at datetime not null,

    foreign key (owner) references user (id)
);

create unique index bot_name
                 on bot (name);

create table challenge_score (
    chl_id string not null,
    bot_id string not null,
    metric string not null,
    score integer not null,
    created_at datetime not null,

    foreign key (bot_id) references bot (id)
);

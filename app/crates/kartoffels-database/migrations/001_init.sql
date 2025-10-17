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

create table challenge_score (
    game_rev string not null,
    chl_id string not null,
    chl_seed string not null,
    bot_hash string not null,
    user_id int not null,
    created_at datetime not null,

    foreign key (user_id) references user (id)
);

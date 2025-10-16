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
    owner integer,
    created_at datetime not null,
    deleted_at datetime,
    foreign key (owner) references user (id)
);

create index bot_owner
          on bot (owner);

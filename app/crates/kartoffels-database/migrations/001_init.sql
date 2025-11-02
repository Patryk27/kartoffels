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
    user_id string not null,
    created_at datetime not null,

    foreign key (user_id) references user (id)
);

create unique index bot_name
                 on bot (user_id, name);

create index bot_user
          on bot (user_id);

create table challenge (
    id string not null primary key,
    scores int not null
);

create table challenge_score (
    chl_id string not null,
    bot_id string not null,
    user_id string not null,
    time integer not null,
    time_rank integer,
    size integer not null,
    size_rank integer,
    created_at datetime not null,

    foreign key (chl_id) references challenge (id),
    foreign key (bot_id) references bot (id),
    foreign key (user_id) references user (id)
);

create unique index challenge_score_entry
                 on challenge_score (chl_id, bot_id);

create index challenge_score_time
          on challenge_score (chl_id, time);

create index challenge_score_time_ranked
          on challenge_score (chl_id, time)
       where challenge_score.time_rank is not null;

create index challenge_score_time_rank
          on challenge_score (chl_id, time_rank);

create index challenge_score_size
          on challenge_score (chl_id, size);

create index challenge_score_size_ranked
          on challenge_score (chl_id, size)
       where challenge_score.size_rank is not null;

create index challenge_score_size_rank
          on challenge_score (chl_id, size_rank);

create index challenge_score_user
          on challenge_score (chl_id, user_id);

use super::*;

#[tokio::test]
async fn pause_and_resume() {
    let world = kartoffels_world::create(config());

    for _ in 0..16 {
        world.create_bot(CreateBot::new(&*ROBERTO)).await.unwrap();
    }

    world.tick(32_000).await.unwrap();

    let snap1 = world.snapshot().await;

    world.tick(32_000).await.unwrap();

    let snap2 = world.snapshot().await;

    world.pause().await.unwrap();
    world.tick(32_000).await.unwrap();

    let snap3 = world.snapshot().await;

    world.resume().await.unwrap();
    world.tick(32_000).await.unwrap();

    let snap4 = world.snapshot().await;

    // ---

    assert_ne!(snap1.map, snap2.map);
    assert_ne!(snap1.bots, snap2.bots);

    assert_eq!(snap2.map, snap3.map);
    assert_eq!(snap2.bots, snap3.bots);

    assert_ne!(snap3.map, snap4.map);
    assert_ne!(snap3.bots, snap4.bots);
}

#[tokio::test]
async fn kill_bot() {
    let world = kartoffels_world::create(config());

    let bot1 = world.create_bot(CreateBot::new(&*DUMMY)).await.unwrap();

    let bot2 = world
        .create_bot(CreateBot::new(&*DUMMY).oneshot())
        .await
        .unwrap();

    let bot3 = world.create_bot(CreateBot::new(&*DUMMY)).await.unwrap();

    // ---

    world.kill_bot(bot1, "some reason").await.unwrap();
    world.kill_bot(bot2, "some reason").await.unwrap();
    world.kill_bot(bot3, "some reason").await.unwrap();

    world.tick(1).await.unwrap();

    // ---

    let snap = world.snapshot().await;

    assert!(snap.bots.get(bot1).is_some());
    assert!(snap.bots.get(bot2).is_none());
    assert!(snap.bots.get(bot3).is_some());
}

#[tokio::test]
async fn delete_bot() {
    let world = kartoffels_world::create(config());

    let bot1 = world.create_bot(CreateBot::new(&*DUMMY)).await.unwrap();
    let bot2 = world.create_bot(CreateBot::new(&*DUMMY)).await.unwrap();
    let bot3 = world.create_bot(CreateBot::new(&*DUMMY)).await.unwrap();

    // ---

    world.tick(1).await.unwrap();

    let snap1 = world.snapshot().await;

    world.delete_bot(bot2).await.unwrap();
    world.tick(1).await.unwrap();

    let snap2 = world.snapshot().await;

    // ---

    assert!(snap1.bots.get(bot1).is_some());
    assert!(snap1.bots.get(bot2).is_some());
    assert!(snap1.bots.get(bot3).is_some());

    assert!(snap2.bots.get(bot1).is_some());
    assert!(snap2.bots.get(bot2).is_none());
    assert!(snap2.bots.get(bot3).is_some());
}

#[tokio::test]
async fn set_map() {
    let world = kartoffels_world::create(config());

    assert_eq!(uvec2(0, 0), world.snapshot().await.map.size());
    assert_eq!(uvec2(0, 0), world.snapshot().await.tiles.size());

    // ---

    world.set_map(Map::new(uvec2(11, 22))).await.unwrap();
    world.tick(1).await.unwrap();

    assert_eq!(uvec2(11, 22), world.snapshot().await.map.size());
    assert_eq!(uvec2(11, 22), world.snapshot().await.tiles.size());

    // ---

    world.set_map(Map::new(uvec2(22, 11))).await.unwrap();
    world.tick(1).await.unwrap();

    assert_eq!(uvec2(22, 11), world.snapshot().await.map.size());
    assert_eq!(uvec2(22, 11), world.snapshot().await.tiles.size());
}

#[tokio::test]
async fn set_spawn() {
    let world = kartoffels_world::create(config());

    // First bot gets born at a random place
    world.create_bot(CreateBot::new(&*DUMMY)).await.unwrap();

    // Second bot gets born at (10,9)
    world
        .create_bot(CreateBot::new(&*DUMMY).with_pos(ivec2(10, 9)))
        .await
        .unwrap();

    // Third bot gets born at (15,19)
    world.set_spawn(ivec2(15, 19), AbsDir::W).await.unwrap();
    world.create_bot(CreateBot::new(&*DUMMY)).await.unwrap();

    // Fourth bot gets born at (16,1), since specifying a bot position
    // overrides the default spawn configuration
    world
        .create_bot(CreateBot::new(&*DUMMY).with_pos(ivec2(16, 1)))
        .await
        .unwrap();

    // ---

    let err = world
        .create_bot(CreateBot::new(&*DUMMY).with_pos(ivec2(16, 1)))
        .await
        .unwrap_err();

    assert_eq!("bot's spawn point is taken", err.to_string());

    // ---

    let actual: Vec<_> = world
        .snapshot()
        .await
        .bots
        .iter_by_birth()
        .map(|bot| bot.pos)
        .collect();

    let expected =
        vec![ivec2(13, 11), ivec2(10, 9), ivec2(15, 19), ivec2(16, 1)];

    assert_eq!(expected, actual);
}

#[tokio::test]
async fn with_auto_respawn() {
    let world = kartoffels_world::create(Config {
        policy: Policy {
            auto_respawn: true,
            ..config().policy
        },
        ..config()
    });

    let bot = world.create_bot(CreateBot::new(&*DUMMY)).await.unwrap();

    world.kill_bot(bot, "oopsie").await.unwrap();
    world.tick(1).await.unwrap();

    let snapshot = world.snapshot().await;

    assert!(snapshot.bots.get(bot).is_some());

    let expected = vec![
        "reincarnated",
        "awaiting reincarnation",
        "oopsie",
        "born",
        "uploaded",
    ];

    let actual: Vec<_> = snapshot
        .bots
        .get(bot)
        .unwrap()
        .events
        .iter()
        .map(|event| event.msg.clone())
        .collect();

    assert_eq!(expected, actual);
}

#[tokio::test]
async fn without_auto_respawn() {
    let world = kartoffels_world::create(Config {
        policy: Policy {
            auto_respawn: false,
            ..config().policy
        },
        ..config()
    });

    let bot = world.create_bot(CreateBot::new(&*DUMMY)).await.unwrap();

    world.kill_bot(bot, "oopsie").await.unwrap();
    world.tick(1).await.unwrap();

    let snapshot = world.snapshot().await;

    assert!(snapshot.bots.get(bot).is_none());
}

#[tokio::test]
async fn err_too_many_bots() {
    let world = kartoffels_world::create(Config {
        policy: Policy {
            allow_breakpoints: false,
            auto_respawn: true,
        },
        ..config()
    });

    for _ in 0..254 {
        world.create_bot(CreateBot::new(&*DUMMY)).await.unwrap();
    }

    let err = world
        .create_bot(CreateBot::new(&*DUMMY))
        .await
        .unwrap_err()
        .to_string();

    assert_eq!("too many bots", err);
}

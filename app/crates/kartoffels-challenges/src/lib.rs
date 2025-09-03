use anyhow::Result;
use kartoffels_iface::Frame;
use kartoffels_store::{Session, Store};

pub async fn run(
    _store: &Store,
    _sess: &Session,
    _frame: &mut Frame,
) -> Result<()> {
    todo!();
}

// mod acyclic_maze;
// mod diamond_heist;
// mod personal_roomba;

// use crate::views::game::{Config, GameCtrl};
// use anyhow::Result;
// use futures_util::future::BoxFuture;
// use kartoffels_store::Store;
// use termwiz::input::KeyCode;

// use self::ctrls::*;
// use crate::views::game;
// use crate::{BgMap, Fade, Frame, Ui, UiWidget};
// use anyhow::Result;
// use kartoffels_store::{Session, Store};
// use ratatui::widgets::{Paragraph, Wrap};
// use termwiz::input::KeyCode;
// use tracing::info;

// const CONFIG: Config = Config {
//     enabled: true,
//     hero_mode: true,
//     sync_pause: true,

//     can_delete_bots: true,
//     can_join_bots: false,
//     can_kill_bots: false,
//     can_overclock: true,
//     can_pause: true,
//     can_spawn_bots: false,
//     can_upload_bots: true,
// };

// #[derive(Debug)]
// pub struct Challenge {
//     pub name: &'static str,
//     pub desc: &'static str,
//     pub key: KeyCode,
//     pub run: fn(&Store, GameCtrl) -> BoxFuture<Result<()>>,
// }

// pub static CHALLENGES: &[&Challenge] = &[
//     &acyclic_maze::CHALLENGE,
//     &diamond_heist::CHALLENGE,
//     &personal_roomba::CHALLENGE,
// ];

// pub async fn run(
//     store: &Store,
//     sess: &Session,
//     frame: &mut Frame,
//     bg: &BgMap,
// ) -> Result<()> {
//     let mut fade_in = false;

//     loop {
//         debug!("run()");

//         match main(store, frame, bg, fade_in).await? {
//             Event::Play(challenge) => {
//                 game::run(store, sess, frame, |game| {
//                     (challenge.run)(store, game)
//                 })
//                 .await?;

//                 fade_in = true;
//             }

//             Event::GoBack => {
//                 return Ok(());
//             }
//         }
//     }
// }

// async fn main(
//     store: &Store,
//     frame: &mut Frame,
//     bg: &BgMap,
//     fade_in: bool,
// ) -> Result<Event> {
//     let mut fade = Fade::new(store, fade_in);
//     let mut view = View;

//     loop {
//         let event = frame
//             .render(|ui| {
//                 bg.render(ui);
//                 view.render(ui);
//                 fade.render(ui);
//             })
//             .await?;

//         if let Some(event @ Event::Play(_)) = event {
//             fade.out(event);
//             continue;
//         }

//         if let Some(event) = fade.poll().or(event) {
//             return Ok(event);
//         }
//     }
// }

// #[derive(Debug)]
// struct View;

// impl View {
//     fn render(&mut self, ui: &mut Ui<Event>) {
//         let width = self.width();
//         let height = self.height(width);

//         ui.imodal(width, height, "challenges", |ui| {
//             for chl in CHALLENGES {
//                 ui.btn(chl.name, chl.key, |btn| {
//                     btn.help(chl.desc).throwing(Event::Play(chl))
//                 });

//                 ui.space(1);
//             }

//             ui.btn("exit", KeyCode::Escape, |btn| btn.throwing(Event::GoBack));
//         });
//     }

//     fn width(&self) -> u16 {
//         CHALLENGES.iter().map(|chl| chl.desc.len()).max().unwrap() as u16 + 4
//     }

//     fn height(&self, width: u16) -> u16 {
//         let mut height = 2;

//         for (idx, chl) in CHALLENGES.iter().enumerate() {
//             if idx > 0 {
//                 height += 1;
//             }

//             height += Paragraph::new(chl.desc)
//                 .wrap(Wrap::default())
//                 .line_count(width - 4);

//             height += 1;
//         }

//         height as u16
//     }
// }

// #[derive(Debug)]
// enum Event {
//     Play(&'static Challenge),
//     GoBack,
// }

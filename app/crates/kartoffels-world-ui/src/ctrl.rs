use super::{Modal, View};
use crate::{HelpMsgRef, ViewConfig};
use anyhow::{Result, anyhow};
use kartoffels_cpu::Firmware;
use kartoffels_ui::{Frame, Msg, Ui, theme};
use kartoffels_worlds::World;
use std::time::Instant;
use tokio::sync::{mpsc, oneshot};
use tokio::time;
use tracing::info;

#[derive(Debug)]
pub struct ViewCtrl {
    tx: ViewTx,
}

impl ViewCtrl {
    const ERR: &str = "board has crashed";

    pub(super) fn new() -> (Self, ViewRx) {
        let (tx, rx) = mpsc::channel(4);
        let this = Self { tx };

        (this, rx)
    }

    fn clone(&self) -> Self {
        Self {
            tx: self.tx.clone(),
        }
    }

    pub async fn visit(&self, world: &World) -> Result<()> {
        self.send(ViewMsg::Visit(world.clone())).await?;

        Ok(())
    }

    pub async fn pause(&self) -> Result<()> {
        self.send(ViewMsg::Pause).await?;

        Ok(())
    }

    pub async fn resume(&self) -> Result<()> {
        self.send(ViewMsg::Resume).await?;

        Ok(())
    }

    pub async fn set_config(&self, config: ViewConfig) -> Result<()> {
        self.send(ViewMsg::SetConfig(config)).await?;

        Ok(())
    }

    pub async fn open_modal<T>(
        &self,
        mut modal: impl FnMut(&mut Ui<T>) + Send + 'static,
    ) -> Result<T>
    where
        T: Send + 'static,
    {
        let (tx, rx) = oneshot::channel();
        let mut tx = Some(tx);

        let modal = move |ui: &mut Ui<()>| {
            let event = ui.catching(|ui| {
                modal(ui);
            });

            if let Some(event) = event
                && let Some(tx) = tx.take()
            {
                _ = tx.send(event);
            }
        };

        self.send(ViewMsg::SetModal(Some(Box::new(modal)))).await?;

        let result = rx.await?;

        time::sleep(theme::FRAME_TIME).await;

        Ok(result)
    }

    pub async fn close_modal(&self) -> Result<()> {
        self.send(ViewMsg::SetModal(None)).await?;

        Ok(())
    }

    /// Shows a message.
    ///
    /// See: [`Self::msg_ex()`].
    pub async fn msg<T>(&self, msg: &'static Msg<T>) -> Result<T>
    where
        T: Clone + Send + Sync + 'static,
    {
        self.msg_ex(msg).await?.close().await
    }

    /// Shows a message.
    ///
    /// As compared to [`Self::msg()`], this function doesn't close the message,
    /// so it comes handy for all those messages like "do you want to go back?"
    /// that mustn't auto-disappear when user answers them.
    ///
    /// (as in: if those messages disappeared, it wouldn't look nicely paired
    /// with the fade-out transition.)
    ///
    /// See: [`Self::msg()`].
    pub async fn msg_ex<T>(&self, msg: &'static Msg<T>) -> Result<MsgAnswer<T>>
    where
        T: Clone + Send + Sync + 'static,
    {
        let result = self
            .open_modal(move |ui| {
                ui.add(msg);
            })
            .await?;

        Ok(MsgAnswer {
            view: self.clone(),
            answer: result,
        })
    }

    pub async fn set_help(&self, help: Option<HelpMsgRef>) -> Result<()> {
        self.send(ViewMsg::SetHelp(help)).await?;

        Ok(())
    }

    pub async fn set_label(&self, label: Option<String>) -> Result<()> {
        self.send(ViewMsg::SetLabel(label)).await?;

        Ok(())
    }

    pub async fn copy(&self, payload: impl Into<String>) -> Result<()> {
        self.send(ViewMsg::Copy(payload.into())).await?;

        Ok(())
    }

    pub async fn ticks(&self) -> Result<u64> {
        let (tx, rx) = oneshot::channel();

        self.send(ViewMsg::GetTicks(tx)).await?;

        rx.await.map_err(|_| anyhow!("{}", Self::ERR))
    }

    pub async fn firmware(&self) -> Result<Option<Firmware>> {
        let (tx, rx) = oneshot::channel();

        self.send(ViewMsg::GetFirmware(tx)).await?;

        rx.await.map_err(|_| anyhow!("{}", Self::ERR))
    }

    pub async fn wait_for_restart(&self) -> Result<()> {
        let (tx, rx) = oneshot::channel();

        self.send(ViewMsg::WaitForRestart(tx)).await?;

        rx.await.map_err(|_| anyhow!("{}", Self::ERR))
    }

    /// Waits for the user interface to catch up with given version of the
    /// world.
    ///
    /// This comes handy for tests so that our assertions are more reliable.
    pub async fn sync(&self, version: u64) -> Result<()> {
        loop {
            if self.ticks().await? >= version {
                return Ok(());
            }
        }
    }

    async fn send(&self, event: ViewMsg) -> Result<()> {
        self.tx
            .send(event)
            .await
            .map_err(|_| anyhow!("{}", Self::ERR))?;

        Ok(())
    }
}

pub(super) type ViewTx = mpsc::Sender<ViewMsg>;
pub(super) type ViewRx = mpsc::Receiver<ViewMsg>;

#[allow(clippy::type_complexity)]
pub(super) enum ViewMsg {
    Visit(World),
    Pause,
    Resume,
    SetConfig(ViewConfig),
    SetModal(Option<Box<dyn FnMut(&mut Ui<()>) + Send>>),
    SetHelp(Option<HelpMsgRef>),
    SetLabel(Option<String>),
    Copy(String),
    GetTicks(oneshot::Sender<u64>),
    GetFirmware(oneshot::Sender<Option<Firmware>>),
    WaitForRestart(oneshot::Sender<()>),
}

impl ViewMsg {
    pub(super) async fn handle(
        self,
        view: &mut View,
        frame: &mut Frame,
    ) -> Result<()> {
        match self {
            Self::Visit(handle) => {
                info!(id=?handle.id(), "visiting");

                let mut snapshots = handle.snapshots();

                // TODO
                // view.events = handle.listen().await.ok();
                view.snapshot = snapshots.next().await?;
                view.snapshots = Some(snapshots);
                view.world = Some(handle);
                view.bot = None;

                view.camera.look_at(view.snapshot.tiles.center());
            }

            Self::Pause => {
                view.pause().await?;
            }

            Self::Resume => {
                view.resume().await?;
            }

            Self::SetConfig(config) => {
                view.config = config;
            }

            Self::SetModal(modal) => {
                view.modal = modal.map(Modal::Custom).map(Box::new);
            }

            Self::SetHelp(help) => {
                view.help = help;
            }

            Self::SetLabel(label) => {
                view.label = label.map(|status| (status, Instant::now()));
            }

            Self::Copy(payload) => {
                frame.copy(payload).await?;
            }

            Self::GetTicks(tx) => {
                _ = tx.send(view.snapshot.ticks);
            }

            Self::GetFirmware(tx) => {
                _ = tx.send(view.firmware.clone());
            }

            Self::WaitForRestart(tx) => {
                view.config.can_join_bots = false;
                view.config.can_kill_bots = false;
                view.config.can_spawn_bots = false;
                view.config.can_upload_bots = false;
                view.restart = Some(tx);
            }
        }

        Ok(())
    }
}

#[derive(Debug)]
pub struct MsgAnswer<T> {
    view: ViewCtrl,
    answer: T,
}

impl<T> MsgAnswer<T> {
    pub fn answer(&self) -> &T {
        &self.answer
    }

    pub async fn close(self) -> Result<T> {
        self.view.close_modal().await?;

        Ok(self.answer)
    }
}

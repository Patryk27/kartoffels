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

// mod ctrl;
// mod end;

// pub async fn run(
//     _store: &Store,
//     _sess: &Session,
//     _frame: &mut Frame,
// ) -> Result<()> {
// let finished =
//     game::run(store, sess, frame, |ctrl| ctrl::run(store, ctrl)).await?;

// if finished.unwrap_or(false) {
//     end::run(store, frame).await?;
// }

// Ok(())
// }

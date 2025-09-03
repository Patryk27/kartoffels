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

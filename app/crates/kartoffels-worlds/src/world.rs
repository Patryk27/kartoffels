mod id;

pub use self::id::*;
use derivative::Derivative;
use kartoffels_world::prelude as w;
use std::ops::Deref;
use std::sync::Arc;

#[derive(Clone, Derivative)]
#[derivative(Debug)]
pub struct World {
    id: Option<WorldId>,
    entry: w::World,

    #[allow(clippy::type_complexity)]
    #[derivative(Debug = "ignore")]
    on_drop: Option<Arc<Box<dyn FnOnce(WorldId) + Send + Sync>>>,
}

impl World {
    pub fn new(id: Option<WorldId>, entry: w::World) -> Self {
        Self {
            id,
            entry,
            on_drop: None,
        }
    }

    pub fn id(&self) -> Option<WorldId> {
        self.id
    }

    pub(crate) fn on_drop(
        mut self,
        f: impl FnOnce(WorldId) + Send + Sync + 'static,
    ) -> Self {
        // See the destructor
        assert!(self.id.is_some());

        self.on_drop = Some(Arc::new(Box::new(f)));
        self
    }
}

impl Deref for World {
    type Target = w::World;

    fn deref(&self) -> &Self::Target {
        &self.entry
    }
}

impl Drop for World {
    fn drop(&mut self) {
        if let Some(f) = self.on_drop.take()
            && let Some(f) = Arc::into_inner(f)
        {
            f(self.id.unwrap());
        }
    }
}

use crate::{Clock, Controller, Map, Policy};
use derivative::Derivative;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

pub const EVENT_STREAM_CAPACITY: usize = 128;
pub const MSG_STREAM_CAPACITY: usize = 128;

#[derive(Default, Derivative)]
#[derivative(Debug)]
pub struct Config {
    pub clock: Clock,

    #[derivative(Debug = "ignore")]
    pub ctrl: Option<Box<dyn Controller>>,

    pub events: bool,
    pub map: Map,
    pub policy: Policy,
    pub seed: Option<<ChaCha8Rng as SeedableRng>::Seed>,
}

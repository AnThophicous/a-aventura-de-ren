use std::hash::{BuildHasher, Hash, Hasher, RandomState};
use std::time::{SystemTime, UNIX_EPOCH};
use std::{process, thread};

use crate::application::ports::SeedSource;
use crate::domain::seed::Seed;

pub struct SystemEntropy;

impl SeedSource for SystemEntropy {
    fn fresh_seed(&self) -> Seed {
        let mut hasher = RandomState::new().build_hasher();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        now.as_nanos().hash(&mut hasher);
        process::id().hash(&mut hasher);
        thread::current().id().hash(&mut hasher);
        let stack_marker = 0_u8;
        (&raw const stack_marker).addr().hash(&mut hasher);
        Seed::new(hasher.finish())
    }
}

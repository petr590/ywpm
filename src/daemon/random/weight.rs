use std::{num::NonZeroU64, ops::Deref};

use serde::{Deserialize, Serialize};

/// Вес для выбора обоя. Может быть отрицательным, нулём и положительным.
#[derive(Debug, Eq, PartialEq, Clone, Copy, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct Weight {
    value: i32,
}

impl Deref for Weight {
    type Target = i32;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl Weight {
    pub const fn new(value: i32) -> Self {
        Self { value }
    }

    pub const fn get(&self) -> i32 {
        self.value
    }

    pub const fn is_positive(&self) -> bool {
        self.value > 0
    }

    pub const fn try_to_nzu64(&self) -> Option<NonZeroU64> {
        if self.value > 0 {
            NonZeroU64::new(self.value as u64)
        } else {
            None
        }
    }

    pub const fn increment(&mut self) {
        self.value += 1
    }
}

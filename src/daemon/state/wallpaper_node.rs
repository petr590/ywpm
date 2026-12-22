use std::{
    num::NonZeroU16,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::{daemon::{TimePeriod, display_mode::DisplayMode}, nzu16};

/// WallpaperNode - узел, который может представлять как файл, так и папку.
#[derive(Clone, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct WallpaperNode {
    path: PathBuf,

    #[serde(default, skip_serializing_if = "DisplayMode::is_default", with = "crate::util::serde_str_adapter")]
    pub(crate) mode: DisplayMode,

    #[serde(default = "default_recursive_level", skip_serializing_if = "is_default_recursive_level")]
    pub(crate) recursive_level: NonZeroU16,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) period: Option<TimePeriod>,
}

const fn default_recursive_level() -> NonZeroU16 {
    nzu16!(1)
}

const fn is_default_recursive_level(recursive_level: &NonZeroU16) -> bool {
    recursive_level.get() == default_recursive_level().get()
}

impl WallpaperNode {
    pub(crate) fn new(path: impl Into<PathBuf>, mode: DisplayMode, recursive_level: NonZeroU16, period: Option<TimePeriod>) -> Self {
        Self { path: path.into(), mode, recursive_level, period }
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }
}

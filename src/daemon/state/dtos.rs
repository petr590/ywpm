use std::{borrow::Cow, collections::HashMap, path::PathBuf};

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

use crate::daemon::TimePeriod;

use super::{SharedWallpaperNode, WallpaperTable};

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct WallpaperGroupDto {
    pub nodes: Vec<PathBuf>,
    pub period: Option<TimePeriod>,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct StateDto<'a> {
    pub current_wallpaper_path:     Option<PathBuf>,
    pub last_wallpaper_change_time: Option<NaiveDateTime>,

    pub nodes:      Vec<SharedWallpaperNode>,
    pub groups:     HashMap<String, WallpaperGroupDto>,
    pub wallpapers: Cow<'a, WallpaperTable>,
}

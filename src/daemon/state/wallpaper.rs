use std::{
    fs,
    hash::{Hash, Hasher},
    os::unix::fs::MetadataExt,
    path::Path,
    rc::Rc,
};

use serde::{Deserialize, Serialize};

use crate::daemon::{display_mode::DisplayMode, media_info::{MediaInfo, MediaType, Resolution}, random::Weight};
use super::NodeTable;

#[derive(Debug, Eq, Clone, Serialize, Deserialize)]
pub struct Wallpaper {
    /// Путь к обоям. Должен указывать на файл
    path: Rc<Path>,
    info: Option<MediaInfo>,

    #[serde(default = "default_weight")]
    pub(crate) weight: Weight,
}

const fn default_weight() -> Weight {
    Weight::new(1)
}

impl PartialEq for Wallpaper {
    fn eq(&self, other: &Self) -> bool {
        self.path == other.path
    }
}

impl Hash for Wallpaper {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.path.hash(state);
    }
}

impl Wallpaper {
    pub fn new(path: impl Into<Rc<Path>>) -> Self {
        Self { path: path.into(), weight: default_weight(), info: None }
    }

    pub fn path(&self) -> &Rc<Path> {
        &self.path
    }

    pub(crate) fn get_mode(&self, node_table: &NodeTable) -> DisplayMode {
        node_table.find_closest(&self.path)
            .map(|node| node.borrow().mode)
            .unwrap_or_default()
    }

    pub(crate) fn get_or_update_media_type(&mut self) -> Option<MediaType> {
        self.update_media_info().map(|info| info.media_type)
    }

    pub(crate) fn get_or_update_resolution(&mut self) -> Option<Resolution> {
        self.update_media_info().map(|info| info.resolution.clone())
    }

    fn update_media_info(&mut self) -> Option<&MediaInfo> {
        let Ok(metadata) = fs::metadata(&self.path) else {
            return self.info.as_ref();
        };

        let raw_ctime = (metadata.ctime(), metadata.ctime_nsec());

        if self.is_media_info_needs_update(raw_ctime) {
            self.info = MediaInfo::new(&self.path, raw_ctime);
        }

        self.info.as_ref()
    }

    fn is_media_info_needs_update(&self, raw_ctime: (i64, i64)) -> bool {
        self.info.as_ref().is_none_or(|info| info.raw_ctime != raw_ctime)
    }
}

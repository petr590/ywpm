use std::{
    cell::RefCell, hash::{Hash, Hasher}, num::NonZeroU16, ops::Deref, path::PathBuf, rc::Rc,
};

use serde::{Deserialize, Serialize};

use crate::daemon::{TimePeriod, display_mode::DisplayMode};
use super::WallpaperNode;

#[derive(Eq, Clone, Serialize, Deserialize)]
pub struct SharedWallpaperNode(Rc<RefCell<WallpaperNode>>);

impl PartialEq for SharedWallpaperNode {
    fn eq(&self, other: &Self) -> bool {
        Rc::as_ptr(&self.0) == Rc::as_ptr(&other.0)
    }
}

impl Hash for SharedWallpaperNode {
    fn hash<H: Hasher>(&self, state: &mut H) {
        Rc::as_ptr(&self.0).hash(state);
    }
}

impl AsRef<SharedWallpaperNode> for SharedWallpaperNode {
    fn as_ref(&self) -> &SharedWallpaperNode {
        self
    }
}

impl From<WallpaperNode> for SharedWallpaperNode {
    fn from(node: WallpaperNode) -> Self {
        Self(Rc::new(RefCell::new(node)))
    }
}

impl Deref for SharedWallpaperNode {
    type Target = Rc<RefCell<WallpaperNode>>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl SharedWallpaperNode {
    pub(crate) fn new(path: impl Into<PathBuf>, mode: DisplayMode, recursive_level: NonZeroU16, period: Option<TimePeriod>) -> Self {
        Self::from(WallpaperNode::new(path, mode, recursive_level, period))
    }
}

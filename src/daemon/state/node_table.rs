use std::{
    collections::HashMap,
    ops::{Deref, DerefMut},
    path::{Path, PathBuf},
};

use nix::NixPath;

use crate::{
    cli::{ParsedTimePeriod, Settings},
    daemon::display_mode::DisplayMode,
    nzu16,
};

use super::SharedWallpaperNode;

type Table = HashMap<PathBuf, SharedWallpaperNode>;

pub struct NodeTable(Table);

impl From<Table> for NodeTable {
    fn from(table: Table) -> Self {
        Self(table)
    }
}

impl Deref for NodeTable {
    type Target = Table;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for NodeTable {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl NodeTable {
    pub fn new() -> Self {
        Self(HashMap::new())
    }

    pub fn get_or_insert(&mut self, path: impl AsRef<Path>) -> SharedWallpaperNode {
        let path = path.as_ref();

        match self.get(path) {
            Some(node) => node.clone(),
            None => {
                let node = SharedWallpaperNode::new(path, DisplayMode::new(), nzu16!(1), None);
                self.insert(path.to_path_buf(), node.clone());
                node
            }
        }
    }

    pub fn update(&mut self, path: impl AsRef<Path>, settings: &Settings, period: ParsedTimePeriod) -> SharedWallpaperNode {
        let node = self.get_or_insert(path);
        settings.update_node(&mut node.borrow_mut());

        match period {
            ParsedTimePeriod::NotSpecified => {}
            ParsedTimePeriod::Reset        => node.borrow_mut().period = None,
            ParsedTimePeriod::Set(period)  => node.borrow_mut().period = Some(period),
        }

        node
    }

    pub fn find_closest(&self, path: impl AsRef<Path>) -> Option<SharedWallpaperNode> {
        let path = path.as_ref();

        self.values()
            .filter(|&node| path.starts_with(node.borrow().path()))
            .max_by_key(|&node| node.borrow().path().len())
            .cloned()
    }
}

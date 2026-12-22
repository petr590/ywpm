use std::{
    borrow::Cow,
    collections::HashMap,
    path::{Path, PathBuf},
    rc::Rc,
};

use chrono::{Local, NaiveDateTime};
use itertools::Itertools;
use nix::poll::PollTimeout;

use crate::{core::{ActionPerformError, Warning}, daemon::{TimePeriod, backend, config::Config}};
use super::{NodeTable, SharedWallpaperNode, StateDto, Wallpaper, WallpaperGroup, WallpaperTable};

#[rustfmt::skip]
pub struct State {
    pub config: Config,
    pub current_wallpaper_path:     Option<PathBuf>,
    pub last_wallpaper_change_time: Option<NaiveDateTime>,

    pub nodes:      NodeTable,
    pub groups:     HashMap<String, WallpaperGroup>,
    pub wallpapers: WallpaperTable,
}

impl State {
    pub fn path(&self) -> &Path {
        self.config.state_path()
    }

    // ----------------------------------------- Creation -----------------------------------------

    pub fn new(config: Config) -> Self {
        Self {
            config,
            current_wallpaper_path:     None,
            last_wallpaper_change_time: None,
            nodes:      NodeTable::new(),
            groups:     HashMap::new(),
            wallpapers: WallpaperTable::new(),
        }
    }

    pub(crate) fn from_dto(config: Config, dto: StateDto) -> Self {
        let nodes = dto
            .nodes
            .into_iter()
            .map(|node| {
                let path = PathBuf::from(node.borrow().path());
                (path, node)
            })
            .collect();

        let groups = dto.groups.into_iter().map(|(name, group_dto)| (name, WallpaperGroup::from_dto(group_dto, &nodes))).collect();

        let wallpapers = dto.wallpapers.into_owned();

        Self {
            config,
            last_wallpaper_change_time: dto.last_wallpaper_change_time,
            current_wallpaper_path:     dto.current_wallpaper_path,
            nodes: NodeTable::from(nodes),
            groups,
            wallpapers: WallpaperTable::from(wallpapers),
        }
    }

    pub(crate) fn as_dto(&self) -> StateDto<'_> {
        let mut nodes = self.nodes.iter().map(|(_path, node)| node.clone()).collect_vec();

        nodes.sort_by(|node1, node2| node1.borrow().path().cmp(node2.borrow().path()));

        StateDto {
            current_wallpaper_path:     self.current_wallpaper_path.clone(),
            last_wallpaper_change_time: self.last_wallpaper_change_time.clone(),
            nodes,
            groups: self.groups.iter().map(|(name, group)| (name.clone(), group.as_dto())).collect(),

            wallpapers: Cow::Borrowed(&self.wallpapers),
        }
    }

    // ------------------------------------------ Nodes -------------------------------------------

    /// Ищет все актуальные `SharedWallpaperNode`. Актуальные - означает, что узел подходит по периоду времени.
    /// Если ни один узел не подходит по периоду времени, то возвращается список всех `SharedWallpaperNode`.
    pub(crate) fn find_actual_nodes(&self) -> Vec<SharedWallpaperNode> {
        let now = Local::now().naive_local();

        let nodes = self.nodes.values()
            .filter(|node| TimePeriod::is_some_and_datetime_in_bounds(&node.borrow().period, &now));

        let group_nodes = self.groups.values()
            .filter(|group| TimePeriod::is_some_and_datetime_in_bounds(&group.period, &now))
            .flat_map(|group| group.nodes());

        let vec = nodes.chain(group_nodes).cloned().unique().collect_vec();

        if vec.is_empty() {
            self.nodes.values().cloned().collect_vec()
        } else {
            vec
        }
    }

    // ---------------------------------------- Wallpapers ----------------------------------------
    pub(crate) fn run_backend_with_random_wallpaper_and_update_time<I, N>(&mut self, nodes: I, warning: &mut Warning) -> Result<&mut Wallpaper, ActionPerformError>
    where
        I: IntoIterator<Item = N>,
        N: AsRef<SharedWallpaperNode>,
    {
        self.run_backend_with_random_wallpaper(nodes, warning, true)
    }

    pub(crate) fn run_backend_with_random_wallpaper<I, N>(&mut self, nodes: I, warning: &mut Warning, update_time: bool) -> Result<&mut Wallpaper, ActionPerformError>
    where
        I: IntoIterator<Item = N>,
        N: AsRef<SharedWallpaperNode>,
    {
        let wallpapers = self.wallpapers.find_all_children(&self.config, nodes, warning);
        let wallpaper = self.config.random_mode().choose_wallpaper(wallpapers)?;

        let path = Rc::clone(wallpaper.path());

        let result = backend::run(&self.config, &self.nodes, wallpaper)
            .map_err(|err| ActionPerformError::new(err.to_string()));

        if update_time {
            self.last_wallpaper_change_time = now_opt();
        }

        match result {
            Ok(()) => {
                self.current_wallpaper_path = Some(path.to_path_buf());
                Ok(wallpaper)
            }

            Err(err) => {
                self.current_wallpaper_path = None;
                Err(err)
            }
        }
    }

    // ------------------------------------------ Other -------------------------------------------
    pub fn update_time(&mut self) {
        self.last_wallpaper_change_time = now_opt();
    }

    pub fn reset_current_path_and_update_time(&mut self) {
        self.current_wallpaper_path = None;
        self.update_time();
    }

    pub fn get_timeout(&self) -> PollTimeout {
        if self.nodes.is_empty() {
            return PollTimeout::NONE;
        }

        let now = Local::now().naive_local();

        let node_start_times = self.nodes.values().filter_map(|node| node.borrow().period.clone());
        let group_start_times = self.groups.values().filter_map(|group| group.period.clone());
        
        let time = node_start_times
            .chain(group_start_times)
            .flat_map(|period| [period.since, period.until])
            .chain(self.get_next_wallpaper_change_time(&now).into_iter())
            .filter(|time| *time >= now)
            .min();

        match time {
            Some(time) => {
                PollTimeout::try_from((time - now).num_milliseconds())
                    .unwrap_or(PollTimeout::MAX) // large but not infinity
            }

            None => PollTimeout::NONE // infinity
        }
    }

    fn get_next_wallpaper_change_time(&self, now: &NaiveDateTime) -> Option<NaiveDateTime> {
        match self.last_wallpaper_change_time {
            Some(last_time) => self.config.update_interval()
                .add_to(last_time)
                .map(|time| time.max(now.clone())),
            
            None => Some(now.clone()),
        }
    }

    pub fn normalize(&mut self) -> &mut Self {
        self.clear_expired_periods();
        self.clear_redundant_paths();
        self
    }

    fn clear_expired_periods(&mut self) {
        let now = Local::now().naive_local();

        for node in self.nodes.values_mut() {
            clear_period_if_expired(&mut node.borrow_mut().period, &now);
        }

        for group in self.groups.values_mut() {
            clear_period_if_expired(&mut group.period, &now);
        }
    }

    fn clear_redundant_paths(&mut self) {
        if self.nodes.len() < 2 {
            return;
        }

        let mut paths = self.nodes.keys().map(|path| path.as_path()).collect_vec();

        paths.sort();

        let mut redudant: Vec<PathBuf> = Vec::new();
        let mut base_path = paths[0];

        for &path in &paths[1..] {
            if self.is_redudant(path, base_path) {
                redudant.push(path.to_path_buf());
            } else {
                base_path = path;
            }
        }

        for path in redudant {
            self.nodes.remove(&path);
        }
    }

    fn is_redudant(&self, child_path: &Path, parent_path: &Path) -> bool {
        if !child_path.starts_with(parent_path) {
            return false;
        }

        let child = self.nodes.get(child_path).unwrap().borrow();
        let parent = self.nodes.get(parent_path).unwrap().borrow();

        child.mode == parent.mode
            && (child.period == parent.period || child.period.is_none())
            && (parent.recursive_level > child.recursive_level || child_path.is_file())
    }
}

// ---------------------------------------- Util functions ----------------------------------------
fn now() -> NaiveDateTime {
    Local::now().naive_local()
}

fn now_opt() -> Option<NaiveDateTime> {
    Some(now())
}

fn clear_period_if_expired(period: &mut Option<TimePeriod>, now: &NaiveDateTime) {
    if period.as_ref().is_some_and(|period| period.is_expired(now)) {
        *period = None;
    }
}

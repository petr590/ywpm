use std::path::{Path, PathBuf};

use crate::{
    action_perform_error_localized,
    cli::{CliTimePeriod, ParsedTimePeriod, Settings},
    core::ActionPerformError,
    daemon::{backend, service::wallpaper, state::State},
};

pub fn add_or_update(state: &mut State, paths: &Vec<PathBuf>, settings: &Settings, period: ParsedTimePeriod) -> Result<(), ActionPerformError> {
    let mut update_current = false;

    for path in paths {
        state.nodes.update(path, settings, period.clone());
        update_current = update_current || path_starts_with(path, state.current_wallpaper_path.as_ref());
    }

    if update_current {
        let node = state.nodes.get_or_insert(state.current_wallpaper_path.as_ref().unwrap());
        let node = node.borrow();

        match backend::run(&state.config, &state.nodes, state.wallpapers.get_or_insert(node.path())) {
            Ok(()) => {
                state.update_time();
            }

            Err(err) => {
                state.reset_current_path_and_update_time();
                return Err(ActionPerformError::new(err.to_string()));
            }
        }
    }

    Ok(())
}

fn path_starts_with(path: &Path, prefix: Option<&PathBuf>) -> bool {
    prefix.is_some_and(|prefix| path.starts_with(prefix))
}

pub fn update(state: &mut State, mut paths: Vec<PathBuf>, settings: &Settings, period: ParsedTimePeriod) -> Result<(), ActionPerformError> {
    if settings.is_none() && period == ParsedTimePeriod::NotSpecified {
        return Err(action_perform_error_localized!(
            "One of the following option must be specified: {}, {}",
            "Одна из следующих опций должна быть указана: {}, {}",
            Settings::ALL_OPTIONS,
            CliTimePeriod::ALL_OPTIONS,
        ));
    }

    if paths.is_empty() {
        paths.push(wallpaper::current_wallpaper_path_or_error(state)?);
    }

    add_or_update(state, &paths, &settings, period)
}

pub fn remove(state: &mut State, paths: &Vec<PathBuf>) {
    for path in paths {
        if state.current_wallpaper_path.as_ref().is_some_and(|p| *p == *path) {
            backend::stop();
            state.reset_current_path_and_update_time();
        }

        for (_, group) in &mut state.groups {
            group.remove(path);
        }

        state.nodes.remove(path);
    }
}

pub fn clear(state: &mut State) {
    state.reset_current_path_and_update_time();
    state.nodes.clear();
    state.groups.clear();
    state.wallpapers.clear();
}

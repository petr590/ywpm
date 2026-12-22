use std::{fmt::Write, path::PathBuf};

use comfy_table::{Cell, CellAlignment, ColumnConstraint, ContentArrangement, Table, Width, presets};

use crate::{
    action_perform_error_localized,
    cli::{ParsedTimePeriod, Settings},
    core::{ActionPerformError, ActionResult, ActionSuccess, Warning},
    daemon::{TimePeriod, backend, display_mode::DisplayMode, state::{SharedWallpaperNode, State}},
    format_localized,
    localized,
    util,
    writeln_localized,
};

pub fn restore(state: &mut State, warning: &mut Warning) -> Result<(), ActionPerformError> {
    if backend::is_running() {
        warning.append("wallpaper already restored");
    }

    if let Some(current_path) = &state.current_wallpaper_path {
        let node = match state.nodes.find_closest(current_path) {
            Some(node) => {
                let node = node.borrow();
                SharedWallpaperNode::new(current_path, node.mode, node.recursive_level, node.period.clone())
            }

            None => state.nodes.get_or_insert(current_path),
        };

        state.run_backend_with_random_wallpaper([&node], warning, false)?;
    }

    Ok(())
}

pub fn current_wallpaper_path_or_error(state: &State) -> Result<PathBuf, ActionPerformError> {
    state.current_wallpaper_path.clone().ok_or_else(|| {
        action_perform_error_localized!(
            "No wallpaper is set",
            "Обои не установлены"
        )
    })
}

pub fn get_current(state: &mut State, is_verbose: bool) -> ActionResult {
    let path = current_wallpaper_path_or_error(state)?;

    if is_verbose {
        let mut message = String::new();

        let _ = writeln_localized!(
            message,
            "Path: {}",
            "Путь: {}",
            path.display()
        );

        if let Some(node) = state.nodes.find_closest(&path) {
            let node = node.borrow();

            let _ = writeln_localized!(
                message,
                "Mode: {}",
                "Режим: {}",
                node.mode
            );

            let _ = writeln_localized!(
                message,
                "Period: {}",
                "Период: {}",
                TimePeriod::opt_to_string(&node.period)
            );

            match state.wallpapers.get_or_insert(&path).get_or_update_resolution() {
                Some(resolution) => {
                    let _ = writeln_localized!(
                        message,
                        "Resolution: {}, {}",
                        "Разрешение: {}, {}",
                        resolution, resolution.ratio_str()
                    );
                }

                None => {}
            }
        }

        Ok(ActionSuccess::with_message(message))
    } else {
        Ok(ActionSuccess::with_message(path.to_string_lossy()))
    }
}

pub fn get_list(state: &mut State, is_candidates: bool, is_verbose: bool, term_width: u16, warning: &mut Warning) -> String {
    let mut wallpapers = if is_candidates {
        state.wallpapers.find_all_children(&state.config, state.find_actual_nodes(), warning)
    } else {
        state.wallpapers.find_all_children(&state.config, state.nodes.values(), warning)
    };

    if wallpapers.is_empty() {
        return String::from(localized!(
            "No wallpapers are found",
            "Обои не найдены"
        ));
    }

    if is_candidates && state.config.random_mode().considers_weight() {
        swap_retain(&mut wallpapers, |wallpaper| wallpaper.weight.is_positive());
    }

    wallpapers.sort_by(|wp1, wp2| wp1.path().cmp(wp2.path()));

    if is_verbose {
        let mut table = Table::new();

        table
            .load_style(presets::UTF8_FULL)
            .set_width(term_width)
            .set_content_arrangement(ContentArrangement::Dynamic)
            .set_constraints([
                ColumnConstraint::UpperBoundary(Width::Percentage(25)),
                ColumnConstraint::UpperBoundary(Width::Percentage(25)),
                ColumnConstraint::Absolute(Width::Fixed(9)),
                ColumnConstraint::UpperBoundary(Width::Percentage(100)),
            ])
            .set_header(
                localized!(
                    ["Mode", "Period", "Current\nweight", "Path"],
                    ["Режим", "Период", "Текущий\nвес", "Путь"]
                )
                .map(|text| Cell::new(text).set_alignment(CellAlignment::Center))
            );
        
        for wallpaper in wallpapers {


            let node = state.nodes.find_closest(wallpaper.path());

            let mode_str = node.as_ref()
                .map(|node| node.borrow().mode.to_string())
                .unwrap_or_else(|| String::from(DisplayMode::DEFAULT_STR));

            let period_str = node
                .map(|node| TimePeriod::opt_to_string(&node.borrow().period))
                .unwrap_or_else(|| String::from(TimePeriod::NONE_STR));

            table.add_row([
                mode_str,
                period_str,
                wallpaper.weight.to_string(),
                util::replace_home_with_tilde(wallpaper.path()),
            ]);
        }

        table.to_string()

    } else {
        let mut result = String::from(localized!(
            "Wallpapers:\n",
            "Обои:\n"
        ));

        for wallpaper in wallpapers {
            result.push_str(&wallpaper.path().to_string_lossy());
            result.push('\n');
        }

        result
    }
}

pub fn set(state: &mut State, path: impl Into<PathBuf>, settings: &Settings, period: ParsedTimePeriod, warning: &mut Warning) -> ActionResult {
    let path = path.into();
    let node = state.nodes.update(&path, settings, period.clone());

    if TimePeriod::is_none_or_now(&node.borrow().period) {
        set_one_of_nodes(state, [node], warning)

    } else if let ParsedTimePeriod::Set(period) = period {
        Ok(format_localized!(
            "The wallpaper is scheduled for the {}: '{}'",
            "Установка обоев запланирована на период {}: '{}'",
            period,
            path.display()
        ).into())
    } else {
        Ok(ActionSuccess::new())
    }
}

pub fn set_random(state: &mut State, warning: &mut Warning) -> ActionResult {
    set_one_of_nodes(state, state.find_actual_nodes(), warning)
}

pub fn reset(state: &mut State) {
    backend::stop();
    state.reset_current_path_and_update_time();
}

fn set_one_of_nodes(state: &mut State, nodes: impl IntoIterator<Item = SharedWallpaperNode>, warning: &mut Warning) -> ActionResult {
    let wallpaper = state.run_backend_with_random_wallpaper_and_update_time(nodes, warning)?;

    Ok(format_localized!(
        "Wallpaper set: '{}'",
        "Установлены обои: '{}'",
        wallpaper.path().display()).into()
    )
}

fn swap_retain<T, F>(vec: &mut Vec<T>, mut keep: F)
where
    F: FnMut(&T) -> bool,
{
    let mut i = 0;
    while i < vec.len() {
        if !keep(&vec[i]) {
            vec.swap_remove(i);
        } else {
            i += 1;
        }
    }
}

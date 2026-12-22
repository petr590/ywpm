use std::{fmt::Write, path::PathBuf};

use comfy_table::{Cell, CellAlignment, ContentArrangement, Table, presets};
use display_info::DisplayInfo;
use itertools::Itertools;

use crate::{
    action_perform_error_localized,
    core::{ActionPerformError, ActionResult, ActionSuccess, Warning},
    daemon::{
        config::Config,
        media_info::{MediaType, Resolution},
        state::{NodeTable, State, Wallpaper, WallpaperTable},
    },
    format_localized,
    localized,
    util,
    writeln_localized,
};

struct Row {
    path: PathBuf,
    resolution: Resolution,
    diff_percent: u32,
    is_wider: bool,
}

pub fn find_non_fitting(state: &mut State, paths: Vec<PathBuf>, display_id: Option<u32>, is_verbose: bool, term_width: u16, warning: &mut Warning) -> ActionResult {
    let display_res = get_display_resolution(display_id)?;
    let wallpapers = find_wallpapers_from_paths(&state.config, &mut state.nodes, &mut state.wallpapers, paths, warning);

    let mut message = String::new();

    if is_verbose {
        let mut non_fitting = Vec::new();

        find_non_fitting_of(&display_res, wallpapers, &state.nodes, |wallpaper| {
            let resolution = wallpaper.get_or_update_resolution().unwrap();
            let (diff_percent, is_wider) = resolution.calculate_difference_in_percent(&display_res);

            non_fitting.push(Row { path: wallpaper.path().to_path_buf(), resolution, diff_percent, is_wider });
        });

        non_fitting.sort_by(|row1, row2| {
            row1.is_wider
                .cmp(&row2.is_wider)
                .then_with(|| row1.diff_percent.cmp(&row2.diff_percent))
                .then_with(|| row1.path.cmp(&row2.path))
        });

        let mut table = Table::new();

        table
            .load_style(presets::UTF8_FULL)
            .set_width(term_width)
            .set_content_arrangement(ContentArrangement::Dynamic)
            .set_header(
                localized!(
                    ["Resolution", "Ratio", "Difference", "Path"],
                    ["Разрешение", "Соотношение", "Разница", "Путь"],
                )
                .map(|text| Cell::new(text).set_alignment(CellAlignment::Center))
            );

        for Row { path, resolution, diff_percent, is_wider } in non_fitting {
            table.add_row([resolution.to_string(), resolution.ratio_str(), diff_to_str(diff_percent, is_wider), util::replace_home_with_tilde(path)]);
        }

        let _ = writeln!(message, "{table}");
        let _ = writeln_localized!(message, "Display: {}, {}", "Дисплей: {}, {}", display_res, display_res.ratio_str());
    } else {
        find_non_fitting_of(&display_res, wallpapers, &state.nodes, |wallpaper| {
            let _ = writeln!(message, "{}", wallpaper.path().display());
        });
    }

    Ok(ActionSuccess::with_message(message))
}

fn find_non_fitting_of(display_res: &Resolution, wallpapers: Vec<&mut Wallpaper>, node_table: &NodeTable, mut consumer: impl FnMut(&mut Wallpaper)) {
    for wallpaper in wallpapers {
        match wallpaper.get_or_update_media_type() {
            Some(MediaType::Image) => {
                if wallpaper.get_mode(node_table).is_default() && !wallpaper.get_or_update_resolution().is_some_and(|resolution| resolution.ratio_equals(display_res)) {
                    consumer(wallpaper)
                }
            }

            Some(MediaType::Video) => {
                if wallpaper.get_or_update_resolution().is_some_and(|resolution| resolution == *display_res) {
                    consumer(wallpaper)
                }
            }

            None => {}
        };
    }
}

fn diff_to_str(diff_percent: u32, is_wider: bool) -> String {
    let diff_str = if diff_percent > 0 { diff_percent.to_string() } else { String::from("<1") };

    if is_wider {
        format_localized!("wider by {diff_str}%", "шире на {diff_str}%")
    } else {
        format_localized!("taller by {diff_str}%", "выше на {diff_str}%")
    }
}

pub(crate) fn get_display_resolution(display_id: Option<u32>) -> Result<Resolution, ActionPerformError> {
    let infos = DisplayInfo::all().map_err(|error| ActionPerformError::new(error.to_string()))?;

    if infos.is_empty() {
        return Err(action_perform_error_localized!("No displays are found", "Ни один дисплей не найден"));
    }

    if let Some(display_id) = display_id {
        let info = infos.iter().find(|info| info.id == display_id);

        match info {
            Some(info) => Ok(Resolution::new(info.width, info.height)),

            None => Err(action_perform_error_localized!("Display with ID {display_id} not found", "Дисплей с ID {display_id} не найден")),
        }
    } else if infos.len() == 1 {
        Ok(Resolution::new(infos[0].width, infos[0].height))
    } else {
        Err(action_perform_error_localized!(
            "More than one display was detected. Use --display-id to specify the display id. Available displays: {}",
            "Обнаружено более одного дисплея. Используйте --display-id чтобы указать id дисплея. Доступные дисплеи: {}",
            infos.iter().map(|info| format!("#{} ({}x{})", info.id, info.width, info.height)).join(", ")
        ))
    }
}

fn find_wallpapers_from_paths<'a>(config: &Config, node_table: &mut NodeTable, wallpaper_table: &'a mut WallpaperTable, paths: Vec<PathBuf>, warning: &mut Warning) -> Vec<&'a mut Wallpaper> {
    if paths.is_empty() {
        wallpaper_table.find_all_children(config, node_table.values(), warning)
    } else {
        let nodes = paths.iter().map(|path| node_table.get_or_insert(path)).collect_vec();

        wallpaper_table.find_all_children(config, nodes, warning)
    }
}

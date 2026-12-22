use std::{cell::RefMut, num::NonZeroU16, str::FromStr};

use clap::Args;
use clap_complete::ArgValueCompleter;
use indoc::indoc;

use crate::{daemon::{display_mode::{DisplayMode, DisplayModeCompleter}, state::WallpaperNode}, localized};

/// Настройки для WallpaperNode. Каждое значение опционально, так как юзер может задать или не задать определённую настройку.
#[derive(Debug, Eq, PartialEq, Args)]
pub struct Settings {
    #[arg(
        short, long,
        value_parser = DisplayMode::from_str,
        add = ArgValueCompleter::new(DisplayModeCompleter),
        help = localized!(
            indoc! {"
                Wallpaper display mode. You can set alignment (top / bottom /
                left / right / center), and stretch mode:
                - cover - crops edges, maintains aspect ratio
                - contain - leaves white space around edges, maintains aspect ratio
                - stretch - does not maintain aspect ratio, stretching the image
                Default: center,cover
            "},
            indoc! {"
                Режим отображения обоев. Можно задать выравнивание (top /
                bottom / left / right / center) и режим растягивания:
                - cover - Обрезает края, сохраняет пропорции
                - contain - Оставляет пустое место по краям, сохраняет пропорции
                - stretch - Не сохраняет пропорции, растягивая картинку
                По умолчанию: center,cover
            "}
        )
    )]
    pub(crate) mode: Option<DisplayMode>,

    #[arg(
        short, long,
        help = localized!(
            "The recursive search level for files in a folder. Range: 1..65535. Default: 1",
            "Уровень рекурсивного поиска файлов в папке. Диапазон: 1..65535. По умолчанию: 1"
        )
    )]
    pub(crate) recursive_level: Option<NonZeroU16>,
}

impl Default for Settings {
    fn default() -> Self {
        Self { mode: None, recursive_level: None }
    }
}

impl Settings {
    pub(crate) const ALL_OPTIONS: &str = "--mode, --recursive-level";

    pub(crate) fn is_some(&self) -> bool {
        self.mode.is_some() || self.recursive_level.is_some()
    }

    pub(crate) fn is_none(&self) -> bool {
        !self.is_some()
    }

    pub(crate) fn update_node(&self, node: &mut RefMut<WallpaperNode>) {
        if let Some(mode) = &self.mode {
            node.mode = mode.clone();
        }

        if let Some(recursive_level) = self.recursive_level {
            node.recursive_level = recursive_level;
        }
    }
}
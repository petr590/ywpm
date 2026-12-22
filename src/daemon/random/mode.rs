use rand::random_range;
use serde::{Deserialize, Serialize};

use crate::{
    action_perform_error_localized,
    core::ActionPerformError,
    daemon::state::Wallpaper,
};

use super::Weight;

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum RandomMode {
    /// Чистый рандом
    Naive,

    /// Рандом с весами - чем дольше не было обоев, тем выше шанс. Более равномерный, чем Naive
    Weighted,
}

impl Default for RandomMode {
    fn default() -> Self {
        Self::Weighted
    }
}

impl RandomMode {
    pub fn choose_wallpaper<'a>(&self, wallpapers: Vec<&'a mut Wallpaper>) -> Result<&'a mut Wallpaper, ActionPerformError> {
        if wallpapers.is_empty() {
            return Err(action_perform_error_localized!(
                "Can't set random wallpaper because there are no valid paths",
                "Не удалось установить случайные обои, так как нет допустимых путей"
            ));
        }

        match self {
            Self::Naive => Ok(choose_naive(wallpapers)),
            Self::Weighted => Ok(choose_weighted(wallpapers)),
        }
    }

    pub fn considers_weight(&self) -> bool {
        matches!(self, Self::Weighted)
    }
}

fn choose_naive(mut wallpapers: Vec<&mut Wallpaper>) -> &mut Wallpaper {
    debug_assert!(!wallpapers.is_empty());
    
    wallpapers.swap_remove(random_range(0..wallpapers.len()))
}

fn choose_weighted(mut wallpapers: Vec<&mut Wallpaper>) -> &mut Wallpaper {
    debug_assert!(!wallpapers.is_empty());

    if wallpapers.len() == 1 {
        let wallpaper = wallpapers.swap_remove(0);
        wallpaper.weight = Weight::new(1);
        return wallpaper;
    }

    let sum: u64 = wallpapers.iter()
        .map(|wallpaper| wallpaper.weight)
        .filter_map(|weight| weight.try_to_nzu64().map(|w| w.get()))
        .sum();

    if sum == 0 {
        increment_weights(&mut wallpapers);
        return choose_naive(wallpapers);
    }

    let index = find_wallpaper_index(&wallpapers, sum, random_range(0..sum));

    increment_weights(&mut wallpapers);

    let len = wallpapers.len();
    let wallpaper = wallpapers.swap_remove(index);

    wallpaper.weight = Weight::new(-((len / 2 - 1).min(i32::MAX as usize) as i32));
    wallpaper
}

fn find_wallpaper_index(wallpapers: &Vec<&mut Wallpaper>, sum: u64, selected: u64) -> usize {
    let mut accumulated = 0;

    for (index, wallpaper) in wallpapers.iter().enumerate() {
        let weight = wallpaper.weight;

        if weight.is_positive() {
            accumulated += weight.get() as u64;

            if accumulated > selected {
                return index;
            }
        }
    }

    panic!("selected random value is more than sum of weight: {selected} > {sum}")
}

fn increment_weights(wallpapers: &mut Vec<&mut Wallpaper>) {
    for wallpaper in wallpapers {
        wallpaper.weight.increment();
    }
}
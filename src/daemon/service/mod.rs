pub mod state_io;
pub mod wallpaper;

mod action_performer;
mod group;
mod media;

#[cfg(test)]
pub(crate) mod node;
#[cfg(not(test))]
mod node;

pub use action_performer::perform_action_and_update_config;

pub(crate) use media::get_display_resolution;

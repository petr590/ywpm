use std::{num::NonZeroU16, path::Path, rc::Rc};

use crate::{
    cli::{ParsedTimePeriod, Settings},
    core::Warning,
    daemon::{config::Config, display_mode::{Alignment, DisplayMode, FitMode}, random::RandomMode, service, state::State, UpdateInterval},
};

const CONTAIN_LEFT: DisplayMode = DisplayMode::new_with_fields(FitMode::Contain, Alignment::Left);

#[test]
fn test() {
    let mut state = State::new(Config::new("", Some(Rc::from("command")), Some(Rc::from("command")), RandomMode::default(), UpdateInterval::default()));

    assert!(state.wallpapers.is_empty());

    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/tests/data");

    service::node::add_or_update(&mut state, &vec![dir.clone()], &Settings::default(), ParsedTimePeriod::NotSpecified).unwrap();

    let mut warning = Warning::new();

    let _ = state.wallpapers.find_all_children(&state.config, state.nodes.values(), &mut warning);

    assert!(warning.message().is_empty(), "Unexpected warning: {}", warning.message());

    assert_eq!(state.wallpapers.len(), 3);
    assert!(
        state.wallpapers.contains_key(&Rc::from(dir.join("1x1.jpg"))),
        "Wallpaper table doesn't contain 1x1.jpg: {:#?}",
        state.wallpapers
    );
    assert!(
        state.wallpapers.contains_key(&Rc::from(dir.join("1x1.png"))),
        "Wallpaper table doesn't contain 1x1.png: {:#?}",
        state.wallpapers
    );
    assert!(
        state.wallpapers.contains_key(&Rc::from(dir.join("1x1.webp"))),
        "Wallpaper table doesn't contain 1x1.webp: {:#?}",
        state.wallpapers
    );

    assert_eq!(state.wallpapers[&Rc::from(dir.join("1x1.png"))].get_mode(&state.nodes), DisplayMode::default());

    service::node::add_or_update(
        &mut state,
        &vec![dir.join("1x1.png")],
        &Settings { mode: Some(CONTAIN_LEFT), recursive_level: NonZeroU16::new(1) },
        ParsedTimePeriod::NotSpecified,
    )
    .unwrap();

    assert_eq!(state.wallpapers[&Rc::from(dir.join("1x1.png"))].get_mode(&state.nodes), CONTAIN_LEFT);
}

mod cli;
mod cli_duration;
mod cli_duration_parser;
mod cli_time_period;
mod error;
mod parsed_time_period;
mod settings;
mod subcommand;
mod time_parser;

pub use cli::ClientCli;
pub use subcommand::ClientSubcommand;

pub(crate) use cli_duration::CliDuration;
pub(crate) use cli_time_period::CliTimePeriod;
pub(crate) use error::ArgParseError;
pub(crate) use parsed_time_period::ParsedTimePeriod;
pub(crate) use settings::Settings;
pub(crate) use cli_duration_parser::parse_duration_as_num_and_unit;

#[cfg(test)]
pub(crate) use cli_duration_parser::parse_duration;

#[cfg(test)]
pub(crate) use time_parser::parse_time_to_minutes;
use clap::{Args, Command, FromArgMatches};

use crate::daemon::TimePeriod;
use super::CliTimePeriod;

#[derive(Debug, Eq, PartialEq, Clone)]
pub enum ParsedTimePeriod {
    NotSpecified,
    Reset,
    Set(TimePeriod),
}

impl Args for ParsedTimePeriod {
    fn augment_args(cmd: Command) -> Command {
        CliTimePeriod::augment_args(cmd)
    }

    fn augment_args_for_update(cmd: Command) -> Command {
        CliTimePeriod::augment_args_for_update(cmd)
    }
}

impl FromArgMatches for ParsedTimePeriod {
    fn from_arg_matches(matches: &clap::ArgMatches) -> Result<Self, clap::Error> {
        let cli_period = CliTimePeriod::from_arg_matches(matches)?;
        Ok(cli_period.as_parsed_time_period()?)
    }

    fn update_from_arg_matches(&mut self, matches: &clap::ArgMatches) -> Result<(), clap::Error> {
        *self = Self::from_arg_matches(matches)?;
        Ok(())
    }
}
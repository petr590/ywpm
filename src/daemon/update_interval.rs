use std::{num::NonZeroU32, str::FromStr};
use chrono::{Duration, Months, NaiveDateTime};
use thiserror::Error;

use crate::cli::{self, CliDuration};

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum UpdateInterval {
    EveryBoot,
    Minutes(NonZeroU32),
    Months(NonZeroU32),
    Never,
}

impl Default for UpdateInterval {
    fn default() -> Self {
        Self::EveryBoot
    }
}

#[derive(Debug, Error)]
pub enum UpdateIntervalParseError {
    #[error("invalid update interval: '{0}'")]
    InvalidValue(String),

    #[error("zero update interval")]
    ZeroValue,
}

impl FromStr for UpdateInterval {
    type Err = UpdateIntervalParseError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let input = input.trim();

        match input {
            "every-boot" => return Ok(Self::EveryBoot),
            "never"      => return Ok(Self::Never),
            _            => {}
        }
        
        match cli::parse_duration_as_num_and_unit(input) {
            Ok(duration) => Ok(match duration {
                CliDuration::Minutes(minutes) => Self::Minutes(try_nzu32_from_u32(minutes)?),
                CliDuration::Months(months)   => Self::Months(try_nzu32_from_u32(months)?),
            }),

            Err(_) => Err(UpdateIntervalParseError::InvalidValue(String::from(input))),
        }
    }
}

impl UpdateInterval {
    pub fn add_to(&self, date_time: NaiveDateTime) -> Option<NaiveDateTime> {
        match self {
            Self::Minutes(minutes) => Some(date_time + Duration::minutes(minutes.get().into())),
            Self::Months(months)   => date_time.checked_add_months(Months::new(months.get())),
            _ => None,
        }
    }
}

fn try_nzu32_from_u32(value: u32) -> Result<NonZeroU32, UpdateIntervalParseError> {
    NonZeroU32::new(value).ok_or(UpdateIntervalParseError::ZeroValue)
}
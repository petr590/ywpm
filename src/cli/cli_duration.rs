use std::ops::Add;
use chrono::{Duration, Months, NaiveDateTime};

#[derive(Debug, Eq, PartialEq, Clone, Copy)]
pub(crate) enum CliDuration {
    Minutes(u32),
    Months(u32),
}

impl Add<CliDuration> for NaiveDateTime {
    type Output = NaiveDateTime;

    fn add(self, duration: CliDuration) -> Self::Output {
        match duration {
            CliDuration::Minutes(minutes) => self + Duration::minutes(minutes.into()),
            CliDuration::Months(months)   => self.checked_add_months(Months::new(months)).expect("`NaiveDateTime + CliDuration::Months` overflowed"),
        }
    }
}

#[rustfmt::skip]
impl CliDuration {
    pub(crate) const ZERO: CliDuration = CliDuration::Minutes(0);

    pub(crate) fn minutes(value: u32) -> Self { Self::Minutes(value) }
    pub(crate) fn hours(value: u32)   -> Self { Self::Minutes(value * 60) }
    pub(crate) fn days(value: u32)    -> Self { Self::Minutes(value * (60 * 24)) }
    pub(crate) fn weeks(value: u32)   -> Self { Self::Minutes(value * (60 * 24 * 7)) }
    pub(crate) fn months(value: u32)  -> Self { Self::Months(value) }
    pub(crate) fn years(value: u32)   -> Self { Self::Months(value * 12) }
}

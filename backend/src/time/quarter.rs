use std::fmt;

use chrono::Datelike as _;
use chrono::NaiveDate;

use crate::app_error;
use crate::app_error::AppError;

pub const QUARTER_NUMBER_INVALID: &str = "QUARTER_NUMBER_INVALID";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct CalendarQuarter {
    year: i32,
    number: u32,
}

impl CalendarQuarter {
    pub fn new(year: i32, number: u32) -> Result<Self, AppError> {
        if !(1..=4).contains(&number) {
            return Err(app_error!(
                code = QUARTER_NUMBER_INVALID,
                "quarter number must be from 1 to 4"
            ));
        }
        Ok(Self { year, number })
    }

    pub fn from_date(day: NaiveDate) -> Self {
        Self {
            year: day.year(),
            number: (day.month() - 1) / 3 + 1,
        }
    }

    pub fn first_date_iso(self) -> String {
        format!("{:04}-{:02}-01", self.year, (self.number - 1) * 3 + 1)
    }

    pub fn last_date_iso(self) -> String {
        let last_day_of_month = match self.number {
            2 | 3 => 30,
            _ => 31,
        };
        format!(
            "{:04}-{:02}-{}",
            self.year,
            self.number * 3,
            last_day_of_month
        )
    }
}

impl fmt::Display for CalendarQuarter {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:04}-Q{}", self.year, self.number)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn quarter(year: i32, number: u32) -> CalendarQuarter {
        CalendarQuarter::new(year, number).unwrap()
    }

    #[test]
    fn an_earlier_quarter_is_less_than_a_later_one() {
        assert!(quarter(2025, 4) < quarter(2026, 1));
    }

    const fn day(year: i32, month: u32, date: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, date).unwrap()
    }

    #[test]
    fn a_day_belongs_to_the_quarter_of_its_month() {
        assert_eq!(
            CalendarQuarter::from_date(day(2026, 1, 1)),
            quarter(2026, 1)
        );
        assert_eq!(
            CalendarQuarter::from_date(day(2026, 3, 31)),
            quarter(2026, 1)
        );
        assert_eq!(
            CalendarQuarter::from_date(day(2026, 4, 1)),
            quarter(2026, 2)
        );
        assert_eq!(
            CalendarQuarter::from_date(day(2026, 9, 30)),
            quarter(2026, 3)
        );
        assert_eq!(
            CalendarQuarter::from_date(day(2026, 12, 31)),
            quarter(2026, 4)
        );
    }

    #[test]
    fn the_bounds_are_text_days_of_the_first_and_last_month() {
        let value = quarter(2026, 4);
        assert_eq!(value.first_date_iso(), "2026-10-01");
        assert_eq!(value.last_date_iso(), "2026-12-31");
    }

    #[test]
    fn a_number_outside_1_to_4_is_refused() {
        for number in [0, 5] {
            let error = CalendarQuarter::new(2026, number).unwrap_err();
            assert_eq!(error.code(), QUARTER_NUMBER_INVALID);
            assert_eq!(error.message(), "quarter number must be from 1 to 4");
        }
    }

    #[test]
    fn the_last_day_is_a_real_date_in_each_quarter() {
        let last_days: Vec<String> = (1..=4)
            .map(|number| quarter(2026, number).last_date_iso())
            .collect();
        assert_eq!(
            last_days,
            ["2026-03-31", "2026-06-30", "2026-09-30", "2026-12-31"]
        );
    }

    #[test]
    fn a_quarter_shows_as_year_and_number() {
        assert_eq!(quarter(2026, 2).to_string(), "2026-Q2");
    }
}

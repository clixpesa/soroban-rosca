use soroban_sdk::{contracttype, Env, Vec};

use crate::Error;

pub const CALENDAR_POLICY_VERSION: u32 = 1;
const SECONDS_PER_DAY: u64 = 86_400;
const CONTRIBUTION_LEAD_SECONDS: u64 = 2 * SECONDS_PER_DAY;
const MIN_YEAR: u32 = 1970;
const MAX_YEAR: u32 = 9999;

// Gregorian date. Calendar policy 1 places every named date at 00:00 UTC.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CalendarDate {
    pub year: u32,
    pub month: u32,
    pub day: u32,
}

// Explicit timestamps for one contribution and payout round.
// Nominal months advance independently of February's March 1 rollover.
crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoundDates {
    pub period: u32,
    pub nominal_year: u32,
    pub nominal_month: u32,
    pub contribution_deadline: u64,
    pub payout_at: u64,
}}

// Calendar snapshot for a circle. Join timing is opens_at <= now < join_cutoff.
// The cohort timestamp does not close enrollment or trigger any chain action.
crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CircleCalendar {
    pub policy_version: u32,
    pub cohort: CalendarDate,
    pub opens_at: u64,
    pub starts_at: u64,
    pub join_cutoff: u64,
    pub rounds: Vec<RoundDates>,
}}

// Build the confirmed calendar without storing a circle or assigning members.
// Opening is one calendar month before the cohort, preserving its 1st/15th day.
// All derived dates must remain in 1970..=9999, including the opening month.
// Contribution-payment equality and late-processing ordering are not decided here.
pub fn build(
    env: &Env,
    duration_months: u32,
    cohort: CalendarDate,
) -> Result<CircleCalendar, Error> {
    if !matches!(duration_months, 6 | 10 | 12) {
        return Err(Error::InvalidDuration);
    }

    let starts_at = timestamp(&cohort)?;
    if !matches!(cohort.day, 1 | 15) {
        return Err(Error::InvalidCohort);
    }

    let cohort_month = CalendarDate {
        year: cohort.year,
        month: cohort.month,
        day: 1,
    };
    let opening_month = shift_month(&cohort_month, -1)?;
    let opens_at = timestamp(&CalendarDate {
        year: opening_month.year,
        month: opening_month.month,
        day: cohort.day,
    })?;
    let first_nominal = if cohort.day == 15 {
        shift_month(&cohort_month, 1)?
    } else {
        cohort_month
    };
    let join_cutoff = timestamp(&CalendarDate {
        year: first_nominal.year,
        month: first_nominal.month,
        day: if cohort.day == 1 { 15 } else { 1 },
    })?;

    let mut rounds = Vec::new(env);
    for index in 0..duration_months {
        // Duration is at most twelve, so the conversion is bounded.
        let nominal = shift_month(&first_nominal, index as i32)?;
        let payout_date = if cohort.day == 15 {
            CalendarDate {
                year: nominal.year,
                month: nominal.month,
                day: 15,
            }
        } else if nominal.month == 2 {
            // Only this nominal round moves. March's own round remains March 30.
            shift_month(&nominal, 1)?
        } else {
            CalendarDate {
                year: nominal.year,
                month: nominal.month,
                day: 30,
            }
        };
        let payout_at = timestamp(&payout_date)?;
        let contribution_deadline = payout_at
            .checked_sub(CONTRIBUTION_LEAD_SECONDS)
            .ok_or(Error::InvalidDate)?;

        rounds.push_back(RoundDates {
            period: index + 1,
            nominal_year: nominal.year,
            nominal_month: nominal.month,
            contribution_deadline,
            payout_at,
        });
    }

    Ok(CircleCalendar {
        policy_version: CALENDAR_POLICY_VERSION,
        cohort,
        opens_at,
        starts_at,
        join_cutoff,
        rounds,
    })
}

// Convert a valid supported Gregorian date to Unix seconds at 00:00 UTC.
// The year bound keeps every integer calculation well within u64.
pub fn timestamp(date: &CalendarDate) -> Result<u64, Error> {
    if !(MIN_YEAR..=MAX_YEAR).contains(&date.year) || !(1..=12).contains(&date.month) {
        return Err(Error::InvalidDate);
    }
    let month_days = match date.month {
        2 if is_leap_year(date.year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    if date.day == 0 || date.day > month_days {
        return Err(Error::InvalidDate);
    }

    // Gregorian year/day arithmetic: no iteration over years and no date library.
    // There are 719,162 complete days before 1970-01-01 in this calendar.
    let previous_year = u64::from(date.year - 1);
    let days_before_year =
        365 * previous_year + previous_year / 4 - previous_year / 100 + previous_year / 400;
    let days_before_month: [u64; 12] = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    let leap_day = u64::from(date.month > 2 && is_leap_year(date.year));
    let days = days_before_year - 719_162
        + days_before_month[(date.month - 1) as usize]
        + leap_day
        + u64::from(date.day - 1);
    Ok(days * SECONDS_PER_DAY)
}

fn is_leap_year(year: u32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

// Move a valid supported year/month, always returning its first day.
fn shift_month(date: &CalendarDate, delta: i32) -> Result<CalendarDate, Error> {
    let month_index = i64::from(date.year) * 12 + i64::from(date.month) - 1 + i64::from(delta);
    let first_supported_month = i64::from(MIN_YEAR) * 12;
    let last_supported_month = i64::from(MAX_YEAR) * 12 + 11;
    if !(first_supported_month..=last_supported_month).contains(&month_index) {
        return Err(Error::InvalidDate);
    }
    Ok(CalendarDate {
        year: (month_index / 12) as u32,
        month: (month_index % 12 + 1) as u32,
        day: 1,
    })
}

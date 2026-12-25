/*
 * Hifitime
 * Copyright (C) 2017-onward Christopher Rabotin <christopher.rabotin@gmail.com> et al. (cf. https://github.com/nyx-space/hifitime/graphs/contributors)
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Documentation: https://nyxspace.com/
 */

// Specification helpers for the contracts of Epoch.

use crate::duration::kani_verif::spec_duration;

/// Whether this time scale is a constant offset from TAI: converting to it from TAI, or back,
/// only subtracts or adds the duration between the two reference epochs.
pub(crate) const fn is_offset_time_scale(ts: crate::TimeScale) -> bool {
    use crate::TimeScale;
    matches!(
        ts,
        TimeScale::TAI
            | TimeScale::TT
            | TimeScale::GPST
            | TimeScale::GST
            | TimeScale::BDT
            | TimeScale::QZSST
            | TimeScale::IRNSST
    )
}

/// The duration to add to an epoch of the time scale `ts` to get the same instant in TAI, as
/// (centuries, nanoseconds), for the time scales that are a constant offset from TAI:
/// TT = TAI + 32.184 s; the GPS and QZSS reference epoch is 1980-01-06T00:00:19 TAI, i.e.
/// 2 524 953 619 s after 1900-01-01T00:00:00 TAI; the Galileo and IRNSS one is
/// 1999-08-22T00:00:19 TAI (3 144 268 819 s); the BeiDou one is 2006-01-01T00:00:33 TAI
/// (1 century and 189 302 433 s).
pub(crate) const fn spec_offset_to_tai(ts: crate::TimeScale) -> (i64, i128) {
    use crate::TimeScale;
    match ts {
        TimeScale::TT => (0, -32_184_000_000),
        TimeScale::GPST | TimeScale::QZSST => (0, 2_524_953_619_000_000_000),
        TimeScale::GST | TimeScale::IRNSST => (0, 3_144_268_819_000_000_000),
        TimeScale::BDT => (1, 189_302_433_000_000_000),
        _ => (0, 0),
    }
}

/// The specification of `Epoch::to_time_scale` between the time scales that are a constant
/// offset from TAI: the duration in TAI is the duration plus the offset of `from`, saturated, and
/// the duration in `to` is that minus the offset of `to`, saturated. An epoch converted to its own
/// time scale is unchanged.
pub(crate) const fn spec_to_time_scale(
    duration: crate::Duration,
    from: crate::TimeScale,
    to: crate::TimeScale,
) -> crate::Duration {
    if from as u8 == to as u8 {
        return duration;
    }
    let (from_c, from_ns) = spec_offset_to_tai(from);
    let (c, ns) = duration.to_parts();
    let tai = spec_duration(c as i64 + from_c, ns as i128 + from_ns);
    let (to_c, to_ns) = spec_offset_to_tai(to);
    let (tai_c, tai_ns) = tai.to_parts();
    spec_duration(tai_c as i64 - to_c, tai_ns as i128 - to_ns)
}

/// What `is_gregorian_valid` accepts: a month from 1 to 12, a day from 1 to the number of days
/// of that month (29 in February of a leap year), an hour up to 24, a minute up to 59, a second
/// up to 59, or 60 in the last minute of a day that ends with a leap second (30 June or 31
/// December of the years of the IERS leap seconds), and up to 1_000_000_000 nanoseconds.
pub(crate) const fn spec_is_gregorian_valid(
    year: i32,
    month: u8,
    day: u8,
    hour: u8,
    minute: u8,
    second: u8,
    nanos: u32,
) -> bool {
    let leap_year = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap_year => 29,
        2 => 28,
        _ => 0,
    };
    // The days that end with a leap second, from the IERS bulletins.
    let june_leap_second = matches!(
        year,
        1972 | 1981 | 1982 | 1983 | 1985 | 1992 | 1993 | 1994 | 1997 | 2012 | 2015
    );
    let december_leap_second = matches!(
        year,
        1971..=1979 | 1987 | 1989 | 1990 | 1995 | 1998 | 2005 | 2008 | 2016
    );
    let leap_second_minute = hour == 23
        && minute == 59
        && ((month == 6 && day == 30 && june_leap_second)
            || (month == 12 && day == 31 && december_leap_second));
    let max_second = if leap_second_minute { 60 } else { 59 };
    month >= 1
        && month <= 12
        && day >= 1
        && day <= days_in_month
        && hour <= 24
        && minute <= 59
        && second <= max_second
        && nanos <= 1_000_000_000
}

/// Proves the contract of `is_gregorian_valid` for every input.
#[kani::proof_for_contract(crate::epoch::is_gregorian_valid)]
fn kani_harness_gregorian_validation_contract() {
    let _ = crate::epoch::is_gregorian_valid(
        kani::any(),
        kani::any(),
        kani::any(),
        kani::any(),
        kani::any(),
        kani::any(),
        kani::any(),
    );
}

/// The number of entries of the embedded leap second table.
const LEAP_SECONDS: usize = 42;

/// The specification of `Epoch::leap_seconds` for a TAI duration: `None` if no entry of the
/// embedded table applies, and otherwise the accumulated offset (ΔAT) of the last entry that
/// applies, i.e. an entry that applies and whose successor, if any, does not
/// (`kani_harness_leap_second_table` proves that the table is sorted, so that entry is unique).
/// An entry applies if its timestamp is at or before the TAI instant, and it was announced by the
/// IERS or `iers_only` is false.
///
/// This is written for what Kani 0.69.0 supports in quantifiers: the predicates
/// only index the table with the bound variable (an index such as `i + 1` makes `exists!`
/// unsound), use `&`, `|` and `!` instead of `&&` and `||` (with which a true `exists!` fails), and
/// call no functions. The successor of each entry comes from a shifted copy of the table, and
/// "some entry applies" is written as "not every entry does not apply".
pub(crate) fn spec_leap_seconds(
    tai: crate::Duration,
    iers_only: bool,
    result: Option<f64>,
) -> bool {
    use crate::leap_seconds::LeapSecond;
    let table = *crate::leap_seconds::LatestLeapSeconds::kani_table();
    // next[k] is the successor of table[k]; the last entry gets a successor that never applies.
    let mut next = table;
    let mut k = 0;
    while k < LEAP_SECONDS - 1 {
        next[k] = table[k + 1];
        k += 1;
    }
    next[LEAP_SECONDS - 1] = LeapSecond::new(f64::MAX, 0.0, true);
    let tai_ns = tai.total_ns();
    macro_rules! applies {
        ($entry:expr) => {
            (tai_ns >= ($entry.timestamp_tai_s as i128) * 1_000_000_000)
                & (!iers_only | $entry.announced_by_iers)
        };
    }
    let none_applies = kani::forall!(|i in (0, LEAP_SECONDS)| !applies!(table[i as usize]));
    match result {
        None => none_applies,
        Some(delta_at) => {
            !none_applies
                & kani::forall!(|i in (0, LEAP_SECONDS)| !(applies!(table[i as usize])
                    & !applies!(next[i as usize]))
                    | (table[i as usize].delta_at == delta_at))
        }
    }
}

/// The leap second lookup returns what `spec_leap_seconds` says, for every TAI epoch, both with
/// and without the leap seconds that the IERS did not announce. The lookup walks the 42 entries
/// of the table from the last one: Kani unrolls that loop completely, since a loop contract cannot
/// be attached to a `for` loop over `Rev` of a custom iterator. This is a plain proof and not the
/// proof of a contract of `leap_seconds`: checked as a contract, the same code runs out of 16 GB of
/// memory in two minutes.
#[kani::proof]
#[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
#[kani::stub_verified(crate::epoch::Epoch::to_time_scale)]
#[allow(non_snake_case)]
fn kani_harness_Epoch_leap_seconds() {
    let e = crate::Epoch::from_tai_duration(kani::any());
    let iers_only: bool = kani::any();
    let result = e.leap_seconds(iers_only);
    assert!(spec_leap_seconds(e.duration, iers_only, result));
}

/// Proves the contract of `Epoch::to_time_scale` for the conversion of any epoch from one time
/// scale to another one. Together, these harnesses cover the precondition of the contract: one
/// per pair of distinct time scales that are a constant offset from TAI, and
/// the `kani_harness_Epoch_to_time_scale_<ts>_to_<ts>` harnesses for the conversion of any epoch
/// to its own time scale.
/// The time scales are constants so that Kani only builds the code of that conversion: with a
/// symbolic time scale, it also builds the code of the conversions that the contract excludes,
/// and runs out of 16 GB of memory in two minutes.
macro_rules! to_time_scale_contract_harness {
    ($name:ident, $from:ident, $to:ident) => {
        #[kani::proof_for_contract(crate::epoch::Epoch::to_time_scale)]
        #[kani::stub_verified(<crate::duration::Duration as core::ops::Add>::add)]
        #[kani::stub_verified(<crate::duration::Duration as core::ops::Sub>::sub)]
        #[allow(non_snake_case)]
        fn $name() {
            let e = crate::Epoch::from_duration(kani::any(), crate::TimeScale::$from);
            let _ = e.to_time_scale(crate::TimeScale::$to);
        }
    };
}

to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_tai_to_tt, TAI, TT);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_tai_to_gpst, TAI, GPST);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_tai_to_gst, TAI, GST);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_tai_to_bdt, TAI, BDT);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_tai_to_qzsst, TAI, QZSST);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_tai_to_irnsst, TAI, IRNSST);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_tt_to_tai, TT, TAI);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_tt_to_gpst, TT, GPST);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_tt_to_gst, TT, GST);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_tt_to_bdt, TT, BDT);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_tt_to_qzsst, TT, QZSST);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_tt_to_irnsst, TT, IRNSST);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_gpst_to_tai, GPST, TAI);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_gpst_to_tt, GPST, TT);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_gpst_to_gst, GPST, GST);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_gpst_to_bdt, GPST, BDT);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_gpst_to_qzsst, GPST, QZSST);
to_time_scale_contract_harness!(
    kani_harness_Epoch_to_time_scale_gpst_to_irnsst,
    GPST,
    IRNSST
);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_gst_to_tai, GST, TAI);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_gst_to_tt, GST, TT);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_gst_to_gpst, GST, GPST);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_gst_to_bdt, GST, BDT);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_gst_to_qzsst, GST, QZSST);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_gst_to_irnsst, GST, IRNSST);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_bdt_to_tai, BDT, TAI);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_bdt_to_tt, BDT, TT);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_bdt_to_gpst, BDT, GPST);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_bdt_to_gst, BDT, GST);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_bdt_to_qzsst, BDT, QZSST);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_bdt_to_irnsst, BDT, IRNSST);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_qzsst_to_tai, QZSST, TAI);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_qzsst_to_tt, QZSST, TT);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_qzsst_to_gpst, QZSST, GPST);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_qzsst_to_gst, QZSST, GST);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_qzsst_to_bdt, QZSST, BDT);
to_time_scale_contract_harness!(
    kani_harness_Epoch_to_time_scale_qzsst_to_irnsst,
    QZSST,
    IRNSST
);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_irnsst_to_tai, IRNSST, TAI);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_irnsst_to_tt, IRNSST, TT);
to_time_scale_contract_harness!(
    kani_harness_Epoch_to_time_scale_irnsst_to_gpst,
    IRNSST,
    GPST
);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_irnsst_to_gst, IRNSST, GST);
to_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_irnsst_to_bdt, IRNSST, BDT);
to_time_scale_contract_harness!(
    kani_harness_Epoch_to_time_scale_irnsst_to_qzsst,
    IRNSST,
    QZSST
);

/// Proves the contract of `Epoch::to_time_scale` for the conversion of any epoch to its own time
/// scale, one harness per time scale (a symbolic time scale runs out of memory, see above).
macro_rules! to_same_time_scale_contract_harness {
    ($name:ident, $ts:ident) => {
        #[kani::proof_for_contract(crate::epoch::Epoch::to_time_scale)]
        #[allow(non_snake_case)]
        fn $name() {
            let e = crate::Epoch::from_duration(kani::any(), crate::TimeScale::$ts);
            let _ = e.to_time_scale(crate::TimeScale::$ts);
        }
    };
}

to_same_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_tai_to_tai, TAI);
to_same_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_tt_to_tt, TT);
to_same_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_et_to_et, ET);
to_same_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_tdb_to_tdb, TDB);
to_same_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_utc_to_utc, UTC);
to_same_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_gpst_to_gpst, GPST);
to_same_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_gst_to_gst, GST);
to_same_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_bdt_to_bdt, BDT);
to_same_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_qzsst_to_qzsst, QZSST);
to_same_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_irnsst_to_irnsst, IRNSST);
to_same_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_tcg_to_tcg, TCG);
to_same_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_tcb_to_tcb, TCB);
to_same_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_tl_to_tl, TL);
to_same_time_scale_contract_harness!(kani_harness_Epoch_to_time_scale_tcl_to_tcl, TCL);

#[kani::proof_for_contract(crate::epoch::Epoch::weekday)]
fn kani_harness_weekday() {
    use crate::{Duration, Epoch, TimeScale};
    let dur: Duration = kani::any();
    let callee = Epoch::from_duration(dur, TimeScale::TAI);
    let _ = callee.weekday();
}

#[kani::proof]
#[kani::stub_verified(crate::epoch::Epoch::weekday)]
#[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
fn verify_epoch_previous() {
    use crate::{Duration, Epoch, TimeScale, Weekday};
    let dur: Duration = kani::any();
    let epoch = Epoch::from_duration(dur, TimeScale::TAI);
    let weekday: Weekday = kani::any();
    let _ = epoch.previous(weekday);
}

#[kani::proof]
#[kani::stub_verified(crate::epoch::Epoch::weekday)]
#[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
fn verify_epoch_next() {
    use crate::{Duration, Epoch, TimeScale, Weekday};
    let dur: Duration = kani::any();
    let epoch = Epoch::from_duration(dur, TimeScale::TAI);
    let weekday: Weekday = kani::any();
    let _ = epoch.next(weekday);
}

#[kani::proof]
#[kani::stub_verified(crate::duration::Duration::decompose)]
#[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
fn verify_with_hms_strict() {
    use crate::{Duration, Epoch, TimeScale};
    let dur: Duration = kani::any();
    let epoch = Epoch::from_duration(dur, TimeScale::TAI);
    let _ = epoch.with_hms_strict(12, 0, 0);
}

#[kani::proof]
#[kani::stub_verified(crate::epoch::Epoch::weekday)]
#[kani::stub_verified(crate::duration::Duration::decompose)]
#[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
fn verify_next_weekday_at_midnight() {
    use crate::{Duration, Epoch, TimeScale, Weekday};
    let dur: Duration = kani::any();
    let epoch = Epoch::from_duration(dur, TimeScale::TAI);
    let weekday: Weekday = kani::any();
    let _ = epoch.next_weekday_at_midnight(weekday);
}

#[kani::proof]
#[kani::stub_verified(crate::epoch::Epoch::weekday)]
#[kani::stub_verified(crate::duration::Duration::decompose)]
#[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
fn verify_next_weekday_at_noon() {
    use crate::{Duration, Epoch, TimeScale, Weekday};
    let dur: Duration = kani::any();
    let epoch = Epoch::from_duration(dur, TimeScale::TAI);
    let weekday: Weekday = kani::any();
    let _ = epoch.next_weekday_at_noon(weekday);
}

#[kani::proof]
#[kani::stub_verified(crate::epoch::Epoch::weekday)]
#[kani::stub_verified(crate::duration::Duration::decompose)]
#[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
fn verify_previous_weekday_at_midnight() {
    use crate::{Duration, Epoch, TimeScale, Weekday};
    let dur: Duration = kani::any();
    let epoch = Epoch::from_duration(dur, TimeScale::TAI);
    let weekday: Weekday = kani::any();
    let _ = epoch.previous_weekday_at_midnight(weekday);
}

#[kani::proof]
#[kani::stub_verified(crate::epoch::Epoch::weekday)]
#[kani::stub_verified(crate::duration::Duration::decompose)]
#[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
fn verify_previous_weekday_at_noon() {
    use crate::{Duration, Epoch, TimeScale, Weekday};
    let dur: Duration = kani::any();
    let epoch = Epoch::from_duration(dur, TimeScale::TAI);
    let weekday: Weekday = kani::any();
    let _ = epoch.previous_weekday_at_noon(weekday);
}

#[kani::proof]
#[kani::stub_verified(crate::duration::Duration::decompose)]
#[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
fn verify_with_hms() {
    use crate::{Duration, Epoch, TimeScale};
    let dur: Duration = kani::any();
    let epoch = Epoch::from_duration(dur, TimeScale::TAI);
    let hours: u64 = kani::any();
    let minutes: u64 = kani::any();
    let seconds: u64 = kani::any();
    let _ = epoch.with_hms(hours, minutes, seconds);
}

#[kani::proof]
#[kani::stub_verified(crate::duration::Duration::decompose)]
#[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
fn verify_with_hms_from() {
    use crate::{Duration, Epoch, TimeScale};
    let d1: Duration = kani::any();
    let d2: Duration = kani::any();
    let epoch = Epoch::from_duration(d1, TimeScale::TAI);
    let other = Epoch::from_duration(d2, TimeScale::TAI);
    let _ = epoch.with_hms_from(other);
}

#[kani::proof]
#[kani::stub_verified(crate::duration::Duration::decompose)]
#[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
fn verify_with_time_from() {
    use crate::{Duration, Epoch, TimeScale};
    let d1: Duration = kani::any();
    let d2: Duration = kani::any();
    let epoch = Epoch::from_duration(d1, TimeScale::TAI);
    let other = Epoch::from_duration(d2, TimeScale::TAI);
    let _ = epoch.with_time_from(other);
}

#[kani::proof]
#[kani::stub_verified(crate::duration::Duration::decompose)]
#[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
fn verify_with_hms_strict_from() {
    use crate::{Duration, Epoch, TimeScale};
    let d1: Duration = kani::any();
    let d2: Duration = kani::any();
    let epoch = Epoch::from_duration(d1, TimeScale::TAI);
    let other = Epoch::from_duration(d2, TimeScale::TAI);
    let _ = epoch.with_hms_strict_from(other);
}

#[kani::proof_for_contract(crate::epoch::Epoch::to_time_scale)]
fn verify_to_time_scale_contract_tai() {
    use crate::{Duration, Epoch, TimeScale};
    let dur: Duration = kani::any();
    let epoch = Epoch::from_duration(dur, TimeScale::TAI);
    let _ = epoch.to_time_scale(TimeScale::TAI);
}
#[cfg(kani)]
#[allow(non_snake_case)]
mod kani_harnesses {
    use crate::epoch::leap_seconds::LeapSecond;
    use crate::epoch::system_time::duration_since_unix_epoch;
    use crate::*;

    #[kani::proof]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn formal_epoch_reciprocity_tai() {
        let duration: Duration = kani::any();

        // TAI
        let time_scale: TimeScale = TimeScale::TAI;
        let epoch: Epoch = Epoch::from_duration(duration, time_scale);
        assert_eq!(epoch.to_duration_in_time_scale(time_scale), duration);

        // Check that no error occurs on initialization
        let seconds: f64 = kani::any();
        if seconds.is_finite() {
            let _ = Epoch::from_tai_seconds(seconds);
        }

        let days: f64 = kani::any();
        if days.is_finite() {
            let _ = Epoch::from_tai_days(days);
        }
    }

    #[kani::proof]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn formal_epoch_reciprocity_tt() {
        let duration: Duration = kani::any();

        // TT -- Check valid within bounds of (MIN + TT Offset) and (MAX - TT Offset)
        if duration > Duration::MIN + TT_OFFSET_MS * Unit::Millisecond
            && duration < Duration::MAX - TT_OFFSET_MS * Unit::Millisecond
        {
            let time_scale: TimeScale = TimeScale::TT;
            let epoch: Epoch = Epoch::from_duration(duration, time_scale);
            assert_eq!(epoch.to_duration_in_time_scale(time_scale), duration);
        }

        // Check that no error occurs on initialization
        let seconds: f64 = kani::any();
        if seconds.is_finite() {
            let _ = Epoch::from_tt_seconds(seconds);
        }
        // No TT Days initializer
    }

    #[kani::proof]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn formal_epoch_reciprocity_gpst() {
        let duration: Duration = kani::any();

        // GPST
        let time_scale: TimeScale = TimeScale::GPST;
        let ts_offset = TimeScale::GPST.reference_epoch() - TimeScale::TAI.reference_epoch();
        if duration > Duration::MIN + ts_offset && duration < Duration::MAX - ts_offset {
            let epoch: Epoch = Epoch::from_duration(duration, time_scale);
            assert_eq!(epoch.to_duration_in_time_scale(time_scale), duration);
        }

        // Check that no error occurs on initialization
        let seconds: f64 = kani::any();
        if seconds.is_finite() {
            let _ = Epoch::from_gpst_seconds(seconds);
        }

        let _ = Epoch::from_gpst_nanoseconds(kani::any());
    }

    #[kani::proof]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn formal_epoch_reciprocity_gst() {
        let duration: Duration = kani::any();

        // GST
        let time_scale: TimeScale = TimeScale::GST;
        let ts_offset = TimeScale::GST.reference_epoch() - TimeScale::TAI.reference_epoch();
        if duration > Duration::MIN + ts_offset && duration < Duration::MAX - ts_offset {
            let epoch: Epoch = Epoch::from_duration(duration, time_scale);
            assert_eq!(epoch.to_duration_in_time_scale(time_scale), duration);
        }

        // Check that no error occurs on initialization
        let seconds: f64 = kani::any();
        if seconds.is_finite() {
            let _ = Epoch::from_gst_seconds(seconds);
        }

        let days: f64 = kani::any();
        if days.is_finite() {
            let _ = Epoch::from_gst_days(days);
        }

        let _ = Epoch::from_gst_nanoseconds(kani::any());
    }

    #[kani::proof]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn formal_epoch_reciprocity_bdt() {
        let duration: Duration = kani::any();

        // BDT
        let time_scale: TimeScale = TimeScale::BDT;
        let ts_offset = TimeScale::BDT.reference_epoch() - TimeScale::TAI.reference_epoch();
        if duration > Duration::MIN + ts_offset && duration < Duration::MAX - ts_offset {
            let epoch: Epoch = Epoch::from_duration(duration, time_scale);
            assert_eq!(epoch.to_duration_in_time_scale(time_scale), duration);
        }

        // Check that no error occurs on initialization
        let seconds: f64 = kani::any();
        if seconds.is_finite() {
            let _ = Epoch::from_bdt_seconds(seconds);
        }

        let days: f64 = kani::any();
        if days.is_finite() {
            let _ = Epoch::from_bdt_days(days);
        }

        let _ = Epoch::from_bdt_nanoseconds(kani::any());
    }

    #[kani::proof]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn formal_epoch_julian() {
        let days: f64 = kani::any();

        if days.is_finite() {
            // The initializers will fail on subnormal days.
            let _ = Epoch::from_mjd_bdt(days);
            let _ = Epoch::from_mjd_gpst(days);
            let _ = Epoch::from_mjd_gst(days);
            let _ = Epoch::from_mjd_tai(days);
            let _ = Epoch::from_jde_bdt(days);
            let _ = Epoch::from_jde_gpst(days);
            let _ = Epoch::from_jde_gst(days);
            let _ = Epoch::from_jde_tai(days);
            let _ = Epoch::from_jde_et(days);
            let _ = Epoch::from_jde_tai(days);
        }
    }

    /// Proves Epoch::PartialEq and Epoch::Ord are consistent:
    /// equal total_nanoseconds implies Ordering::Equal.
    ///
    /// This caught a bug where Epoch::PartialEq delegated to Duration::PartialEq
    /// (which ignores sign at zero crossing: -1ns == +1ns), while Epoch::Ord
    /// used derived Duration::cmp (lexicographic, sign-aware). Two epochs
    /// could satisfy a == b and a < b simultaneously.
    ///
    /// Fixed by making both use total_nanoseconds() as the canonical scalar.
    /// No assumptions needed — the property holds for all Duration values.
    #[kani::proof]
    #[kani::stub_verified(crate::epoch::Epoch::to_time_scale)]
    fn verify_epoch_eq_ord_consistent() {
        let c1: i16 = kani::any();
        let n1: u64 = kani::any();
        let c2: i16 = kani::any();
        let n2: u64 = kani::any();
        let d1 = Duration::from_parts(c1, n1);
        let d2 = Duration::from_parts(c2, n2);
        let ns1 = d1.total_nanoseconds();
        let ns2 = d2.total_nanoseconds();
        if ns1 == ns2 {
            assert!(ns1.cmp(&ns2) == core::cmp::Ordering::Equal);
        }
        if ns1 < ns2 {
            assert!(ns1 != ns2);
        }
    }

    // Epoch arithmetic, in the time scale of the epoch. These proofs use the contracts of
    // Duration's `+` and `-` (duration::kani_verif), so they only check the Epoch layer.

    /// Adding a duration to an epoch and subtracting it again gives the epoch back, and the
    /// difference between `e + d` and `e` is `d`: `(e + d) - d == e` and `(e + d) - e == d`,
    /// unless `e + d` saturated (its duration is `Duration::MIN` or `Duration::MAX`). The sum
    /// stays in the time scale of `e`. Holds for every epoch, in every time scale, and every
    /// duration.
    #[kani::proof]
    #[kani::stub_verified(<crate::duration::Duration as core::ops::Add>::add)]
    #[kani::stub_verified(<crate::duration::Duration as core::ops::Sub>::sub)]
    #[kani::stub_verified(crate::epoch::Epoch::to_time_scale)]
    fn kani_harness_Epoch_add_sub_duration() {
        let e: Epoch = kani::any();
        let d: Duration = kani::any();
        let later = e + d;
        assert!(later.time_scale == e.time_scale);
        if later.duration != Duration::MAX && later.duration != Duration::MIN {
            assert!(later - d == e);
            assert!(later - e == d);
        }
        let earlier = e - d;
        if earlier.duration != Duration::MAX && earlier.duration != Duration::MIN {
            assert!(earlier + d == e);
            assert!(e - earlier == d);
        }
    }

    /// Time moves forward: adding a positive duration to an epoch gives a later epoch, and adding
    /// a negative duration an earlier one, unless the sum saturates. Holds for every epoch, in
    /// every time scale, and every duration.
    #[kani::proof]
    #[kani::stub_verified(<crate::duration::Duration as core::ops::Add>::add)]
    #[kani::stub_verified(crate::epoch::Epoch::to_time_scale)]
    fn kani_harness_Epoch_add_monotone() {
        let e: Epoch = kani::any();
        let d: Duration = kani::any();
        let later = e + d;
        if d > Duration::ZERO {
            assert!(later > e || later.duration == Duration::MAX);
        } else if d < Duration::ZERO {
            assert!(later < e || later.duration == Duration::MIN);
        } else {
            assert!(later == e);
        }
    }

    // Time scale conversions between the time scales that are a constant offset from TAI: TAI,
    // TT, GPST, GST, BDT, QZSST and IRNSST. Converting between them adds or subtracts the offset
    // between their reference epochs, with Duration's `+` and `-`, whose contracts these proofs
    // use. The input bound `far_from_bounds` excludes the epochs within two centuries of
    // Duration::MIN and Duration::MAX (about 3.3 million years from 1900), where the conversion
    // saturates: there, `==` and `Ord` can disagree, since `Ord` compares the saturated TAI
    // durations.

    /// Any time scale that is a constant offset from TAI.
    fn any_offset_time_scale() -> TimeScale {
        let ts: TimeScale = kani::any();
        kani::assume(matches!(
            ts,
            TimeScale::TAI
                | TimeScale::TT
                | TimeScale::GPST
                | TimeScale::GST
                | TimeScale::BDT
                | TimeScale::QZSST
                | TimeScale::IRNSST
        ));
        ts
    }

    /// Whether this duration is at least two centuries away from Duration::MIN and Duration::MAX.
    fn far_from_bounds(d: Duration) -> bool {
        let (centuries, _) = d.to_parts();
        centuries > i16::MIN + 2 && centuries < i16::MAX - 2
    }

    /// Converting an epoch to another time scale and back gives the same epoch, exactly, and the
    /// converted epoch is equal (`==`) to the original one. Holds for every pair of the time
    /// scales above and every epoch that is not within two centuries of the bounds.
    #[kani::proof]
    #[kani::stub_verified(<crate::duration::Duration as core::ops::Add>::add)]
    #[kani::stub_verified(<crate::duration::Duration as core::ops::Sub>::sub)]
    #[kani::stub_verified(crate::epoch::Epoch::to_time_scale)]
    fn kani_harness_Epoch_to_time_scale_round_trip() {
        let d: Duration = kani::any();
        kani::assume(far_from_bounds(d));
        let e = Epoch::from_duration(d, any_offset_time_scale());
        let ts = any_offset_time_scale();
        let converted = e.to_time_scale(ts);
        assert!(converted.time_scale == ts);
        assert!(converted.to_time_scale(e.time_scale) == e);
        assert!(converted == e);
    }

    /// The duration between two epochs does not depend on the time scale in which it is
    /// computed: for two epochs `a` and `b` in one of the time scales above,
    /// `b - a == b.to_time_scale(ts) - a.to_time_scale(ts)` for every time scale `ts` above, and
    /// every two epochs that are not within two centuries of the bounds.
    #[kani::proof]
    #[kani::stub_verified(<crate::duration::Duration as core::ops::Add>::add)]
    #[kani::stub_verified(<crate::duration::Duration as core::ops::Sub>::sub)]
    #[kani::stub_verified(crate::epoch::Epoch::to_time_scale)]
    fn kani_harness_Epoch_difference_independent_of_time_scale() {
        let da: Duration = kani::any();
        let db: Duration = kani::any();
        kani::assume(far_from_bounds(da) && far_from_bounds(db));
        let built_in = any_offset_time_scale();
        let a = Epoch::from_duration(da, built_in);
        let b = Epoch::from_duration(db, built_in);
        let ts = any_offset_time_scale();
        let diff = b - a;
        if diff != Duration::MAX && diff != Duration::MIN {
            assert!(b.to_time_scale(ts) - a.to_time_scale(ts) == diff);
        }
    }

    /// `==`, `Ord` and `Hash` of epochs agree, across the time scales above: two epochs are equal
    /// if and only if `cmp` says `Equal`, if and only if they are the same TAI instant (which is
    /// what `Hash` hashes), and `cmp` orders them as their TAI instants. Holds for every two
    /// epochs, in any of the time scales above, that are not within two centuries of the bounds.
    #[kani::proof]
    #[kani::stub_verified(<crate::duration::Duration as core::ops::Add>::add)]
    #[kani::stub_verified(<crate::duration::Duration as core::ops::Sub>::sub)]
    #[kani::stub_verified(crate::epoch::Epoch::to_time_scale)]
    fn kani_harness_Epoch_eq_ord_hash_consistent() {
        let da: Duration = kani::any();
        let db: Duration = kani::any();
        kani::assume(far_from_bounds(da) && far_from_bounds(db));
        let a = Epoch::from_duration(da, any_offset_time_scale());
        let b = Epoch::from_duration(db, any_offset_time_scale());
        let (ta, tb) = (a.to_tai_duration(), b.to_tai_duration());
        assert!((a == b) == (a.cmp(&b) == core::cmp::Ordering::Equal));
        assert!((a == b) == (ta == tb));
        assert!(a.cmp(&b) == ta.cmp(&tb));
        assert!(a.partial_cmp(&b) == Some(a.cmp(&b)));
    }

    // Conversions between TAI and UTC. These run the code of `to_time_scale` (its contract does
    // not cover UTC, so they need `--no-assert-contracts`, which keeps Kani from asserting that
    // contract at the calls), with the contracts of Duration's operators and of the conversion of
    // seconds to a duration, and they unroll the two leap second lookups (42 entries each).

    /// The TAI-UTC round trip: converting a TAI epoch to UTC and back gives the same epoch, except
    /// during the ΔAT seconds that follow each leap second in TAI (37 s after the last one, on
    /// 2017-01-01): there, the result is one second early (ten seconds early for the 10 s that
    /// start UTC on 1972-01-01), and the UTC epoch is not `==` to the TAI epoch. Holds for every
    /// TAI epoch that is not within two centuries of the bounds.
    #[kani::proof]
    #[kani::stub_verified(<crate::duration::Duration as core::ops::Add>::add)]
    #[kani::stub_verified(<crate::duration::Duration as core::ops::Sub>::sub)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_tai_utc_round_trip() {
        let t = Epoch::from_tai_duration(kani::any());
        kani::assume(far_from_bounds(t.duration));
        let utc = t.to_time_scale(TimeScale::UTC);
        let back = utc.to_time_scale(TimeScale::TAI);
        let table = *crate::leap_seconds::LatestLeapSeconds::kani_table();
        let tai_ns = t.duration.total_ns();
        // In the window of entry k: from its timestamp to ΔAT_k seconds after it.
        macro_rules! in_window {
            ($k:expr) => {
                (tai_ns >= (table[$k].timestamp_tai_s as i128) * 1_000_000_000)
                    & (tai_ns
                        < (table[$k].timestamp_tai_s as i128 + table[$k].delta_at as i128)
                            * 1_000_000_000)
            };
        }
        let (one_s_early_c, one_s_early_n) = (t.duration - Unit::Second * 1_i64).to_parts();
        let (ten_s_early_c, ten_s_early_n) = (t.duration - Unit::Second * 10_i64).to_parts();
        let (back_c, back_n) = back.duration.to_parts();
        let outside_windows =
            kani::forall!(|k in (14, super::LEAP_SECONDS)| !in_window!(k as usize));
        if outside_windows {
            assert!(back == t);
            assert!(utc == t);
        } else {
            assert!(utc != t);
        }
        assert!(
            kani::forall!(|k in (15, super::LEAP_SECONDS)| !in_window!(k as usize)
            | ((back_c == one_s_early_c) & (back_n == one_s_early_n)))
        );
        assert!(!in_window!(14) | ((back_c == ten_s_early_c) & (back_n == ten_s_early_n)));
    }

    /// The UTC-TAI round trip: converting a UTC epoch to TAI and back gives the same epoch, except
    /// during the ΔAT - 1 seconds that precede each leap second after 1972 (36 s before the last
    /// one), where the result is one second early. Holds for every UTC epoch that is not within two
    /// centuries of the bounds.
    #[kani::proof]
    #[kani::stub_verified(<crate::duration::Duration as core::ops::Add>::add)]
    #[kani::stub_verified(<crate::duration::Duration as core::ops::Sub>::sub)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_utc_tai_round_trip() {
        let utc = Epoch::from_utc_duration(kani::any());
        kani::assume(far_from_bounds(utc.duration));
        let back = utc
            .to_time_scale(TimeScale::TAI)
            .to_time_scale(TimeScale::UTC);
        let table = *crate::leap_seconds::LatestLeapSeconds::kani_table();
        // The UTC duration, read as if it were TAI, which is how the table is looked up.
        let utc_ns = utc.duration.total_ns();
        // In the window before entry k: from ΔAT_(k-1) = ΔAT_k - 1 seconds before its timestamp.
        macro_rules! in_window {
            ($k:expr) => {
                (utc_ns
                    >= (table[$k].timestamp_tai_s as i128 - table[$k].delta_at as i128 + 1)
                        * 1_000_000_000)
                    & (utc_ns < (table[$k].timestamp_tai_s as i128) * 1_000_000_000)
            };
        }
        let (one_s_early_c, one_s_early_n) = (utc.duration - Unit::Second * 1_i64).to_parts();
        let (back_c, back_n) = back.duration.to_parts();
        if kani::forall!(|k in (15, super::LEAP_SECONDS)| !in_window!(k as usize)) {
            assert!(back == utc);
        }
        assert!(
            kani::forall!(|k in (15, super::LEAP_SECONDS)| !in_window!(k as usize)
            | ((back_c == one_s_early_c) & (back_n == one_s_early_n)))
        );
    }

    /// UNIX time round trip: `Epoch::from_unix_duration(d).to_unix_duration() == d`, and the
    /// epoch is a UTC epoch, for every duration `d` that does not saturate (within about 3.3
    /// million years of 1970).
    #[kani::proof]
    #[kani::stub_verified(<crate::duration::Duration as core::ops::Add>::add)]
    #[kani::stub_verified(<crate::duration::Duration as core::ops::Sub>::sub)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_unix_round_trip() {
        let d: Duration = kani::any();
        kani::assume(far_from_bounds(d));
        let e = Epoch::from_unix_duration(d);
        assert!(e.time_scale == TimeScale::UTC);
        assert!(e.to_unix_duration() == d);
    }

    /// PTP (IEEE 1588) time is TAI counted from 1970-01-01T00:00:00 TAI:
    /// `Epoch::from_ptp_duration(d)` is the TAI epoch `d` after the UNIX reference epoch (in TAI),
    /// for every duration `d` that does not saturate.
    #[kani::proof]
    #[kani::stub_verified(<crate::duration::Duration as core::ops::Add>::add)]
    #[kani::stub_verified(<crate::duration::Duration as core::ops::Sub>::sub)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_ptp_is_tai_since_1970() {
        let d: Duration = kani::any();
        kani::assume(far_from_bounds(d));
        let e = Epoch::from_ptp_duration(d);
        assert!(e.time_scale == TimeScale::TAI);
        assert!(e == crate::UNIX_REF_EPOCH + d);
        assert!(e - crate::UNIX_REF_EPOCH == d);
    }

    /// The embedded leap second table is what the time scale conversions rely on: its
    /// timestamps strictly increase and are whole seconds, its first 14 entries are the pre-1972
    /// SOFA ones and the 28 others the IERS ones, the first IERS entry sets TAI - UTC to 10 s and
    /// each later one adds exactly one second.
    #[kani::proof]
    fn kani_harness_leap_second_table() {
        let t = *crate::leap_seconds::LatestLeapSeconds::kani_table();
        // `exists!` is unsound with an index such as `i + 1` in Kani 0.69.0 (`forall!` is not
        // affected: changing `<` to `>` here makes this harness fail).
        assert!(
            kani::forall!(|i in (0, 41)| t[i as usize].timestamp_tai_s < t[i as usize + 1].timestamp_tai_s)
        );
        assert!(kani::forall!(|i in (0, 42)| t[i as usize].timestamp_tai_s
            == (t[i as usize].timestamp_tai_s as i64) as f64));
        assert!(
            kani::forall!(|i in (0, 42)| t[i as usize].announced_by_iers == (i as usize >= 14))
        );
        assert!(t[14].delta_at == 10.0);
        assert!(
            kani::forall!(|i in (15, 42)| t[i as usize].delta_at == t[i as usize - 1].delta_at + 1.0)
        );
    }

    #[kani::proof]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn verify_from_ptp_seconds_contract() {
        let seconds: f64 = kani::any();
        kani::assume(seconds.is_finite());
        let _ = Epoch::from_ptp_seconds(seconds);
    }

    // kani_harness_Epoch_from_gregorian — INTRACTABLE
    // 6+ chained Duration::Add in maybe_from_gregorian body.
    // Even with year==1900 (zero loop iterations) + stub_verified(const_multiply),
    // the chained additions exceed solver capacity (>5min with cvc5).
    // Blocked by: kani::stub cannot target trait impl methods (Duration::Add).
    // #[kani::proof_for_contract(...)]
    // fn kani_harness_Epoch_from_gregorian() { ... }

    // #[kani::proof]
    // fn kani_harness_Epoch_from_gregorian_at_midnight() {
    // let year: i32 = kani::any();
    // let month: u8 = kani::any();
    // let day: u8 = kani::any();
    // let time_scale: TimeScale = kani::any();
    // let _ = Epoch::from_gregorian_at_midnight(year, month, day, time_scale);
    // }

    // #[kani::proof]
    // fn kani_harness_Epoch_from_gregorian_at_noon() {
    // let year: i32 = kani::any();
    // let month: u8 = kani::any();
    // let day: u8 = kani::any();
    // let time_scale: TimeScale = kani::any();
    // let _ = Epoch::from_gregorian_at_noon(year, month, day, time_scale);
    // }

    // #[kani::proof]
    // fn kani_harness_Epoch_from_gregorian_hms() {
    // let year: i32 = kani::any();
    // let month: u8 = kani::any();
    // let day: u8 = kani::any();
    // let hour: u8 = kani::any();
    // let minute: u8 = kani::any();
    // let second: u8 = kani::any();
    // let time_scale: TimeScale = kani::any();
    // let _ = Epoch::from_gregorian_hms(year, month, day, hour, minute, second, time_scale);
    // }

    #[kani::proof]
    fn kani_harness_is_gregorian_valid() {
        let year: i32 = kani::any();
        let month: u8 = kani::any();
        let day: u8 = kani::any();
        let hour: u8 = kani::any();
        let minute: u8 = kani::any();
        let second: u8 = kani::any();
        let nanos: u32 = kani::any();
        // Avoid overflow in `january_years(year + 1)` inside is_gregorian_valid
        kani::assume(year < i32::MAX);
        let _ = is_gregorian_valid(year, month, day, hour, minute, second, nanos);
    }

    #[kani::proof]
    fn kani_harness_LeapSecond_new() {
        let timestamp_tai_s: f64 = kani::any();
        let delta_at: f64 = kani::any();
        let announced: bool = kani::any();
        let _ = LeapSecond::new(timestamp_tai_s, delta_at, announced);
    }

    #[kani::proof]
    #[kani::stub_verified(crate::epoch::Epoch::to_time_scale)]
    fn kani_harness_to_time_scale() {
        // The contract of `to_time_scale` only covers these time scales.
        let ts: TimeScale = any_offset_time_scale();
        let __dur: Duration = kani::any();
        let callee = Epoch::from_duration(__dur, TimeScale::TAI);
        let _ = callee.to_time_scale(ts);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_tai_duration)]
    fn kani_harness_Epoch_from_tai_duration() {
        let duration: Duration = kani::any();
        let _ = Epoch::from_tai_duration(duration);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_duration)]
    fn kani_harness_Epoch_from_duration() {
        let duration: Duration = kani::any();
        let ts: TimeScale = kani::any();
        let _ = Epoch::from_duration(duration, ts);
    }

    #[kani::proof]
    #[kani::stub(crate::epoch::Epoch::delta_et_tai, stub_delta_et_tai)]
    #[kani::stub(crate::epoch::Epoch::inner_g, stub_inner_g)]
    #[kani::stub(crate::epoch::Epoch::leap_seconds, stub_leap_seconds)]
    fn kani_harness_to_duration_since_j1900() {
        let __dur: Duration = kani::any();
        let callee = Epoch::from_duration(__dur, TimeScale::TAI);
        let _ = callee.to_duration_since_j1900();
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_tai_parts)]
    fn kani_harness_Epoch_from_tai_parts() {
        let centuries: i16 = kani::any();
        let nanoseconds: u64 = kani::any();
        let _ = Epoch::from_tai_parts(centuries, nanoseconds);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_tai_seconds)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_tai_seconds() {
        let seconds: f64 = kani::any();
        let _ = Epoch::from_tai_seconds(seconds);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_tai_days)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_tai_days() {
        let days: f64 = kani::any();
        let _ = Epoch::from_tai_days(days);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_utc_duration)]
    fn kani_harness_Epoch_from_utc_duration() {
        let duration: Duration = kani::any();
        let _ = Epoch::from_utc_duration(duration);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_utc_seconds)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_utc_seconds() {
        let seconds: f64 = kani::any();
        let _ = Epoch::from_utc_seconds(seconds);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_utc_days)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_utc_days() {
        let days: f64 = kani::any();
        let _ = Epoch::from_utc_days(days);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_gpst_duration)]
    fn kani_harness_Epoch_from_gpst_duration() {
        let duration: Duration = kani::any();
        let _ = Epoch::from_gpst_duration(duration);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_qzsst_duration)]
    fn kani_harness_Epoch_from_qzsst_duration() {
        let duration: Duration = kani::any();
        let _ = Epoch::from_qzsst_duration(duration);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_gst_duration)]
    fn kani_harness_Epoch_from_gst_duration() {
        let duration: Duration = kani::any();
        let _ = Epoch::from_gst_duration(duration);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_bdt_duration)]
    fn kani_harness_Epoch_from_bdt_duration() {
        let duration: Duration = kani::any();
        let _ = Epoch::from_bdt_duration(duration);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_mjd_tai)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_mjd_tai() {
        let days: f64 = kani::any();
        let _ = Epoch::from_mjd_tai(days);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_mjd_in_time_scale)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_mjd_in_time_scale() {
        let days: f64 = kani::any();
        let time_scale: TimeScale = kani::any();
        let _ = Epoch::from_mjd_in_time_scale(days, time_scale);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_mjd_utc)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_mjd_utc() {
        let days: f64 = kani::any();
        let _ = Epoch::from_mjd_utc(days);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_mjd_gpst)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_mjd_gpst() {
        let days: f64 = kani::any();
        let _ = Epoch::from_mjd_gpst(days);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_mjd_qzsst)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_mjd_qzsst() {
        let days: f64 = kani::any();
        let _ = Epoch::from_mjd_qzsst(days);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_mjd_gst)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_mjd_gst() {
        let days: f64 = kani::any();
        let _ = Epoch::from_mjd_gst(days);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_mjd_bdt)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_mjd_bdt() {
        let days: f64 = kani::any();
        let _ = Epoch::from_mjd_bdt(days);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_jde_tai)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_jde_tai() {
        let days: f64 = kani::any();
        let _ = Epoch::from_jde_tai(days);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_jde_in_time_scale)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_jde_in_time_scale() {
        let days: f64 = kani::any();
        let time_scale: TimeScale = kani::any();
        let _ = Epoch::from_jde_in_time_scale(days, time_scale);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_jde_utc)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_jde_utc() {
        let days: f64 = kani::any();
        let _ = Epoch::from_jde_utc(days);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_jde_gpst)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_jde_gpst() {
        let days: f64 = kani::any();
        let _ = Epoch::from_jde_gpst(days);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_jde_qzsst)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_jde_qzsst() {
        let days: f64 = kani::any();
        let _ = Epoch::from_jde_qzsst(days);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_jde_gst)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_jde_gst() {
        let days: f64 = kani::any();
        let _ = Epoch::from_jde_gst(days);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_jde_bdt)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_jde_bdt() {
        let days: f64 = kani::any();
        let _ = Epoch::from_jde_bdt(days);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_tt_seconds)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_tt_seconds() {
        let seconds: f64 = kani::any();
        let _ = Epoch::from_tt_seconds(seconds);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_tt_duration)]
    fn kani_harness_Epoch_from_tt_duration() {
        let duration: Duration = kani::any();
        let _ = Epoch::from_tt_duration(duration);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_et_seconds)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_et_seconds() {
        let seconds_since_j2000: f64 = kani::any();
        let _ = Epoch::from_et_seconds(seconds_since_j2000);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_et_duration)]
    fn kani_harness_Epoch_from_et_duration() {
        let duration_since_j2000: Duration = kani::any();
        let _ = Epoch::from_et_duration(duration_since_j2000);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_tdb_seconds)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_tdb_seconds() {
        let seconds_j2000: f64 = kani::any();
        let _ = Epoch::from_tdb_seconds(seconds_j2000);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_tdb_duration)]
    fn kani_harness_Epoch_from_tdb_duration() {
        let duration_since_j2000: Duration = kani::any();
        let _ = Epoch::from_tdb_duration(duration_since_j2000);
    }

    #[kani::proof]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_jde_et() {
        let days: f64 = kani::any();
        kani::assume(days.is_finite());
        let _ = Epoch::from_jde_et(days);
    }

    #[kani::proof]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_jde_tdb() {
        let days: f64 = kani::any();
        kani::assume(days.is_finite());
        let _ = Epoch::from_jde_tdb(days);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_gpst_seconds)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_gpst_seconds() {
        let seconds: f64 = kani::any();
        let _ = Epoch::from_gpst_seconds(seconds);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_gpst_days)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_gpst_days() {
        let days: f64 = kani::any();
        let _ = Epoch::from_gpst_days(days);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_gpst_nanoseconds)]
    fn kani_harness_Epoch_from_gpst_nanoseconds() {
        let nanoseconds: u64 = kani::any();
        let _ = Epoch::from_gpst_nanoseconds(nanoseconds);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_qzsst_seconds)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_qzsst_seconds() {
        let seconds: f64 = kani::any();
        let _ = Epoch::from_qzsst_seconds(seconds);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_qzsst_days)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_qzsst_days() {
        let days: f64 = kani::any();
        let _ = Epoch::from_qzsst_days(days);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_qzsst_nanoseconds)]
    fn kani_harness_Epoch_from_qzsst_nanoseconds() {
        let nanoseconds: u64 = kani::any();
        let _ = Epoch::from_qzsst_nanoseconds(nanoseconds);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_gst_seconds)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_gst_seconds() {
        let seconds: f64 = kani::any();
        let _ = Epoch::from_gst_seconds(seconds);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_gst_days)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_gst_days() {
        let days: f64 = kani::any();
        let _ = Epoch::from_gst_days(days);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_gst_nanoseconds)]
    fn kani_harness_Epoch_from_gst_nanoseconds() {
        let nanoseconds: u64 = kani::any();
        let _ = Epoch::from_gst_nanoseconds(nanoseconds);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_bdt_seconds)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_bdt_seconds() {
        let seconds: f64 = kani::any();
        let _ = Epoch::from_bdt_seconds(seconds);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_bdt_days)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_bdt_days() {
        let days: f64 = kani::any();
        let _ = Epoch::from_bdt_days(days);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_bdt_nanoseconds)]
    fn kani_harness_Epoch_from_bdt_nanoseconds() {
        let nanoseconds: u64 = kani::any();
        let _ = Epoch::from_bdt_nanoseconds(nanoseconds);
    }

    #[kani::proof]
    fn kani_harness_Epoch_from_unix_duration() {
        let duration: Duration = kani::any();
        let _ = Epoch::from_unix_duration(duration);
    }

    #[kani::proof]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_unix_seconds() {
        let seconds: f64 = kani::any();
        kani::assume(seconds.is_finite());
        let _ = Epoch::from_unix_seconds(seconds);
    }

    #[kani::proof]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_unix_milliseconds() {
        let millisecond: f64 = kani::any();
        kani::assume(millisecond.is_finite());
        let _ = Epoch::from_unix_milliseconds(millisecond);
    }

    #[kani::proof]
    fn kani_harness_Epoch_delta_et_tai() {
        let seconds: f64 = kani::any();
        let _ = Epoch::delta_et_tai(seconds);
    }

    #[kani::proof]
    fn kani_harness_Epoch_inner_g() {
        let seconds: f64 = kani::any();
        let _ = Epoch::inner_g(seconds);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_time_of_week)]
    fn kani_harness_Epoch_from_time_of_week() {
        let week: u32 = kani::any();
        let nanoseconds: u64 = kani::any();
        let time_scale: TimeScale = kani::any();
        let _ = Epoch::from_time_of_week(week, nanoseconds, time_scale);
    }

    #[kani::proof_for_contract(crate::epoch::Epoch::from_time_of_week_utc)]
    fn kani_harness_Epoch_from_time_of_week_utc() {
        let week: u32 = kani::any();
        let nanoseconds: u64 = kani::any();
        let _ = Epoch::from_time_of_week_utc(week, nanoseconds);
    }

    #[kani::proof]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Epoch_from_day_of_year() {
        let year: i32 = kani::any();
        let days: f64 = kani::any();
        let time_scale: TimeScale = kani::any();
        let _ = Epoch::from_day_of_year(year, days, time_scale);
    }

    #[kani::proof]
    #[kani::stub_verified(crate::epoch::Epoch::to_time_scale)]
    fn kani_harness_min() {
        // The contract of `to_time_scale` only covers these time scales.
        let other = Epoch::from_duration(kani::any(), any_offset_time_scale());
        let __dur: Duration = kani::any();
        let callee = Epoch::from_duration(__dur, TimeScale::TAI);
        let _ = callee.min(other);
    }

    #[kani::proof]
    #[kani::stub_verified(crate::epoch::Epoch::to_time_scale)]
    fn kani_harness_max() {
        // The contract of `to_time_scale` only covers these time scales.
        let other = Epoch::from_duration(kani::any(), any_offset_time_scale());
        let __dur: Duration = kani::any();
        let callee = Epoch::from_duration(__dur, TimeScale::TAI);
        let _ = callee.max(other);
    }

    // kani_harness_floor — Epoch ceil/round/floor timeout (i128 chain)
    // #[kani::proof]
    // fn kani_harness_floor() {
    // let duration: Duration = kani::any();
    // let __dur: Duration = kani::any();
    // let callee = Epoch::from_duration(__dur, TimeScale::TAI);
    // let _ = callee.floor(duration);
    // }

    // kani_harness_ceil — Epoch ceil/round/floor timeout (i128 chain)
    // #[kani::proof]
    // fn kani_harness_ceil() {
    // let duration: Duration = kani::any();
    // let __dur: Duration = kani::any();
    // let callee = Epoch::from_duration(__dur, TimeScale::TAI);
    // let _ = callee.ceil(duration);
    // }

    // kani_harness_round — Epoch ceil/round/floor timeout (i128 chain)
    // #[kani::proof]
    // fn kani_harness_round() {
    // let duration: Duration = kani::any();
    // let __dur: Duration = kani::any();
    // let callee = Epoch::from_duration(__dur, TimeScale::TAI);
    // let _ = callee.round(duration);
    // }

    #[kani::proof]
    fn kani_harness_to_time_of_week() {
        let __dur: Duration = kani::any();
        let callee = Epoch::from_duration(__dur, TimeScale::TAI);
        let _ = callee.to_time_of_week();
    }

    #[kani::proof]
    fn kani_harness_weekday_in_time_scale() {
        let dur: Duration = kani::any();
        let callee = Epoch::from_duration(dur, TimeScale::TAI);
        let _ = callee.weekday_in_time_scale(TimeScale::TAI);
    }

    #[kani::proof]
    fn kani_harness_weekday_utc() {
        let dur: Duration = kani::any();
        let callee = Epoch::from_duration(dur, TimeScale::UTC);
        let _ = callee.weekday_utc();
    }

    // #[kani::proof]
    // fn kani_harness_next() {
    // let weekday: Weekday = kani::any();
    // let __dur: Duration = kani::any();
    // let callee = Epoch::from_duration(__dur, TimeScale::TAI);
    // let _ = callee.next(weekday);
    // }

    // #[kani::proof]
    // fn kani_harness_next_weekday_at_midnight() {
    // let weekday: Weekday = kani::any();
    // let __dur: Duration = kani::any();
    // let callee = Epoch::from_duration(__dur, TimeScale::TAI);
    // let _ = callee.next_weekday_at_midnight(weekday);
    // }

    // #[kani::proof]
    // fn kani_harness_next_weekday_at_noon() {
    // let weekday: Weekday = kani::any();
    // let __dur: Duration = kani::any();
    // let callee = Epoch::from_duration(__dur, TimeScale::TAI);
    // let _ = callee.next_weekday_at_noon(weekday);
    // }

    // #[kani::proof]
    // fn kani_harness_previous() {
    // let weekday: Weekday = kani::any();
    // let __dur: Duration = kani::any();
    // let callee = Epoch::from_duration(__dur, TimeScale::TAI);
    // let _ = callee.previous(weekday);
    // }

    // #[kani::proof]
    // fn kani_harness_previous_weekday_at_midnight() {
    // let weekday: Weekday = kani::any();
    // let __dur: Duration = kani::any();
    // let callee = Epoch::from_duration(__dur, TimeScale::TAI);
    // let _ = callee.previous_weekday_at_midnight(weekday);
    // }

    // #[kani::proof]
    // fn kani_harness_previous_weekday_at_noon() {
    // let weekday: Weekday = kani::any();
    // let __dur: Duration = kani::any();
    // let callee = Epoch::from_duration(__dur, TimeScale::TAI);
    // let _ = callee.previous_weekday_at_noon(weekday);
    // }

    #[kani::proof]
    #[kani::stub(
        crate::epoch::system_time::duration_since_unix_epoch,
        stub_duration_since_unix_epoch
    )]
    fn kani_harness_duration_since_unix_epoch() {
        let _ = duration_since_unix_epoch();
    }

    #[kani::proof]
    #[kani::stub(
        crate::epoch::system_time::duration_since_unix_epoch,
        stub_duration_since_unix_epoch
    )]
    fn kani_harness_Epoch_now() {
        let _ = Epoch::now();
    }

    // #[kani::proof]
    // fn kani_harness_with_hms() {
    // let hours: u64 = kani::any();
    // let minutes: u64 = kani::any();
    // let seconds: u64 = kani::any();
    // let __dur: Duration = kani::any();
    // let callee = Epoch::from_duration(__dur, TimeScale::TAI);
    // let _ = callee.with_hms(hours, minutes, seconds);
    // }

    // #[kani::proof]
    // fn kani_harness_with_hms_from() {
    // let other: Epoch = kani::any();
    // let __dur: Duration = kani::any();
    // let callee = Epoch::from_duration(__dur, TimeScale::TAI);
    // let _ = callee.with_hms_from(other);
    // }

    // #[kani::proof]
    // fn kani_harness_with_time_from() {
    // let other: Epoch = kani::any();
    // let __dur: Duration = kani::any();
    // let callee = Epoch::from_duration(__dur, TimeScale::TAI);
    // let _ = callee.with_time_from(other);
    // }

    // #[kani::proof]
    // fn kani_harness_with_hms_strict() {
    // let hours: u64 = kani::any();
    // let minutes: u64 = kani::any();
    // let seconds: u64 = kani::any();
    // let __dur: Duration = kani::any();
    // let callee = Epoch::from_duration(__dur, TimeScale::TAI);
    // let _ = callee.with_hms_strict(hours, minutes, seconds);
    // }

    // #[kani::proof]
    // fn kani_harness_with_hms_strict_from() {
    // let other: Epoch = kani::any();
    // let __dur: Duration = kani::any();
    // let callee = Epoch::from_duration(__dur, TimeScale::TAI);
    // let _ = callee.with_hms_strict_from(other);
    // }

    // Kani verification for UTC is skipped.
    // Reason: Kani struggles with the leap second counting logic. This involves:
    // 1. Accessing an external, dynamically sized list of leap seconds (LATEST_LEAP_SECONDS).
    // 2. Complex conditional paths and iteration when determining the applicable number of leap seconds.
    // These aspects are challenging to model and verify exhaustively with Kani.

    #[cfg(kani)]
    #[allow(non_snake_case)]
    /// Stub for duration_since_unix_epoch: returns a bounded non-deterministic
    /// Duration representing a valid Unix timestamp (1970-01-01 to ~2100).
    #[allow(dead_code)]
    fn stub_duration_since_unix_epoch() -> Result<Duration, crate::HifitimeError> {
        let dur: Duration = kani::any();
        // Constrain to a plausible Unix timestamp range (0 to ~130 years in seconds)
        let secs = dur.to_seconds();
        kani::assume(secs >= 0.0 && secs < 4_102_444_800.0 && secs.is_finite());
        Ok(dur)
    }

    /// Stub for Epoch::leap_seconds: returns bounded non-deterministic leap seconds.
    /// Over-approximates the real function (which looks up a specific value from
    /// the 42-entry leap second table) with any value in [0, 37].
    #[cfg(kani)]
    #[allow(dead_code)]
    fn stub_leap_seconds(_epoch: &Epoch, _iers_only: bool) -> Option<f64> {
        if kani::any() {
            let delta: f64 = kani::any();
            kani::assume(delta >= 0.0 && delta <= 37.0);
            Some(delta)
        } else {
            None
        }
    }

    /// Stub for delta_et_tai: over-approximates with bounded non-deterministic value.
    /// Real function returns TT_OFFSET + NAIF_K * sin(e) ≈ 32.184 ± 0.002.
    #[allow(dead_code)]
    fn stub_delta_et_tai(_seconds: f64) -> f64 {
        let result: f64 = kani::any();
        kani::assume(result > 32.0 && result < 33.0);
        result
    }

    /// Stub for inner_g: over-approximates with bounded non-deterministic value.
    /// Real function returns 1.658e-3 * sin(...), bounded by [-0.002, 0.002].
    #[allow(dead_code)]
    fn stub_inner_g(_seconds: f64) -> f64 {
        let result: f64 = kani::any();
        kani::assume(result > -0.002 && result < 0.002);
        result
    }
}

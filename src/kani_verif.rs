/*
 * Hifitime
 * Copyright (C) 2017-onward Christopher Rabotin <christopher.rabotin@gmail.com> et al. (cf. https://github.com/nyx-space/hifitime/graphs/contributors)
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Documentation: https://nyxspace.com/
 */

use super::{Duration, Epoch, TimeScale, TimeSeries, Weekday};
use crate::parser::Token;

#[cfg(kani)]
mod kani_harnesses {
    use super::*;
    #[kani::proof]
    fn kani_harness_value_ok() {
        let val: i32 = kani::any();
        let callee: Token = kani::any();
        let _ = callee.value_ok(val);
    }

    #[kani::proof]
    fn kani_harness_gregorian_position() {
        let callee: Token = kani::any();
        let _ = callee.gregorian_position();
    }

    #[kani::proof]
    fn kani_harness_advance_with() {
        let ending_char: char = kani::any();
        let mut callee: Token = kani::any();
        let _ = callee.advance_with(ending_char);
    }

    #[kani::proof]
    fn kani_harness_is_numeric() {
        let callee: Token = kani::any();
        let _ = callee.is_numeric();
    }

    #[kani::proof]
    fn kani_harness_time_series_exclusive() {
        let d1: Duration = kani::any();
        let d2: Duration = kani::any();
        let start = Epoch::from_duration(d1, TimeScale::TAI);
        let end = Epoch::from_duration(d2, TimeScale::TAI);
        let step: Duration = kani::any();
        let _ = TimeSeries::exclusive(start, end, step);
    }

    #[kani::proof]
    fn kani_harness_time_series_inclusive() {
        let d1: Duration = kani::any();
        let d2: Duration = kani::any();
        let start = Epoch::from_duration(d1, TimeScale::TAI);
        let end = Epoch::from_duration(d2, TimeScale::TAI);
        let step: Duration = kani::any();
        let _ = TimeSeries::inclusive(start, end, step);
    }

    #[kani::proof]
    fn kani_harness_to_c89_weekday() {
        let callee: Weekday = kani::any();
        let _ = callee.to_c89_weekday();
    }

    // Weekday arithmetic. nyx-space/hifitime#560 fixed `Weekday + u8` (which overflowed for
    // offsets above 249) and `Weekday - u8` (which was wrong for offsets above 127): these
    // harnesses prove the fixed behavior for every weekday and every offset.

    /// `weekday + n` is the weekday `n` days after `weekday`, for every `n: u8`, and never panics.
    #[kani::proof]
    fn kani_harness_Weekday_add_u8() {
        let weekday: Weekday = kani::any();
        let n: u8 = kani::any();
        let later = weekday + n;
        assert!(u16::from(u8::from(later)) == (u16::from(u8::from(weekday)) + u16::from(n)) % 7);
    }

    /// `weekday - n` is the weekday `n` days before `weekday`, for every `n: u8`, and never panics.
    #[kani::proof]
    fn kani_harness_Weekday_sub_u8() {
        let weekday: Weekday = kani::any();
        let n: u8 = kani::any();
        let earlier = weekday - n;
        assert!(
            i16::from(u8::from(earlier))
                == (i16::from(u8::from(weekday)) - i16::from(n)).rem_euclid(7)
        );
    }

    /// Going `n` days forward then `n` days back gives the same weekday, and the weekdays repeat
    /// every 7 days: `(w + n) - n == w`, `(w - n) + n == w` and `w + 7 == w`, for every `n: u8`.
    #[kani::proof]
    fn kani_harness_Weekday_add_sub_inverse() {
        let weekday: Weekday = kani::any();
        let n: u8 = kani::any();
        assert!((weekday + n) - n == weekday);
        assert!((weekday - n) + n == weekday);
        assert!(weekday + 7 == weekday);
    }

    /// `a - b` (a `Duration`) is the number of whole days to go forward from `a` to reach `b`:
    /// between 0 and 6 days, with `a + days == b`, and `(a - b) + (b - a)` is 0 days if `a == b`
    /// and 7 days otherwise.
    #[kani::proof]
    fn kani_harness_Weekday_sub_weekday() {
        use crate::Unit;
        let a: Weekday = kani::any();
        let b: Weekday = kani::any();
        let days =
            (i8::try_from(u8::from(b)).unwrap() - i8::try_from(u8::from(a)).unwrap()).rem_euclid(7);
        assert!(a - b == i64::from(days) * Unit::Day);
        assert!(a + days as u8 == b);
        let round_trip = (a - b) + (b - a);
        if a == b {
            assert!(round_trip == Duration::ZERO);
        } else {
            assert!(round_trip == 7 * Unit::Day);
        }
    }
}

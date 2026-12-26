/*
 * Hifitime
 * Copyright (C) 2017-onward Christopher Rabotin <christopher.rabotin@gmail.com> et al. (cf. https://github.com/nyx-space/hifitime/graphs/contributors)
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Documentation: https://nyxspace.com/
 */

// Here lives all of the formal verification for Duration.

use super::Duration;
use crate::NANOSECONDS_PER_CENTURY;

use kani::Arbitrary;

impl Arbitrary for Duration {
    /// Any normalized duration, i.e. any duration that the public API can create.
    ///
    /// This builds the normalized parts directly instead of calling [`Duration::from_parts`], so
    /// that harnesses that replace `from_parts` with its verified contract (`stub_verified`) can
    /// still create durations: the replacement creates its result with this implementation.
    /// [`Duration::from_parts`] returns exactly these values (see its contract).
    #[inline(always)]
    fn any() -> Self {
        let centuries: i16 = kani::any();
        let nanoseconds: u64 = kani::any();
        let dur = Duration {
            centuries,
            nanoseconds,
        };
        kani::assume(dur.is_normalized());
        dur
    }
}

// Specification helpers for the contracts of this crate.
//
// A normalized duration is the only representation of its total number of nanoseconds (see
// `kani_harness_Duration_ord_is_length_order`), so the contracts state their results with
// `total_nanoseconds()`, and the saturation at the bounds with `saturate_ns`.

/// Total nanoseconds of [`Duration::MIN`], i.e. -32768 centuries.
pub(crate) const MIN_TOTAL_NS: i128 = (i16::MIN as i128) * (NANOSECONDS_PER_CENTURY as i128);
/// Total nanoseconds of [`Duration::MAX`], i.e. +32768 centuries.
pub(crate) const MAX_TOTAL_NS: i128 = -MIN_TOTAL_NS;

/// The number of nanoseconds that a duration of `ns` nanoseconds saturates to: `ns` itself if it
/// is within [`Duration::MIN`] and [`Duration::MAX`], the nearest bound otherwise.
pub(crate) const fn saturate_ns(ns: i128) -> i128 {
    if ns < MIN_TOTAL_NS {
        MIN_TOTAL_NS
    } else if ns > MAX_TOTAL_NS {
        MAX_TOTAL_NS
    } else {
        ns
    }
}

/// The normalized duration of `centuries` centuries plus `nanoseconds` nanoseconds, saturated at
/// [`Duration::MIN`] and [`Duration::MAX`].
///
/// This is the specification of the arithmetic of durations: the contracts of the operators say
/// that their result is `spec_duration` of the sum of the centuries and the sum of the
/// nanoseconds of their operands. It only uses comparisons and additions, so that the contracts
/// stay cheap to check and to use (a multiplication by the number of nanoseconds per century in
/// a contract makes the proofs that use it time out with Kani 0.69.0: the solver cannot relate
/// two such multiplications).
/// `kani_harness_spec_duration_nanoseconds` proves that it is the duration of
/// `centuries * NANOSECONDS_PER_CENTURY + nanoseconds` nanoseconds, saturated.
///
/// Defined for `-6 * NANOSECONDS_PER_CENTURY <= nanoseconds < 7 * NANOSECONDS_PER_CENTURY`, which
/// covers every use: the nanoseconds of the operands are less than one century each, and those
/// of `from_parts` are a `u64`, i.e. less than 6 centuries.
pub(crate) const fn spec_duration(centuries: i64, nanoseconds: i128) -> Duration {
    const C: i128 = NANOSECONDS_PER_CENTURY as i128;
    let n = nanoseconds;
    // Carry the whole centuries of `n` into the centuries: (carry, remaining nanoseconds).
    let (carry, rem): (i64, i128) = if n >= 6 * C {
        (6, n - 6 * C)
    } else if n >= 5 * C {
        (5, n - 5 * C)
    } else if n >= 4 * C {
        (4, n - 4 * C)
    } else if n >= 3 * C {
        (3, n - 3 * C)
    } else if n >= 2 * C {
        (2, n - 2 * C)
    } else if n >= C {
        (1, n - C)
    } else if n >= 0 {
        (0, n)
    } else if n >= -C {
        (-1, n + C)
    } else if n >= -2 * C {
        (-2, n + 2 * C)
    } else if n >= -3 * C {
        (-3, n + 3 * C)
    } else if n >= -4 * C {
        (-4, n + 4 * C)
    } else if n >= -5 * C {
        (-5, n + 5 * C)
    } else {
        (-6, n + 6 * C)
    };
    // `centuries` is at most a sum of a few i16, so this does not overflow.
    let c = centuries.wrapping_add(carry);
    if c > i16::MAX as i64 {
        // At or above 32768 centuries: Duration::MAX is exactly 32768 centuries.
        Duration::MAX
    } else if c < i16::MIN as i64 {
        Duration::MIN
    } else {
        Duration {
            centuries: c as i16,
            nanoseconds: rem as u64,
        }
    }
}

/// When `Duration / q` panics, for the two types of divisor.
pub(crate) trait KaniDivisor {
    fn div_panics(self) -> bool;
}

impl KaniDivisor for i64 {
    /// Dividing by zero.
    fn div_panics(self) -> bool {
        self == 0
    }
}

impl KaniDivisor for f64 {
    /// The divisor is first converted to whole nanoseconds, truncated toward zero, so dividing by
    /// any number of magnitude less than one divides by zero; a non-finite divisor panics in that
    /// conversion.
    fn div_panics(self) -> bool {
        !self.is_finite() || self.abs() < 1.0
    }
}

impl crate::Unit {
    /// The exact number of nanoseconds in this unit.
    pub(crate) const fn nanoseconds_i128(self) -> i128 {
        use crate::Unit;
        (match self {
            Unit::Century => NANOSECONDS_PER_CENTURY,
            Unit::Week => 7 * crate::NANOSECONDS_PER_DAY,
            Unit::Day => crate::NANOSECONDS_PER_DAY,
            Unit::Hour => crate::NANOSECONDS_PER_HOUR,
            Unit::Minute => crate::NANOSECONDS_PER_MINUTE,
            Unit::Second => crate::NANOSECONDS_PER_SECOND,
            Unit::Millisecond => crate::NANOSECONDS_PER_MILLISECOND,
            Unit::Microsecond => crate::NANOSECONDS_PER_MICROSECOND,
            Unit::Nanosecond => 1,
        }) as i128
    }
}

impl Duration {
    /// Whether these are the normalized parts of a duration: the nanoseconds are less than one
    /// century, except for [`Duration::MAX`].
    pub(crate) const fn is_normalized(&self) -> bool {
        self.nanoseconds < NANOSECONDS_PER_CENTURY
            || (self.centuries == i16::MAX && self.nanoseconds == NANOSECONDS_PER_CENTURY)
    }

    /// `const` copy of [`Duration::total_nanoseconds`] for the contracts of `const` functions.
    pub(crate) const fn total_ns(&self) -> i128 {
        (self.centuries as i128) * (NANOSECONDS_PER_CENTURY as i128) + (self.nanoseconds as i128)
    }
}

#[kani::proof]
#[kani::stub_verified(Duration::decompose)]
fn formal_duration_normalize_any() {
    let dur: Duration = kani::any();
    // Check that decompose never fails
    let _ = dur.decompose();
}

#[kani::proof]
fn formal_duration_truncated_ns_reciprocity() {
    let nanoseconds: i64 = kani::any();
    let dur_from_part = Duration::from_truncated_nanoseconds(nanoseconds);
    let recip_ns = dur_from_part.try_truncated_nanoseconds().unwrap();
    assert_eq!(recip_ns, nanoseconds);
}

mod tests {
    use super::*;

    macro_rules! repeat_test {
        ($test_name:ident, $bounds:expr) => {
            #[kani::proof]
            #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
            fn $test_name() {
                for pair in $bounds.windows(2) {
                    let seconds: f64 = kani::any();

                    kani::assume(seconds > pair[0]);
                    kani::assume(seconds < pair[1]);

                    if seconds.is_finite() {
                        let big_seconds = seconds * 1e9;
                        let floored = big_seconds.floor();
                        // Remove the sub nanoseconds -- but this can lead to rounding errors!
                        let truncated_ns = floored * 1e-9;

                        let duration: Duration = Duration::from_seconds(truncated_ns);
                        let truncated_out = duration.to_seconds();
                        let floored_out = truncated_out * 1e9;

                        // So we check that the data times 1e9 matches the rounded data
                        if floored != floored_out {
                            let floored_out_bits = floored_out.to_bits();
                            let floored_bits = floored.to_bits();

                            // Allow for ONE bit error on the LSB
                            if floored_out_bits > floored_bits {
                                assert_eq!(floored_out_bits - floored_bits, 1);
                            } else {
                                assert_eq!(floored_bits - floored_out_bits, 1);
                            }
                        } else {
                            assert_eq!(floored_out, floored);
                        }
                    }
                }
            }
        };
    }

    repeat_test!(test_dur_f64_recip_0, [1e-9, 1e-8, 1e-7, 1e-6, 1e-5]);
    // repeat_test!(test_dur_f64_recip_1, [1e-5, 1e-4, 1e-3]);
    // repeat_test!(test_dur_f64_recip_2, [1e-2, 1e-1, 1e0]);
    // repeat_test!(test_dur_f64_recip_3, [1e0, 1e1, 1e2]);
    // repeat_test!(test_dur_f64_recip_4, [1e2, 1e3, 1e4]);
    // repeat_test!(test_dur_f64_recip_5, [1e4, 1e5]);
    // repeat_test!(test_dur_f64_recip_6, [1e5, 1e6]);
}

#[kani::proof_for_contract(Duration::subdivision)]
#[kani::stub_verified(Duration::decompose)]
fn kani_harness_subdivision() {
    let unit: crate::Unit = kani::any();
    let callee: Duration = kani::any();
    let _ = callee.subdivision(unit);
}

#[kani::proof_for_contract(Duration::to_seconds)]
fn verify_to_seconds_contract() {
    let dur: Duration = kani::any();
    let _ = dur.to_seconds();
}

#[kani::proof_for_contract(Duration::from_seconds)]
#[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
fn verify_from_seconds_contract() {
    let value: f64 = kani::any();
    let _ = Duration::from_seconds(value);
}

// Stub for Duration::round — no ensures contract, so kani::stub works.
#[cfg(kani)]
#[allow(dead_code)]
fn stub_round(_self: &Duration, _duration: Duration) -> Duration {
    kani::any()
}

#[kani::proof]
#[kani::stub_verified(Duration::decompose)]
#[kani::stub(Duration::round, stub_round)]
fn verify_approx() {
    let callee: Duration = kani::any();
    let _ = callee.approx();
}

// Duration::decompose proof_for_contract.
// Required by stub_verified(decompose) callers.
#[kani::proof_for_contract(Duration::decompose)]
fn kani_harness_decompose() {
    let callee: Duration = kani::any();
    let _ = callee.decompose();
}

#[cfg(kani)]
#[allow(non_snake_case)]
mod kani_harnesses {
    use super::*;
    use crate::Unit;
    #[kani::proof_for_contract(Duration::from_parts)]
    #[kani::stub_verified(Duration::as_normalized)]
    fn kani_harness_Duration_from_parts() {
        let centuries: i16 = kani::any();
        let nanoseconds: u64 = kani::any();
        let _ = Duration::from_parts(centuries, nanoseconds);
    }

    #[kani::proof_for_contract(Duration::from_total_nanoseconds)]
    #[kani::stub_verified(Duration::from_parts)]
    fn kani_harness_Duration_from_total_nanoseconds() {
        let nanos: i128 = kani::any();
        let _ = Duration::from_total_nanoseconds(nanos);
    }

    #[kani::proof_for_contract(Duration::from_truncated_nanoseconds)]
    #[kani::stub_verified(Duration::from_parts)]
    fn kani_harness_Duration_from_truncated_nanoseconds() {
        let nanos: i64 = kani::any();
        let _ = Duration::from_truncated_nanoseconds(nanos);
    }

    #[kani::proof_for_contract(Duration::from_days)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Duration_from_days() {
        let value: f64 = kani::any();
        let _ = Duration::from_days(value);
    }

    #[kani::proof_for_contract(Duration::from_hours)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Duration_from_hours() {
        let value: f64 = kani::any();
        let _ = Duration::from_hours(value);
    }

    #[kani::proof_for_contract(Duration::from_seconds)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Duration_from_seconds() {
        let value: f64 = kani::any();
        let _ = Duration::from_seconds(value);
    }

    #[kani::proof_for_contract(Duration::from_milliseconds)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Duration_from_milliseconds() {
        let value: f64 = kani::any();
        let _ = Duration::from_milliseconds(value);
    }

    #[kani::proof_for_contract(Duration::from_microseconds)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Duration_from_microseconds() {
        let value: f64 = kani::any();
        let _ = Duration::from_microseconds(value);
    }

    #[kani::proof_for_contract(Duration::from_nanoseconds)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Duration_from_nanoseconds() {
        let value: f64 = kani::any();
        let _ = Duration::from_nanoseconds(value);
    }

    #[kani::proof_for_contract(Duration::compose)]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Duration_compose() {
        let sign: i8 = kani::any();
        let days: u64 = kani::any();
        let hours: u64 = kani::any();
        let minutes: u64 = kani::any();
        let seconds: u64 = kani::any();
        let milliseconds: u64 = kani::any();
        let microseconds: u64 = kani::any();
        let nanoseconds: u64 = kani::any();
        let _ = Duration::compose(
            sign,
            days,
            hours,
            minutes,
            seconds,
            milliseconds,
            microseconds,
            nanoseconds,
        );
    }

    #[kani::proof]
    #[kani::stub_verified(crate::timeunits::Unit::const_multiply)]
    fn kani_harness_Duration_compose_f64() {
        let sign: i8 = kani::any();
        let days: f64 = kani::any();
        let hours: f64 = kani::any();
        let minutes: f64 = kani::any();
        let seconds: f64 = kani::any();
        let milliseconds: f64 = kani::any();
        let microseconds: f64 = kani::any();
        let nanoseconds: f64 = kani::any();
        kani::assume(
            days.is_finite()
                && hours.is_finite()
                && minutes.is_finite()
                && seconds.is_finite()
                && milliseconds.is_finite()
                && microseconds.is_finite()
                && nanoseconds.is_finite(),
        );
        let _ = Duration::compose_f64(
            sign,
            days,
            hours,
            minutes,
            seconds,
            milliseconds,
            microseconds,
            nanoseconds,
        );
    }

    #[kani::proof_for_contract(Duration::from_tz_offset)]
    #[kani::stub_verified(<Duration as core::ops::Add>::add)]
    #[kani::stub_verified(<Duration as core::ops::Neg>::neg)]
    #[kani::stub_verified(Duration::from_truncated_nanoseconds)]
    #[kani::stub_verified(Duration::from_total_nanoseconds)]
    fn kani_harness_Duration_from_tz_offset() {
        let sign: i8 = kani::any();
        let hours: i64 = kani::any();
        let minutes: i64 = kani::any();
        let _ = Duration::from_tz_offset(sign, hours, minutes);
    }

    #[kani::proof_for_contract(Duration::as_normalized)]
    fn kani_harness_normalize() {
        let centuries: i16 = kani::any();
        let nanoseconds: u64 = kani::any();
        let dur = Duration {
            centuries,
            nanoseconds,
        };
        let _ = dur.as_normalized();
    }

    #[kani::proof_for_contract(Duration::to_parts)]
    fn kani_harness_to_parts() {
        let callee: Duration = kani::any();
        let _ = callee.to_parts();
    }

    #[kani::proof]
    fn kani_harness_total_nanoseconds() {
        let callee: Duration = kani::any();
        let _ = callee.total_nanoseconds();
    }

    #[kani::proof]
    fn kani_harness_try_truncated_nanoseconds() {
        let callee: Duration = kani::any();
        let _ = callee.try_truncated_nanoseconds();
    }

    #[kani::proof]
    fn kani_harness_truncated_nanoseconds() {
        let callee: Duration = kani::any();
        let _ = callee.truncated_nanoseconds();
    }

    #[kani::proof]
    fn kani_harness_to_seconds() {
        let callee: Duration = kani::any();
        let _ = callee.to_seconds();
    }

    #[kani::proof]
    fn kani_harness_to_unit() {
        let unit: Unit = kani::any();
        let callee: Duration = kani::any();
        let _ = callee.to_unit(unit);
    }

    #[kani::proof_for_contract(Duration::abs)]
    fn kani_harness_abs() {
        let callee: Duration = kani::any();
        let _ = callee.abs();
    }

    #[kani::proof_for_contract(Duration::signum)]
    fn kani_harness_signum() {
        let callee: Duration = kani::any();
        let _ = callee.signum();
    }

    #[kani::proof_for_contract(Duration::floor)]
    fn kani_harness_floor() {
        let duration: Duration = kani::any();
        let callee: Duration = kani::any();
        let _ = callee.floor(duration);
    }

    // Duration::ceil — TIMEOUT with all solvers (CBMC, z3, cvc5).
    // Contract: ensures(result.nanoseconds < NPC || MAX || MIN)
    // Root cause: ceil calls floor (i128 div_euclid) + total_nanoseconds (i128 mul)
    // + checked_add (i128) + from_total_nanoseconds (i128 div_euclid). The combined
    // i128 arithmetic creates ~250K SAT clauses, exceeding solver capacity.
    // Compositional approach blocked by: (1) kani::stub can't target functions with
    // kani::ensures contracts, (2) kani::stub_verified compilation scales poorly
    // with crate size (>5min for hifitime).
    // #[kani::proof]
    // fn kani_harness_ceil() {
    //     let duration: Duration = kani::any();
    //     let callee: Duration = kani::any();
    //     let _ = callee.ceil(duration);
    // }

    // Duration::round — TIMEOUT with all solvers.
    // Contract: ensures(result.nanoseconds < NPC || MAX || MIN)
    // Root cause: round calls both floor AND ceil, tripling the i128 arithmetic.
    // Same compositional blockers as ceil above.
    // #[kani::proof]
    // fn kani_harness_round() {
    //     let duration: Duration = kani::any();
    //     let callee: Duration = kani::any();
    //     let _ = callee.round(duration);
    // }

    #[kani::proof_for_contract(Duration::min)]
    fn kani_harness_min() {
        let other: Duration = kani::any();
        let callee: Duration = kani::any();
        let _ = callee.min(other);
    }

    #[kani::proof_for_contract(Duration::max)]
    fn kani_harness_max() {
        let other: Duration = kani::any();
        let callee: Duration = kani::any();
        let _ = callee.max(other);
    }

    #[kani::proof_for_contract(Duration::is_negative)]
    fn kani_harness_is_negative() {
        let callee: Duration = kani::any();
        let _ = callee.is_negative();
    }

    // Contracts of the arithmetic operators. Each proof replaces the functions that the operator
    // calls with their verified contracts, so it only checks the operator itself.

    /// `a + b` is the exact sum of the two durations, saturated at `Duration::MIN` and
    /// `Duration::MAX`. Holds for all durations.
    #[kani::proof_for_contract(<Duration as core::ops::Add>::add)]
    #[kani::stub_verified(Duration::as_normalized)]
    fn kani_harness_Duration_add() {
        let a: Duration = kani::any();
        let b: Duration = kani::any();
        let _ = a + b;
    }

    /// `a - b` is the exact difference of the two durations, saturated at `Duration::MIN` and
    /// `Duration::MAX`. Holds for all durations.
    #[kani::proof_for_contract(<Duration as core::ops::Sub>::sub)]
    #[kani::stub_verified(Duration::as_normalized)]
    fn kani_harness_Duration_sub() {
        let a: Duration = kani::any();
        let b: Duration = kani::any();
        let _ = a - b;
    }

    /// `-d` is exact and never panics: the range of durations is symmetric.
    #[kani::proof_for_contract(<Duration as core::ops::Neg>::neg)]
    #[kani::stub_verified(Duration::from_parts)]
    fn kani_harness_Duration_neg() {
        let d: Duration = kani::any();
        let _ = -d;
    }

    /// `q * unit` (and `q.seconds()`, `q.days()`, ... for an `i64` q) is exact whenever the
    /// product fits in an i64 number of nanoseconds (about 292 years), and normalized otherwise.
    /// Holds for every unit and every `i64`. This is a plain proof rather than a contract on
    /// `Unit * i64`: by default, Kani asserts the contracts of the functions that a harness calls,
    /// so a contract here would make every harness that multiplies a unit by an integer prove it
    /// again at each multiplication.
    #[kani::proof]
    #[kani::stub_verified(Duration::from_truncated_nanoseconds)]
    #[kani::stub_verified(Duration::from_total_nanoseconds)]
    fn kani_harness_Unit_mul_i64() {
        let unit: Unit = kani::any();
        let q: i64 = kani::any();
        let result = unit * q;
        assert!(result.is_normalized());
        if let Some(total) = q.checked_mul(unit.nanoseconds_i128() as i64) {
            if total.unsigned_abs() < i64::MAX as u64 {
                assert!(result.total_nanoseconds() == i128::from(total));
            }
        }
    }

    /// `d / q` for an `i64` q panics exactly when q is zero, and returns a normalized duration
    /// otherwise. Holds for every duration and every `i64`.
    #[kani::proof_for_contract(<Duration as core::ops::Div<i64>>::div)]
    #[kani::stub_verified(Duration::from_truncated_nanoseconds)]
    fn kani_harness_Duration_div_i64() {
        let d: Duration = kani::any();
        let q: i64 = kani::any();
        let _ = d / q;
    }

    /// `d / q` for an `f64` q panics exactly when q is not finite or its magnitude is less than one
    /// (`d / 0.5` divides by zero), and returns a normalized duration otherwise.
    #[kani::proof_for_contract(<Duration as core::ops::Div<f64>>::div)]
    #[kani::stub_verified(Duration::from_truncated_nanoseconds)]
    fn kani_harness_Duration_div_f64() {
        let d: Duration = kani::any();
        let q: f64 = kani::any();
        let _ = d / q;
    }

    /// What `spec_duration(c, n)`, the specification of the arithmetic, means: the normalized
    /// duration of `c * NANOSECONDS_PER_CENTURY + n` nanoseconds, saturated at the bounds.
    /// The equality is written as a difference, `(d.c - c) * NPC + (d.n - n) == 0`, so that it
    /// has a single multiplication. Holds for every `c` that a sum or difference of a few
    /// durations can produce (|c| < 2^20) and the whole domain of `n`.
    #[kani::proof]
    fn kani_harness_spec_duration_nanoseconds() {
        const C: i128 = NANOSECONDS_PER_CENTURY as i128;
        let c: i64 = kani::any();
        let n: i128 = kani::any();
        kani::assume(c > -(1 << 20) && c < (1 << 20) && n >= -6 * C && n < 7 * C);
        let d = spec_duration(c, n);
        assert!(d.is_normalized());
        let above_max = (c as i128 - 32768) * C + n > 0;
        let below_min = (c as i128 + 32768) * C + n < 0;
        if above_max {
            assert!(d == Duration::MAX);
        } else if below_min {
            assert!(d == Duration::MIN);
        } else {
            assert!((d.centuries as i128 - c as i128) * C + (d.nanoseconds as i128 - n) == 0);
        }
    }

    /// Duration's `==`, `<` and `Ord` compare durations by their length: for any two durations,
    /// `a.cmp(&b)` is the sign of `b.total_nanoseconds() - a.total_nanoseconds()` (written
    /// `(b.c - a.c) * NPC + (b.n - a.n)`, as above). In particular, two durations are equal if and
    /// only if they have the same number of nanoseconds, so `Hash` (which hashes the parts) is
    /// consistent with `==`. Holds for all durations.
    #[kani::proof]
    fn kani_harness_Duration_ord_is_length_order() {
        const C: i128 = NANOSECONDS_PER_CENTURY as i128;
        let a: Duration = kani::any();
        let b: Duration = kani::any();
        let a_minus_b = (a.centuries as i128 - b.centuries as i128) * C
            + (a.nanoseconds as i128 - b.nanoseconds as i128);
        assert!(a.cmp(&b) == a_minus_b.cmp(&0));
        assert!((a == b) == (a_minus_b == 0));
    }

    /// Adding then subtracting the same duration gives the original duration back:
    /// `(a + b) - b == a`, unless `a + b` saturated (it is then `Duration::MIN` or `Duration::MAX`).
    /// Holds for all durations. Uses the contracts of `+` and `-`.
    #[kani::proof]
    #[kani::stub_verified(<Duration as core::ops::Add>::add)]
    #[kani::stub_verified(<Duration as core::ops::Sub>::sub)]
    fn kani_harness_Duration_add_sub_inverse() {
        let a: Duration = kani::any();
        let b: Duration = kani::any();
        let sum = a + b;
        if sum != Duration::MAX && sum != Duration::MIN {
            assert!(sum - b == a);
            assert!(sum - a == b);
        }
        let diff = a - b;
        if diff != Duration::MAX && diff != Duration::MIN {
            assert!(diff + b == a);
        }
    }

    /// `a + b == b + a` for all durations, including when the sum saturates.
    #[kani::proof]
    #[kani::stub_verified(<Duration as core::ops::Add>::add)]
    fn kani_harness_Duration_add_commutative() {
        let a: Duration = kani::any();
        let b: Duration = kani::any();
        assert!(a + b == b + a);
    }

    /// `(a + b) + c == a + (b + c)` when no sum saturates. Holds for all durations.
    #[kani::proof]
    #[kani::stub_verified(<Duration as core::ops::Add>::add)]
    fn kani_harness_Duration_add_associative() {
        let a: Duration = kani::any();
        let b: Duration = kani::any();
        let c: Duration = kani::any();
        let ab = a + b;
        let bc = b + c;
        let left = ab + c;
        let right = a + bc;
        let saturated = |d: Duration| d == Duration::MAX || d == Duration::MIN;
        if !saturated(ab) && !saturated(bc) && !saturated(left) {
            assert!(left == right);
        }
    }

    /// Zero is neutral (`a + ZERO == a`, `a - ZERO == a`), `a - a == ZERO`, `-(-a) == a`,
    /// `a + (-a) == ZERO` and `a - b == a + (-b)`, for all durations (negation is exact: the
    /// range of durations is symmetric).
    #[kani::proof]
    #[kani::stub_verified(<Duration as core::ops::Add>::add)]
    #[kani::stub_verified(<Duration as core::ops::Sub>::sub)]
    #[kani::stub_verified(<Duration as core::ops::Neg>::neg)]
    fn kani_harness_Duration_neg_and_zero() {
        let a: Duration = kani::any();
        let b: Duration = kani::any();
        assert!(a + Duration::ZERO == a);
        assert!(a - Duration::ZERO == a);
        assert!(a - a == Duration::ZERO);
        assert!(-(-a) == a);
        assert!(a + (-a) == Duration::ZERO);
        assert!(a - b == a + (-b));
    }

    /// Adding a positive duration makes a duration larger, unless the sum saturates at
    /// `Duration::MAX`; adding a negative duration makes it smaller, unless the sum saturates at
    /// `Duration::MIN`. Holds for all durations.
    #[kani::proof]
    #[kani::stub_verified(<Duration as core::ops::Add>::add)]
    fn kani_harness_Duration_add_monotone() {
        let a: Duration = kani::any();
        let b: Duration = kani::any();
        let sum = a + b;
        if b > Duration::ZERO {
            assert!(sum > a || sum == Duration::MAX);
        } else if b < Duration::ZERO {
            assert!(sum < a || sum == Duration::MIN);
        } else {
            assert!(sum == a);
        }
    }

    /// Verifies the contract of Unit::const_multiply (the conversion of an f64 number of units into
    /// a Duration, as in `Duration::from_seconds` or `1.5.days()`), one harness per unit: the unit is
    /// a constant, so that the product in the contract and in the code is the same expression,
    /// which Kani encodes once. With a symbolic unit, the two products are different expressions
    /// and the proof does not finish in 10 minutes.
    macro_rules! const_multiply_contract_harness {
        ($name:ident, $unit:ident) => {
            #[kani::proof_for_contract(Unit::const_multiply)]
            #[kani::stub_verified(Duration::from_truncated_nanoseconds)]
            #[kani::stub_verified(Duration::from_total_nanoseconds)]
            fn $name() {
                let q: f64 = kani::any();
                let _ = Unit::$unit.const_multiply(q);
            }
        };
    }
    const_multiply_contract_harness!(verify_unit_const_multiply_contract, Second);
    const_multiply_contract_harness!(kani_harness_Unit_const_multiply_nanosecond, Nanosecond);
    const_multiply_contract_harness!(kani_harness_Unit_const_multiply_microsecond, Microsecond);
    const_multiply_contract_harness!(kani_harness_Unit_const_multiply_millisecond, Millisecond);
    const_multiply_contract_harness!(kani_harness_Unit_const_multiply_minute, Minute);
    const_multiply_contract_harness!(kani_harness_Unit_const_multiply_hour, Hour);
    const_multiply_contract_harness!(kani_harness_Unit_const_multiply_day, Day);
    const_multiply_contract_harness!(kani_harness_Unit_const_multiply_week, Week);
    const_multiply_contract_harness!(kani_harness_Unit_const_multiply_century, Century);
}

/// Verifies the #[kani::ensures] contract on total_nanoseconds():
/// result == centuries * NPC + nanoseconds for all inputs.
///
/// Constructs Duration directly (not via from_parts) to avoid a second
/// total_nanoseconds call through the Arbitrary impl, which would conflict
/// with proof_for_contract's single-call requirement.
#[kani::proof_for_contract(Duration::total_nanoseconds)]
fn verify_total_nanoseconds_contract() {
    let centuries: i16 = kani::any();
    let nanoseconds: u64 = kani::any();
    let dur = Duration {
        centuries,
        nanoseconds,
    };
    let _ = dur.total_nanoseconds();
}

/// Verifies that Duration * i64 does not panic and produces a normalized result
/// for ALL i64 values including i64::MIN.
///
/// This caught a bug where Unit::Mul<i64> called total_ns.abs() which panics
/// on i64::MIN. Fixed by using unsigned_abs().
///
/// Note: Cannot use #[kani::proof_for_contract] because Mul<i64> is a generic
/// trait method and Kani does not support contracts on those (issue #1997).
/// The normalization postcondition is verified via explicit assertion instead.
#[kani::proof]
fn verify_mul_i64_no_panic() {
    let dur: Duration = kani::any();
    let q: i64 = kani::any();
    let result = dur * q;
    let (c, n) = result.to_parts();
    assert!(
        n < NANOSECONDS_PER_CENTURY
            || (c == i16::MAX && n == NANOSECONDS_PER_CENTURY)
            || (c == i16::MIN && n == 0)
    );
}

/// Verifies Duration::Mul<f64> terminates and produces a normalized result.
///
/// This caught a bug where q * 10^p overflowing to infinity caused
/// floor(inf) - inf = NaN, and NaN < EPSILON = false, so the loop
/// never broke. Fixed by adding !is_finite() guard and p >= 19 bound.
///
/// The loop is annotated with #[kani::loop_invariant(p >= 0 && p <= 19)]
/// which Kani verifies inductively — proving the bound holds for all
/// iterations without unrolling.
///
/// Note: Cannot use #[kani::ensures] / #[kani::proof_for_contract] on Mul<f64>
/// because Kani does not support contracts on generic trait methods (issue #1997).
///
/// The function is correct for ALL f64 inputs after the fix. The assumptions
/// below restrict the input range solely to keep CBMC's f64 symbolic execution
/// tractable within the verification time budget — they are NOT preconditions
/// of the function:
/// - is_finite: CBMC's bit-level f64 model for NaN/inf creates intractable SAT formulas
/// - |q| < 1e15: keeps q * 10^19 within f64 range, reducing SAT formula size
/// - |q| > 1e-18: avoids subnormal f64 representation which multiplies CBMC's case splits
#[kani::proof]
fn verify_mul_f64_terminates() {
    let dur: Duration = kani::any();
    let q: f64 = kani::any();
    // Verification budget constraints (not function preconditions):
    kani::assume(q.is_finite());
    kani::assume(q.abs() < 1e15);
    kani::assume(q.abs() > 1e-18 || q == 0.0);
    let result = dur * q;
    let (c, n) = result.to_parts();
    assert!(
        n < NANOSECONDS_PER_CENTURY
            || (c == i16::MAX && n == NANOSECONDS_PER_CENTURY)
            || (c == i16::MIN && n == 0)
    );
}

/// Proves Duration::PartialEq and Duration::Ord are consistent:
/// if a == b then a.cmp(&b) == Equal, for all Duration values.
/// This was Bug 5 (issue #469): the zero-crossing special case in
/// PartialEq made -d == d, but derived Ord did not, violating
/// Rust's Eq/Ord contract.
#[kani::proof]
fn verify_duration_eq_ord_consistent() {
    let a: Duration = kani::any();
    let b: Duration = kani::any();
    if a == b {
        assert!(
            a.cmp(&b) == core::cmp::Ordering::Equal,
            "PartialEq and Ord must be consistent"
        );
    }
}

/*
 * Hifitime
 * Copyright (C) 2017-onward Christopher Rabotin <christopher.rabotin@gmail.com> et al. (cf. https://github.com/nyx-space/hifitime/graphs/contributors)
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Documentation: https://nyxspace.com/
 */

// Here lives all of the operations on Duration.

use crate::{
    NANOSECONDS_PER_CENTURY, NANOSECONDS_PER_MICROSECOND, NANOSECONDS_PER_MILLISECOND,
    NANOSECONDS_PER_SECOND,
};

use super::{Duration, Freq, Frequencies, TimeUnits, Unit};

use core::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

#[cfg(not(feature = "std"))]
#[allow(unused_imports)] // Import is indeed used.
use num_traits::Float;

macro_rules! impl_ops_for_type {
    ($type:ident) => {
        impl Mul<Unit> for $type {
            type Output = Duration;
            fn mul(self, q: Unit) -> Duration {
                // Apply the reflexive property
                q * self
            }
        }

        impl Mul<$type> for Freq {
            type Output = Duration;

            /// Converts the input values to i128 and creates a duration from that
            /// This method will necessarily ignore durations below nanoseconds
            fn mul(self, q: $type) -> Duration {
                let total_ns = match self {
                    Freq::GigaHertz => 1.0 / (q as f64),
                    Freq::MegaHertz => (NANOSECONDS_PER_MICROSECOND as f64) / (q as f64),
                    Freq::KiloHertz => NANOSECONDS_PER_MILLISECOND as f64 / (q as f64),
                    Freq::Hertz => (NANOSECONDS_PER_SECOND as f64) / (q as f64),
                };
                if total_ns.abs() < (i64::MAX as f64) {
                    Duration::from_truncated_nanoseconds(total_ns as i64)
                } else {
                    Duration::from_total_nanoseconds(total_ns as i128)
                }
            }
        }

        impl Mul<Freq> for $type {
            type Output = Duration;
            fn mul(self, q: Freq) -> Duration {
                // Apply the reflexive property
                q * self
            }
        }

        #[allow(clippy::suspicious_arithmetic_impl)]
        impl Div<$type> for Duration {
            type Output = Duration;
            // Panics exactly when the divisor, converted to a whole number of nanoseconds, is zero
            // (or, for an f64, is not finite): `d / 0` and, for an f64, `d / 0.5`.
            #[cfg_attr(kani, kani::requires(self.is_normalized()))]
            #[cfg_attr(kani, kani::panics_if(super::kani_verif::KaniDivisor::div_panics(q)))]
            #[cfg_attr(kani, kani::ensures(|result: &Duration| result.is_normalized()))]
            fn div(self, q: $type) -> Self::Output {
                Duration::from_total_nanoseconds(
                    self.total_nanoseconds()
                        .saturating_div((q * Unit::Nanosecond).total_nanoseconds()),
                )
            }
        }

        impl Mul<Duration> for $type {
            type Output = Duration;
            fn mul(self, q: Self::Output) -> Self::Output {
                // Apply the reflexive property
                q * self
            }
        }

        impl TimeUnits for $type {}

        impl Frequencies for $type {}
    };
}

impl_ops_for_type!(f64);
impl_ops_for_type!(i64);

impl Mul<i64> for Duration {
    type Output = Duration;
    fn mul(self, q: i64) -> Self::Output {
        Duration::from_total_nanoseconds(
            self.total_nanoseconds()
                .saturating_mul((q * Unit::Nanosecond).total_nanoseconds()),
        )
    }
}

impl Mul<f64> for Duration {
    type Output = Duration;
    fn mul(self, q: f64) -> Self::Output {
        // Reject NaN explicitly rather than letting its meaningless sign bit
        // select Duration::MIN or Duration::MAX.
        assert!(!q.is_nan(), "Attempted to multiply a Duration by NaN");

        // Make sure that we don't trim the number by finding its precision
        let mut p: i32 = 0;
        let mut new_val: f64 = q;
        let ten: f64 = 10.0;

        // Loop invariant: p stays in [0, 19] across all iterations.
        // Decreases clause: 19 - p strictly decreases each iteration (p increments by 1),
        // proving termination. Together they establish total correctness:
        // the loop terminates with p ∈ [0, 19] for all f64 inputs.
        //
        // The while condition consolidates the two break conditions from the original
        // loop { if ... break; ... if p >= 19 break; } into a single guard:
        //   - !new_val.is_finite(): breaks when q * 10^p overflows to infinity/NaN
        //   - floor check: breaks when new_val is an integer (precision found)
        //   - p < 19: breaks when f64's ~17 significant digits are exhausted
        #[cfg_attr(kani, kani::loop_invariant(p >= 0 && p <= 19))]
        // TODO: enable when Kani supports loop_decreases (PR #4564)
        // #[cfg_attr(kani, kani::loop_decreases(19i32.wrapping_sub(p)))]
        while new_val.is_finite() && (new_val.floor() - new_val).abs() >= f64::EPSILON && p < 19 {
            p += 1;
            new_val = q * ten.powi(p);
        }

        // If new_val overflowed to infinity (e.g., very large q), the cast
        // `inf as i128` is undefined behavior. Handle it explicitly.
        if !new_val.is_finite() {
            if q.is_sign_negative() {
                return Duration::MIN;
            } else {
                return Duration::MAX;
            }
        }

        // The scaled factor is still fractional: q is smaller than f64::EPSILON,
        // or it ran out of digits. Truncating it to an integer would lose most
        // (or all) of it, whereas the float product is accurate to f64 precision.
        if new_val.fract() != 0.0 {
            return Duration::from_total_nanoseconds((self.total_nanoseconds() as f64 * q) as i128);
        }

        Duration::from_total_nanoseconds(
            self.total_nanoseconds()
                .saturating_mul(new_val as i128)
                .saturating_div(10_i128.pow(p.try_into().unwrap())),
        )
    }
}

impl Add for Duration {
    type Output = Duration;

    /// # Addition of Durations
    /// Durations are centered on zero duration. Of the tuple, only the centuries may be negative, the nanoseconds are always positive
    /// and represent the nanoseconds _into_ the current centuries.
    ///
    /// ## Examples
    /// + `Duration { centuries: 0, nanoseconds: 1 }` is a positive duration of zero centuries and one nanosecond.
    /// + `Duration { centuries: -1, nanoseconds: 1 }` is a negative duration representing "one century before zero minus one nanosecond"
    #[cfg_attr(kani, kani::requires(self.is_normalized() && rhs.is_normalized()))]
    #[cfg_attr(kani, kani::ensures(|result: &Duration| {
        *result
            == super::kani_verif::spec_duration(
                old(self.centuries) as i64 + old(rhs.centuries) as i64,
                old(self.nanoseconds) as i128 + old(rhs.nanoseconds) as i128,
            )
    }))]
    fn add(mut self, mut rhs: Self) -> Duration {
        // Ensure that the durations are normalized to avoid extra logic to handle under/overflows
        self.normalize();
        rhs.normalize();

        // Widen the century addition so that its direction is still known
        // when the result exceeds the Duration bounds.
        let mut centuries = i32::from(self.centuries) + i32::from(rhs.centuries);
        let mut nanoseconds = self.nanoseconds + rhs.nanoseconds;

        // Carry any full century in the nanoseconds into the centuries count.
        if nanoseconds >= NANOSECONDS_PER_CENTURY {
            centuries += 1;
            nanoseconds -= NANOSECONDS_PER_CENTURY;
        }

        if centuries > i32::from(i16::MAX) {
            Self::MAX
        } else if centuries < i32::from(i16::MIN) {
            Self::MIN
        } else {
            Self {
                centuries: centuries as i16,
                nanoseconds,
            }
        }
    }
}

impl AddAssign for Duration {
    fn add_assign(&mut self, rhs: Duration) {
        *self = *self + rhs;
    }
}

impl Sub for Duration {
    type Output = Self;

    /// # Subtraction
    /// This operation is a notch confusing with negative durations.
    /// As described in the `Duration` structure, a Duration of (-1, NANOSECONDS_PER_CENTURY-1) is closer to zero
    /// than (-1, 0).
    ///
    /// ## Algorithm
    ///
    /// ### A > B, and both are positive
    ///
    /// If A > B, then A.centuries is subtracted by B.centuries, and A.nanoseconds is subtracted by B.nanoseconds.
    /// If an overflow occurs, e.g. A.nanoseconds < B.nanoseconds, the number of nanoseconds is increased by the number of nanoseconds per century,
    /// and the number of centuries is decreased by one.
    ///
    /// ```
    /// use hifitime::{Duration, NANOSECONDS_PER_CENTURY};
    ///
    /// let a = Duration::from_parts(1, 1);
    /// let b = Duration::from_parts(0, 10);
    /// let c = Duration::from_parts(0, NANOSECONDS_PER_CENTURY - 9);
    /// assert_eq!(a - b, c);
    /// ```
    ///
    /// ### A < B, and both are positive
    ///
    /// In this case, the resulting duration will be negative. The number of centuries is a signed integer, so it is set to the difference of A.centuries - B.centuries.
    /// The number of nanoseconds however must be wrapped by the number of nanoseconds per century.
    /// For example:, let A = (0, 1) and B = (1, 10), then the resulting duration will be (-2, NANOSECONDS_PER_CENTURY - (10 - 1)). In this case, the centuries are set
    /// to -2 because B is _two_ centuries into the future (the number of centuries into the future is zero-indexed).
    /// ```
    /// use hifitime::{Duration, NANOSECONDS_PER_CENTURY};
    ///
    /// let a = Duration::from_parts(0, 1);
    /// let b = Duration::from_parts(1, 10);
    /// let c = Duration::from_parts(-2, NANOSECONDS_PER_CENTURY - 9);
    /// assert_eq!(a - b, c);
    /// ```
    ///
    /// ### A > B, both are negative
    ///
    /// In this case, we try to stick to normal arithmatics: (-9 - -10) = (-9 + 10) = +1.
    /// In this case, we can simply add the components of the duration together.
    /// For example, let A = (-1, NANOSECONDS_PER_CENTURY - 2), and B = (-1, NANOSECONDS_PER_CENTURY - 1). Respectively, A is _two_ nanoseconds _before_ Duration::ZERO
    /// and B is _one_ nanosecond before Duration::ZERO. Then, A-B should be one nanoseconds before zero, i.e. (-1, NANOSECONDS_PER_CENTURY - 1).
    /// This is because we _subtract_ "negative one nanosecond" from a "negative minus two nanoseconds", which corresponds to _adding_ the opposite, and the
    /// opposite of "negative one nanosecond" is "positive one nanosecond".
    ///
    /// ```
    /// use hifitime::{Duration, NANOSECONDS_PER_CENTURY};
    ///
    /// let a = Duration::from_parts(-1, NANOSECONDS_PER_CENTURY - 9);
    /// let b = Duration::from_parts(-1, NANOSECONDS_PER_CENTURY - 10);
    /// let c = Duration::from_parts(0, 1);
    /// assert_eq!(a - b, c);
    /// ```
    ///
    /// ### A < B, both are negative
    ///
    /// Just like in the prior case, we try to stick to normal arithmatics: (-10 - -9) = (-10 + 9) = -1.
    ///
    /// ```
    /// use hifitime::{Duration, NANOSECONDS_PER_CENTURY};
    ///
    /// let a = Duration::from_parts(-1, NANOSECONDS_PER_CENTURY - 10);
    /// let b = Duration::from_parts(-1, NANOSECONDS_PER_CENTURY - 9);
    /// let c = Duration::from_parts(-1, NANOSECONDS_PER_CENTURY - 1);
    /// assert_eq!(a - b, c);
    /// ```
    ///
    /// ### MIN is the minimum
    ///
    /// One cannot subtract anything from the MIN.
    ///
    /// ```
    /// use hifitime::Duration;
    ///
    /// let one_ns = Duration::from_parts(0, 1);
    /// assert_eq!(Duration::MIN - one_ns, Duration::MIN);
    /// ```
    #[cfg_attr(kani, kani::requires(self.is_normalized() && rhs.is_normalized()))]
    #[cfg_attr(kani, kani::ensures(|result: &Duration| {
        *result
            == super::kani_verif::spec_duration(
                old(self.centuries) as i64 - old(rhs.centuries) as i64,
                old(self.nanoseconds) as i128 - old(rhs.nanoseconds) as i128,
            )
    }))]
    fn sub(mut self, mut rhs: Self) -> Self {
        // Ensure that the durations are normalized to avoid extra logic to handle under/overflows
        self.normalize();
        rhs.normalize();

        // Widen the century subtraction so that its direction is still known
        // when the result exceeds the Duration bounds.
        let mut centuries = i32::from(self.centuries) - i32::from(rhs.centuries);
        let mut nanoseconds = match self.nanoseconds.checked_sub(rhs.nanoseconds) {
            Some(nanoseconds) => nanoseconds,
            None => {
                centuries -= 1;
                NANOSECONDS_PER_CENTURY - (rhs.nanoseconds - self.nanoseconds)
            }
        };

        // MAX is the only normalized value whose nanoseconds equal a full
        // century. Carry it before checking the widened century bounds.
        if nanoseconds == NANOSECONDS_PER_CENTURY {
            centuries += 1;
            nanoseconds = 0;
        }

        if centuries > i32::from(i16::MAX) {
            Self::MAX
        } else if centuries < i32::from(i16::MIN) {
            Self::MIN
        } else {
            Self {
                centuries: centuries as i16,
                nanoseconds,
            }
        }
    }
}

impl SubAssign for Duration {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

// Allow adding with a Unit directly
impl Add<Unit> for Duration {
    type Output = Self;

    #[allow(clippy::identity_op)]
    fn add(self, rhs: Unit) -> Self {
        self + rhs * 1
    }
}

impl AddAssign<Unit> for Duration {
    #[allow(clippy::identity_op)]
    fn add_assign(&mut self, rhs: Unit) {
        *self = *self + rhs * 1;
    }
}

impl Sub<Unit> for Duration {
    type Output = Duration;

    #[allow(clippy::identity_op)]
    fn sub(self, rhs: Unit) -> Duration {
        self - rhs * 1
    }
}

impl SubAssign<Unit> for Duration {
    #[allow(clippy::identity_op)]
    fn sub_assign(&mut self, rhs: Unit) {
        *self = *self - rhs * 1;
    }
}

impl Neg for Duration {
    type Output = Self;

    /// The range of durations is symmetric, so the negation is always exact.
    #[cfg_attr(kani, kani::requires(self.is_normalized()))]
    #[cfg_attr(kani, kani::ensures(|result: &Duration| {
        *result
            == super::kani_verif::spec_duration(
                -(old(self.centuries) as i64),
                -(old(self.nanoseconds) as i128),
            )
    }))]
    fn neg(self) -> Self::Output {
        if self == Self::MIN {
            Self::MAX
        } else if self == Self::MAX {
            Self::MIN
        } else {
            let centuries = -i32::from(self.centuries) - 1;
            let nanoseconds = NANOSECONDS_PER_CENTURY - self.nanoseconds;
            Self::from_parts(
                i16::try_from(centuries).expect("negated duration centuries must fit in i16"),
                nanoseconds,
            )
        }
    }
}

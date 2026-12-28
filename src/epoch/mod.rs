/*
 * Hifitime
 * Copyright (C) 2017-onward Christopher Rabotin <christopher.rabotin@gmail.com> et al. (cf. https://github.com/nyx-space/hifitime/graphs/contributors)
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Documentation: https://nyxspace.com/
 */
mod formatting;
mod gregorian;
pub(crate) use gregorian::is_leap_year;
pub mod initializers;
mod ops;
mod with_funcs;

#[cfg(feature = "std")]
mod leap_seconds_file;
#[cfg(feature = "std")]
mod system_time;

#[cfg(kani)]
pub(crate) mod kani_verif;

#[cfg(feature = "ut1")]
#[cfg_attr(docsrs, doc(cfg(feature = "ut1")))]
pub mod ut1;

pub mod leap_seconds;

use crate::duration::{Duration, Unit};
#[allow(unused_imports)]
use crate::errors::{DurationError, ParseSnafu};
use crate::leap_seconds::{LatestLeapSeconds, LeapSecondProvider};
use crate::timescale::tcl::{
    tcl_since_t77_to_tl_since_t77, tcl_since_t77_to_tt_since_t77, tl_since_t77_to_tcl_since_t77,
    tt_since_t77_to_tcl_since_t77,
};
use crate::{
    HifitimeError, MonthName, TimeScale, TimeUnits, ET_EPOCH_S, MJD_J1900, MJD_OFFSET,
    UNIX_REF_EPOCH,
};
use core::cmp::Eq;
#[allow(unused_imports)]
use core::str::FromStr;
pub use gregorian::is_gregorian_valid;
#[allow(unused_imports)]
use snafu::ResultExt;

#[cfg(not(kani))]
use crate::ParsingError;

#[cfg(kani)]
#[allow(unused_imports)]
use kani::assert;

#[cfg(feature = "python")]
mod python;

#[cfg(feature = "python")]
use pyo3::prelude::*;

#[cfg(not(kani))]
#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[cfg(not(feature = "std"))]
#[allow(unused_imports)] // Import is indeed used.
use num_traits::Float;

pub(crate) const TT_OFFSET_MS: i64 = 32_184;
pub(crate) const ET_OFFSET_US: i64 = 32_184_935;

/// NAIF leap second kernel data for M_0 used to calculate the mean anomaly of the heliocentric orbit of the Earth-Moon barycenter.
pub const NAIF_M0: f64 = 6.239996;
/// NAIF leap second kernel data for M_1 used to calculate the mean anomaly of the heliocentric orbit of the Earth-Moon barycenter.
pub const NAIF_M1: f64 = 1.99096871e-7;
/// NAIF leap second kernel data for EB used to calculate the eccentric anomaly of the heliocentric orbit of the Earth-Moon barycenter.
pub const NAIF_EB: f64 = 1.671e-2;
/// NAIF leap second kernel data used to calculate the difference between ET and TAI.
pub const NAIF_K: f64 = 1.657e-3;

/// L_G = 1 - d(TT)/d(TCG)
pub const LG: f64 = 6.969_290_134e-10;
/// L_B = 1 - d(TDB)/d(TCB)
pub const LB: f64 = 1.550_519_768e-8;
pub const ELB: f64 = LB / (1.0 - LB);
/// TDB0 is the TDB offset at TAI 1977-01-01 00:00:00 (s)
pub const TDB0_S: f64 = -6.55e-5;

/// Defines a nanosecond-precision Epoch.
///
/// Refer to the appropriate functions for initializing this Epoch from different time scales or representations.
///
/// (Python documentation hints)
/// :type string_repr: str
#[cfg_attr(kani, derive(kani::Arbitrary))]
#[derive(Copy, Clone, Default, Eq)]
#[repr(C)]
#[cfg_attr(feature = "python", pyclass)]
#[cfg_attr(feature = "python", pyo3(module = "hifitime"))]
pub struct Epoch {
    /// An Epoch is always stored as the duration since the beginning of its time scale
    pub duration: Duration,
    /// Time scale used during the initialization of this Epoch.
    pub time_scale: TimeScale,
}

#[cfg(not(kani))]
#[cfg(feature = "serde")]
impl Serialize for Epoch {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let s = self.to_string(); // Assuming `Display` is implemented for `Epoch`
        serializer.serialize_str(&s)
    }
}

#[cfg(not(kani))]
#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for Epoch {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        Epoch::from_str(&s).map_err(serde::de::Error::custom)
    }
}

// Defines the methods that should be classmethods in Python, but must be redefined as per https://github.com/PyO3/pyo3/issues/1003#issuecomment-844433346
impl Epoch {
    /// Get the accumulated number of leap seconds up to this Epoch from the provided LeapSecondProvider.
    /// Returns None if the epoch is before 1960, year at which UTC was defined.
    ///
    /// # Why does this function return an `Option` when the other returns a value
    /// This is to match the `iauDat` function of SOFA (src/dat.c). That function will return a warning and give up if the start date is before 1960.
    pub fn leap_seconds_with<L: LeapSecondProvider>(
        &self,
        iers_only: bool,
        provider: L,
    ) -> Option<f64> {
        // NOTE: Kani loop contracts for `for` loops over custom DoubleEndedIterators
        // (like Rev<L>) are not supported. A future `while let` rewrite would enable
        // annotation, but requires quantifier support for a meaningful invariant.
        for leap_second in provider.rev() {
            if self.to_tai_duration() >= Unit::Second * leap_second.timestamp_tai_s
                && (!iers_only || leap_second.announced_by_iers)
            {
                return Some(leap_second.delta_at);
            }
        }
        None
    }

    /// Creates an epoch from given duration expressed in given timescale, i.e. since the given time scale's reference epoch.
    ///
    /// For example, if the duration is 1 day and the time scale is Ephemeris Time, then this will create an epoch of 2000-01-02 at midnight ET. If the duration is 1 day and the time scale is TAI, this will create an epoch of 1900-01-02 at noon, because the TAI reference epoch in Hifitime is chosen to be the J1900 epoch.
    /// In case of ET, TDB Timescales, a duration since J2000 is expected.
    #[must_use]
    #[cfg_attr(kani, kani::ensures(|result| result.time_scale == ts))]
    pub const fn from_duration(duration: Duration, ts: TimeScale) -> Self {
        Self {
            duration,
            time_scale: ts,
        }
    }

    /// Returns a copy of self on the same day, at the provided duration after midnight.
    pub(crate) fn with_time_of_day(&self, time_of_day: Duration) -> Self {
        Self::from_duration(
            self.duration - self.time_of_day() + time_of_day,
            self.time_scale,
        )
    }

    fn delta_et_tai(seconds: f64) -> f64 {
        // Calculate M, the mean anomaly.4
        let m = NAIF_M0 + seconds * NAIF_M1;
        // Calculate eccentric anomaly
        let e = m + NAIF_EB * m.sin();

        (TT_OFFSET_MS * Unit::Millisecond).to_seconds() + NAIF_K * e.sin()
    }

    fn inner_g(seconds: f64) -> f64 {
        use core::f64::consts::TAU;
        let g = TAU / 360.0 * 357.528 + 1.990_910_018_065_731e-7 * seconds;
        // Return gamma
        1.658e-3 * (g + 1.67e-2 * g.sin()).sin()
    }
}

#[cfg_attr(feature = "python", pymethods)]
impl Epoch {
    #[must_use]
    /// Converts self to another time scale
    ///
    /// As per the [Rust naming convention](https://rust-lang.github.io/api-guidelines/naming.html#ad-hoc-conversions-follow-as_-to_-into_-conventions-c-conv),
    /// this borrows an Epoch and returns an owned Epoch.
    ///
    /// :type ts: TimeScale
    /// :rtype: Epoch
    // The contract covers the conversions between the time scales that are a constant offset
    // from TAI, and the conversion of any epoch to its own time scale. The other conversions
    // (UTC, and the dynamical and relativistic time scales) are not specified here.
    #[cfg_attr(kani, kani::requires(
        self.duration.is_normalized()
            && (ts == self.time_scale
                || (kani_verif::is_offset_time_scale(self.time_scale)
                    && kani_verif::is_offset_time_scale(ts)))
    ))]
    #[cfg_attr(kani, kani::ensures(|result: &Epoch| {
        result.time_scale == ts
            && result.duration == kani_verif::spec_to_time_scale(self.duration, self.time_scale, ts)
    }))]
    pub fn to_time_scale(&self, ts: TimeScale) -> Self {
        if ts == self.time_scale {
            // Do nothing, just return a copy
            *self
        } else {
            // Now we need to convert from the current time scale into the desired time scale.
            // Let's first compute this epoch from its current time scale into TAI.
            let prime_epoch_offset = match self.time_scale {
                TimeScale::TAI => self.duration,
                TimeScale::TT => self.duration - TT_OFFSET_MS.milliseconds(),
                TimeScale::ET => {
                    let seconds_j2000 = self.duration.to_seconds();
                    // We can compute the delta ET TAI directly because the NAIF coefficients are for ET.
                    // So we do not need to iterate.
                    let delta_et_tai = Self::delta_et_tai(seconds_j2000);

                    // Match SPICE by changing the UTC definition.
                    self.duration - delta_et_tai.seconds() + self.time_scale.prime_epoch_offset()
                }
                TimeScale::TDB => {
                    let gamma = Self::inner_g(self.duration.to_seconds());

                    let delta_tdb_tai = gamma * Unit::Second + TT_OFFSET_MS * Unit::Millisecond;

                    // Offset back to J1900.
                    self.duration - delta_tdb_tai + self.time_scale.prime_epoch_offset()
                }
                TimeScale::UTC => {
                    // Assume this is TAI
                    let mut tai_assumption = *self;
                    tai_assumption.time_scale = TimeScale::TAI;
                    self.duration + tai_assumption.leap_seconds(true).unwrap_or(0.0).seconds()
                }
                TimeScale::GPST => self.duration + TimeScale::GPST.reference_epoch_tai().duration,
                TimeScale::GST | TimeScale::IRNSST => {
                    self.duration + TimeScale::GST.reference_epoch_tai().duration
                }
                TimeScale::BDT => self.duration + TimeScale::BDT.reference_epoch_tai().duration,
                TimeScale::QZSST => self.duration + TimeScale::QZSST.reference_epoch_tai().duration,
                TimeScale::TCG => {
                    // self.duration is TCG duration since the TCG/TT reference epoch.
                    let tcg_since_t77 = self.duration;
                    // NOTE: We do _not_ factor here because it will cause a few nanoseconds of rounding error.
                    let tt_since_t77 = tcg_since_t77 - tcg_since_t77 * LG;
                    // Add the ~77 years of the TCG to TT prime epoch difference.
                    let tt_duration = self.time_scale.prime_epoch_offset() + tt_since_t77;
                    // Subtract out the TT offset to TAI
                    tt_duration - TT_OFFSET_MS.milliseconds()
                }
                TimeScale::TCB => {
                    // self.duration is TCB duration since the TCB reference epoch. Apply the offset to TDB time scale.
                    let tcb_minus_tdb0 = self.duration + TDB0_S.seconds();
                    // Reduce the relativistic correction, i.e. scale back to the TDB rate.
                    // NOTE: We do _not_ factor here because it will cause a few nanoseconds of rounding error.
                    let tdb_since_t77 = tcb_minus_tdb0 - tcb_minus_tdb0 * LB;

                    // Convert TDB Duration to TDB Seconds since J2000 for the inner_g function
                    // We need the absolute time for the planetary ephemeris (gamma).
                    let tdb_at_t77_j2k =
                        TimeScale::TCB.prime_epoch_offset() - TimeScale::TDB.prime_epoch_offset();
                    let tdb_j2k_sec = (tdb_since_t77 + tdb_at_t77_j2k).to_seconds();

                    // Calculate relativistic periodic variations (gamma)
                    let gamma = Self::inner_g(tdb_j2k_sec);
                    let delta_tdb_tai = gamma.seconds() + TT_OFFSET_MS.milliseconds();

                    tdb_since_t77 - delta_tdb_tai + TimeScale::TCB.prime_epoch_offset()
                }
                TimeScale::TCL => {
                    // self.duration is mean TCL duration since T0.
                    //
                    // Exact TCL would require the LCRS/BCRS relativistic integral using the
                    // Moon center-of-mass state and external potentials. This experimental
                    // implementation keeps only the conventional mean TCL-TT secular rate.
                    let tcl_since_t77 = self.duration;

                    // TCL -> TT
                    let tt_since_t77 = tcl_since_t77_to_tt_since_t77(tcl_since_t77);

                    // Add the TT absolute reference epoch, then TT -> TAI.
                    let tt_duration = self.time_scale.prime_epoch_offset() + tt_since_t77;
                    tt_duration - TT_OFFSET_MS.milliseconds()
                }

                TimeScale::TL => {
                    // self.duration is TL option-iii duration since T0.
                    //
                    // TL option iii removes the secular TCL-TT drift. With bounded periodic
                    // TCL-TT terms intentionally omitted, TL is equal to TT in this
                    // experimental implementation.
                    //
                    // Keep the path TL -> TCL -> TT explicit so the relationship to
                    // equation 47 remains visible and testable.
                    let tl_since_t77 = self.duration;

                    // TL -> TCL -> TT
                    let tcl_since_t77 = tl_since_t77_to_tcl_since_t77(tl_since_t77);
                    let tt_since_t77 = tcl_since_t77_to_tt_since_t77(tcl_since_t77);

                    // TT -> TAI
                    // NOTE: This whole branch can collapse to a simple TT offset because this is option (iii) of the paper
                    let tt_duration = self.time_scale.prime_epoch_offset() + tt_since_t77;
                    tt_duration - TT_OFFSET_MS.milliseconds()
                }
            };

            // Convert to the desired time scale from the TAI duration
            let ts_ref_offset = match ts {
                TimeScale::TAI => prime_epoch_offset,
                TimeScale::TT => prime_epoch_offset + TT_OFFSET_MS.milliseconds(),
                TimeScale::ET => {
                    // Run a Newton Raphston to convert find the correct value of the ... ?!
                    // The NAIF coefficients are for ET, so we need to find the ET such that
                    // ET = TAI + delta_et_tai(ET)
                    // We iterate to find that value.

                    // Initial guess: TAI (well, really TAI + 32.184s is a better guess but TAI is close enough)
                    // The `prime_epoch_offset` is TAI. `ts.prime_epoch_offset()` is J2000 TAI.
                    let tai_seconds = (prime_epoch_offset - ts.prime_epoch_offset()).to_seconds();
                    let mut et_seconds = tai_seconds;
                    for _ in 0..5 {
                        let delta = Self::delta_et_tai(et_seconds);
                        let next_et = tai_seconds + delta;
                        if (next_et - et_seconds).abs() < 1e-9 {
                            et_seconds = next_et;
                            break;
                        }
                        et_seconds = next_et;
                    }

                    // At this point, we have a good estimate of the number of seconds of this epoch.
                    let delta_et_tai = Self::delta_et_tai(et_seconds);

                    // Match SPICE by changing the UTC definition.
                    prime_epoch_offset + delta_et_tai.seconds() - ts.prime_epoch_offset()
                }
                TimeScale::TDB => {
                    // Iterate to convert find the correct value of the correction. Well behaved, so fixed number of iterations.
                    let mut seconds = (prime_epoch_offset - ts.prime_epoch_offset()).to_seconds();
                    for _ in 0..3 {
                        seconds -= Self::inner_g(seconds);
                    }

                    // At this point, we have a good estimate of the number of seconds of this epoch.
                    // Reverse the algorithm:
                    let gamma =
                        Self::inner_g(seconds + (TT_OFFSET_MS * Unit::Millisecond).to_seconds());
                    let delta_tdb_tai = gamma.seconds() + TT_OFFSET_MS.milliseconds();

                    prime_epoch_offset + delta_tdb_tai - ts.prime_epoch_offset()
                }
                TimeScale::UTC => {
                    // Assume it's TAI
                    let epoch = Self {
                        duration: prime_epoch_offset,
                        time_scale: TimeScale::TAI,
                    };
                    // TAI = UTC + leap_seconds <=> UTC = TAI - leap_seconds
                    prime_epoch_offset - epoch.leap_seconds(true).unwrap_or(0.0).seconds()
                }
                TimeScale::GPST => {
                    prime_epoch_offset - TimeScale::GPST.reference_epoch_tai().duration
                }
                TimeScale::GST | TimeScale::IRNSST => {
                    prime_epoch_offset - TimeScale::GST.reference_epoch_tai().duration
                }
                TimeScale::BDT => {
                    prime_epoch_offset - TimeScale::BDT.reference_epoch_tai().duration
                }
                TimeScale::QZSST => {
                    prime_epoch_offset - TimeScale::QZSST.reference_epoch_tai().duration
                }
                TimeScale::TCG => {
                    // First convert TAI to TT
                    let tt_duration = prime_epoch_offset + TT_OFFSET_MS.milliseconds();
                    // TCG = TT + (TT - T77) * LG / (1 - LG)
                    let relativistic_delta = tt_duration - ts.prime_epoch_offset();
                    let tcg_duration = tt_duration + relativistic_delta * (LG / (1.0 - LG));
                    tcg_duration - ts.prime_epoch_offset()
                }
                TimeScale::TCB => {
                    // First convert TDB from TAI.
                    let mut seconds =
                        (prime_epoch_offset - TimeScale::TDB.prime_epoch_offset()).to_seconds();
                    // Iterate to convert find the correct value of the correction. Well behaved, so fixed number of iterations.
                    for _ in 0..3 {
                        seconds -= Self::inner_g(seconds);
                    }
                    // At this point, we have a good estimate of the number of seconds of this epoch.
                    // Reverse the TDB algorithm
                    let gamma =
                        Self::inner_g(seconds + (TT_OFFSET_MS * Unit::Millisecond).to_seconds());
                    let delta_tdb_tai = gamma.seconds() + TT_OFFSET_MS.milliseconds();

                    // Apply the offset to the 1977 reference epoch of TCB.
                    let t77_duration =
                        prime_epoch_offset + delta_tdb_tai - TimeScale::TCB.prime_epoch_offset();
                    // Apply the relativistic correction rate and the TDB0 65.5 microseconds offset of the timescales
                    let relativistic_delta = t77_duration - TDB0_S.seconds();
                    t77_duration + relativistic_delta * ELB - TDB0_S.seconds()
                }
                TimeScale::TCL => {
                    // TAI -> TT
                    let tt_duration = prime_epoch_offset + TT_OFFSET_MS.milliseconds();

                    // TT absolute duration -> TT duration since T0
                    let tt_since_t77 = tt_duration - ts.prime_epoch_offset();

                    // TT -> mean TCL
                    tt_since_t77_to_tcl_since_t77(tt_since_t77)
                }

                TimeScale::TL => {
                    // TAI -> TT
                    let tt_duration = prime_epoch_offset + TT_OFFSET_MS.milliseconds();

                    // TT absolute duration -> TT duration since T0
                    let tt_since_t77 = tt_duration - ts.prime_epoch_offset();

                    // TT -> TCL -> TL, keeping equation 47 explicit.
                    // NOTE: This whole branch can collapse to a simple TT offset because this is option (iii) of the paper
                    let tcl_since_t77 = tt_since_t77_to_tcl_since_t77(tt_since_t77);
                    tcl_since_t77_to_tl_since_t77(tcl_since_t77)
                }
            };

            Self {
                duration: ts_ref_offset,
                time_scale: ts,
            }
        }
    }

    #[must_use]
    /// Get the accumulated number of leap seconds up to this Epoch accounting only for the IERS leap seconds.
    /// :rtype: int
    pub fn leap_seconds_iers(&self) -> i32 {
        match self.leap_seconds(true) {
            Some(v) => v as i32,
            None => 0,
        }
    }

    /// Get the accumulated number of leap seconds up to this Epoch accounting only for the IERS leap seconds and the SOFA scaling from 1960 to 1972, depending on flag.
    /// Returns None if the epoch is before 1960, year at which UTC was defined.
    ///
    /// # Why does this function return an `Option` when the other returns a value
    /// This is to match the `iauDat` function of SOFA (src/dat.c). That function will return a warning and give up if the start date is before 1960.
    /// :type iers_only: bool
    /// :rtype: float
    pub fn leap_seconds(&self, iers_only: bool) -> Option<f64> {
        self.leap_seconds_with(iers_only, LatestLeapSeconds::default())
    }

    #[cfg(feature = "std")]
    #[must_use]
    /// The standard ISO format of this epoch (six digits of subseconds) in the _current_ time scale, refer to <https://docs.rs/hifitime/latest/hifitime/efmt/format/struct.Format.html> for format options.
    /// :rtype: str
    pub fn to_isoformat(&self) -> String {
        use crate::efmt::consts::ISO8601_STD;
        use crate::efmt::Formatter;
        format!("{}", Formatter::new(*self, ISO8601_STD))[..26].to_string()
    }

    #[must_use]
    /// Returns this epoch with respect to the provided time scale.
    /// This is needed to correctly perform duration conversions in dynamical time scales (e.g. TDB).
    /// :type ts: TimeScale
    /// :rtype: Duration
    pub fn to_duration_in_time_scale(&self, ts: TimeScale) -> Duration {
        self.to_time_scale(ts).duration
    }

    /// Attempts to return the number of nanoseconds since the reference epoch of the provided time scale.
    /// This will return an overflow error if more than one century has past since the reference epoch in the provided time scale.
    /// If this is _not_ an issue, you should use `epoch.to_duration_in_time_scale().to_parts()` to retrieve both the centuries and the nanoseconds
    /// in that century.
    ///
    /// :type time_scale: TimeScale
    /// :rtype: int
    #[allow(clippy::wrong_self_convention)]
    fn to_nanoseconds_in_time_scale(&self, time_scale: TimeScale) -> Result<u64, HifitimeError> {
        let (centuries, nanoseconds) = self.to_duration_in_time_scale(time_scale).to_parts();
        if centuries != 0 {
            Err(HifitimeError::Duration {
                source: DurationError::Overflow,
            })
        } else {
            Ok(nanoseconds)
        }
    }

    #[must_use]
    /// Returns the number of TAI seconds since J1900
    /// :rtype: float
    pub fn to_tai_seconds(&self) -> f64 {
        self.to_tai_duration().to_seconds()
    }

    #[must_use]
    /// Returns this time in a Duration past J1900 counted in TAI
    /// :rtype: Duration
    pub fn to_tai_duration(&self) -> Duration {
        self.to_time_scale(TimeScale::TAI).duration
    }

    #[must_use]
    /// Returns the epoch as a floating point value in the provided unit
    /// :type unit: Unit
    /// :rtype: float
    pub fn to_tai(&self, unit: Unit) -> f64 {
        self.to_tai_duration().to_unit(unit)
    }

    #[must_use]
    /// Returns the TAI parts of this duration
    /// :rtype: tuple
    pub fn to_tai_parts(&self) -> (i16, u64) {
        self.to_tai_duration().to_parts()
    }

    #[must_use]
    /// Returns the number of days since J1900 in TAI
    /// :rtype: float
    pub fn to_tai_days(&self) -> f64 {
        self.to_tai(Unit::Day)
    }

    #[must_use]
    /// Returns the number of UTC seconds since the TAI epoch
    /// :rtype: float
    pub fn to_utc_seconds(&self) -> f64 {
        self.to_utc(Unit::Second)
    }

    #[must_use]
    /// Returns this time in a Duration past J1900 counted in UTC
    /// :rtype: Duration
    pub fn to_utc_duration(&self) -> Duration {
        self.to_time_scale(TimeScale::UTC).duration
    }

    #[must_use]
    /// Returns the number of UTC seconds since the TAI epoch
    /// :type unit: Unit
    /// :rtype: float
    pub fn to_utc(&self, unit: Unit) -> f64 {
        self.to_utc_duration().to_unit(unit)
    }

    #[must_use]
    /// Returns the number of UTC days since the TAI epoch
    /// :rtype: float
    pub fn to_utc_days(&self) -> f64 {
        self.to_utc(Unit::Day)
    }

    #[must_use]
    /// `as_mjd_days` creates an Epoch from the provided Modified Julian Date in days as explained
    /// [here](http://tycho.usno.navy.mil/mjd.html). MJD epoch is Modified Julian Day at 17 November 1858 at midnight.
    /// :rtype: float
    pub fn to_mjd_tai_days(&self) -> f64 {
        self.to_mjd_tai(Unit::Day)
    }

    #[must_use]
    /// Returns the Modified Julian Date in seconds TAI.
    /// :rtype: float
    pub fn to_mjd_tai_seconds(&self) -> f64 {
        self.to_mjd_tai(Unit::Second)
    }

    #[must_use]
    /// Returns this epoch as a duration in the requested units in MJD TAI
    /// :type unit: Unit
    /// :rtype: float
    pub fn to_mjd_tai(&self, unit: Unit) -> f64 {
        (self.to_tai_duration() + Unit::Day * MJD_J1900).to_unit(unit)
    }

    #[must_use]
    /// Returns the Modified Julian Date in days UTC.
    /// :rtype: float
    pub fn to_mjd_utc_days(&self) -> f64 {
        self.to_mjd_utc(Unit::Day)
    }

    #[must_use]
    /// Returns the Modified Julian Date in the provided unit in UTC.
    /// :type unit: Unit
    /// :rtype: float
    pub fn to_mjd_utc(&self, unit: Unit) -> f64 {
        (self.to_utc_duration() + Unit::Day * MJD_J1900).to_unit(unit)
    }

    #[must_use]
    /// Returns the Modified Julian Date in seconds UTC.
    /// :rtype: float
    pub fn to_mjd_utc_seconds(&self) -> f64 {
        self.to_mjd_utc(Unit::Second)
    }

    #[must_use]
    /// Returns the Julian days from epoch 01 Jan -4713, 12:00 (noon)
    /// as explained in "Fundamentals of astrodynamics and applications", Vallado et al.
    /// 4th edition, page 182, and on [Wikipedia](https://en.wikipedia.org/wiki/Julian_day).
    /// :rtype: float
    pub fn to_jde_tai_days(&self) -> f64 {
        self.to_jde_tai(Unit::Day)
    }

    #[must_use]
    /// Returns the Julian Days from epoch 01 Jan -4713 12:00 (noon) in desired Duration::Unit
    /// :type unit: Unit
    /// :rtype: float
    pub fn to_jde_tai(&self, unit: Unit) -> f64 {
        self.to_jde_tai_duration().to_unit(unit)
    }

    #[must_use]
    /// Returns the Julian Days from epoch 01 Jan -4713 12:00 (noon) as a Duration
    /// :rtype: Duration
    pub fn to_jde_tai_duration(&self) -> Duration {
        self.to_tai_duration() + Unit::Day * MJD_J1900 + Unit::Day * MJD_OFFSET
    }

    #[must_use]
    /// Returns the Julian seconds in TAI.
    /// :rtype: float
    pub fn to_jde_tai_seconds(&self) -> f64 {
        self.to_jde_tai(Unit::Second)
    }

    #[must_use]
    /// Returns the Julian days in UTC.
    /// :rtype: float
    pub fn to_jde_utc_days(&self) -> f64 {
        self.to_jde_utc_duration().to_unit(Unit::Day)
    }

    #[must_use]
    /// Returns the Julian days in UTC as a `Duration`
    /// :rtype: Duration
    pub fn to_jde_utc_duration(&self) -> Duration {
        self.to_utc_duration() + Unit::Day * (MJD_J1900 + MJD_OFFSET)
    }

    #[must_use]
    /// Returns the Julian Days in UTC seconds.
    /// :rtype: float
    pub fn to_jde_utc_seconds(&self) -> f64 {
        self.to_jde_utc_duration().to_seconds()
    }

    #[must_use]
    /// Returns seconds past TAI epoch in Terrestrial Time (TT) (previously called Terrestrial Dynamical Time (TDT))
    /// :rtype: float
    pub fn to_tt_seconds(&self) -> f64 {
        self.to_tt_duration().to_seconds()
    }

    #[must_use]
    /// Returns `Duration` past TAI epoch in Terrestrial Time (TT).
    /// :rtype: Duration
    pub fn to_tt_duration(&self) -> Duration {
        self.to_time_scale(TimeScale::TT).duration
    }

    #[must_use]
    /// Returns days past TAI epoch in Terrestrial Time (TT) (previously called Terrestrial Dynamical Time (TDT))
    /// :rtype: float
    pub fn to_tt_days(&self) -> f64 {
        self.to_tt_duration().to_unit(Unit::Day)
    }

    #[must_use]
    /// Returns the centuries passed J2000 TT
    /// :rtype: float
    pub fn to_tt_centuries_j2k(&self) -> f64 {
        (self.to_tt_duration() - Unit::Second * ET_EPOCH_S).to_unit(Unit::Century)
    }

    #[must_use]
    /// Returns the duration past J2000 TT
    /// :rtype: Duration
    pub fn to_tt_since_j2k(&self) -> Duration {
        self.to_tt_duration() - Unit::Second * ET_EPOCH_S
    }

    #[must_use]
    /// Returns days past Julian epoch in Terrestrial Time (TT) (previously called Terrestrial Dynamical Time (TDT))
    /// :rtype: float
    pub fn to_jde_tt_days(&self) -> f64 {
        self.to_jde_tt_duration().to_unit(Unit::Day)
    }

    #[must_use]
    /// :rtype: Duration
    pub fn to_jde_tt_duration(&self) -> Duration {
        self.to_tt_duration() + Unit::Day * (MJD_J1900 + MJD_OFFSET)
    }

    #[must_use]
    /// Returns days past Modified Julian epoch in Terrestrial Time (TT) (previously called Terrestrial Dynamical Time (TDT))
    /// :rtype: float
    pub fn to_mjd_tt_days(&self) -> f64 {
        self.to_mjd_tt_duration().to_unit(Unit::Day)
    }

    #[must_use]
    /// :rtype: Duration
    pub fn to_mjd_tt_duration(&self) -> Duration {
        self.to_tt_duration() + Unit::Day * MJD_J1900
    }

    #[must_use]
    /// Returns seconds past GPS Time Epoch, defined as UTC midnight of January 5th to 6th 1980 (cf. <https://gssc.esa.int/navipedia/index.php/Time_References_in_GNSS#GPS_Time_.28GPST.29>).
    /// :rtype: float
    pub fn to_gpst_seconds(&self) -> f64 {
        self.to_gpst_duration().to_seconds()
    }

    #[must_use]
    /// Returns `Duration` past GPS time Epoch.
    /// :rtype: Duration
    pub fn to_gpst_duration(&self) -> Duration {
        self.to_time_scale(TimeScale::GPST).duration
    }

    /// Returns nanoseconds past GPS Time Epoch, defined as UTC midnight of January 5th to 6th 1980 (cf. <https://gssc.esa.int/navipedia/index.php/Time_References_in_GNSS#GPS_Time_.28GPST.29>).
    /// NOTE: This function will return an error if the centuries past GPST time are not zero.
    /// :rtype: int
    pub fn to_gpst_nanoseconds(&self) -> Result<u64, HifitimeError> {
        self.to_nanoseconds_in_time_scale(TimeScale::GPST)
    }

    #[must_use]
    /// Returns days past GPS Time Epoch, defined as UTC midnight of January 5th to 6th 1980 (cf. <https://gssc.esa.int/navipedia/index.php/Time_References_in_GNSS#GPS_Time_.28GPST.29>).
    /// :rtype: float
    pub fn to_gpst_days(&self) -> f64 {
        self.to_gpst_duration().to_unit(Unit::Day)
    }

    #[must_use]
    /// Returns seconds past QZSS Time Epoch, defined as UTC midnight of January 5th to 6th 1980 (cf. <https://gssc.esa.int/navipedia/index.php/Time_References_in_GNSS#GPS_Time_.28GPST.29>).
    /// :rtype: float
    pub fn to_qzsst_seconds(&self) -> f64 {
        self.to_qzsst_duration().to_seconds()
    }

    #[must_use]
    /// Returns `Duration` past QZSS time Epoch.
    /// :rtype: Duration
    pub fn to_qzsst_duration(&self) -> Duration {
        self.to_time_scale(TimeScale::QZSST).duration
    }

    /// Returns nanoseconds past QZSS Time Epoch, defined as UTC midnight of January 5th to 6th 1980 (cf. <https://gssc.esa.int/navipedia/index.php/Time_References_in_GNSS#GPS_Time_.28GPST.29>).
    /// NOTE: This function will return an error if the centuries past QZSST time are not zero.
    /// :rtype: int
    pub fn to_qzsst_nanoseconds(&self) -> Result<u64, HifitimeError> {
        self.to_nanoseconds_in_time_scale(TimeScale::QZSST)
    }

    #[must_use]
    /// Returns days past QZSS Time Epoch, defined as UTC midnight of January 5th to 6th 1980 (cf. <https://gssc.esa.int/navipedia/index.php/Time_References_in_GNSS#GPS_Time_.28GPST.29>).
    /// :rtype: float
    pub fn to_qzsst_days(&self) -> f64 {
        self.to_gpst_duration().to_unit(Unit::Day)
    }

    #[must_use]
    /// Returns seconds past the IRNSS (NavIC) Time Epoch, defined as 1999 August 22nd at midnight IRNSST.
    /// :rtype: float
    pub fn to_irnss_seconds(&self) -> f64 {
        self.to_irnss_duration().to_seconds()
    }

    #[must_use]
    /// Returns `Duration` past the IRNSS (NavIC) Time Epoch.
    /// :rtype: Duration
    pub fn to_irnss_duration(&self) -> Duration {
        self.to_time_scale(TimeScale::IRNSST).duration
    }

    /// Returns nanoseconds past the IRNSS (NavIC) Time Epoch.
    /// NOTE: This function will return an error if the centuries past IRNSST time are not zero.
    /// :rtype: int
    pub fn to_irnss_nanoseconds(&self) -> Result<u64, HifitimeError> {
        self.to_nanoseconds_in_time_scale(TimeScale::IRNSST)
    }

    #[must_use]
    /// Returns days past the IRNSS (NavIC) Time Epoch.
    /// :rtype: float
    pub fn to_irnss_days(&self) -> f64 {
        self.to_irnss_duration().to_unit(Unit::Day)
    }

    #[must_use]
    /// Returns seconds past GST (Galileo) Time Epoch
    /// :rtype: float
    pub fn to_gst_seconds(&self) -> f64 {
        self.to_gst_duration().to_seconds()
    }

    #[must_use]
    /// Returns `Duration` past GST (Galileo) time Epoch.
    /// :rtype: Duration
    pub fn to_gst_duration(&self) -> Duration {
        self.to_time_scale(TimeScale::GST).duration
    }

    /// Returns nanoseconds past GST (Galileo) Time Epoch, starting on August 21st 1999 Midnight UT
    /// (cf. <https://gssc.esa.int/navipedia/index.php/Time_References_in_GNSS>).
    /// NOTE: This function will return an error if the centuries past GST time are not zero.
    /// :rtype: int
    pub fn to_gst_nanoseconds(&self) -> Result<u64, HifitimeError> {
        self.to_nanoseconds_in_time_scale(TimeScale::GST)
    }

    #[must_use]
    /// Returns days past GST (Galileo) Time Epoch,
    /// starting on August 21st 1999 Midnight UT
    /// (cf. <https://gssc.esa.int/navipedia/index.php/Time_References_in_GNSS>).
    /// :rtype: float
    pub fn to_gst_days(&self) -> f64 {
        self.to_gst_duration().to_unit(Unit::Day)
    }

    #[must_use]
    /// Returns seconds past BDT (BeiDou) Time Epoch
    /// :rtype: float
    pub fn to_bdt_seconds(&self) -> f64 {
        self.to_bdt_duration().to_seconds()
    }

    #[must_use]
    /// Returns `Duration` past BDT (BeiDou) time Epoch.
    /// :rtype: Duration
    pub fn to_bdt_duration(&self) -> Duration {
        self.to_tai_duration() - TimeScale::BDT.reference_epoch_tai().duration
    }

    #[must_use]
    /// Returns days past BDT (BeiDou) Time Epoch, defined as Jan 01 2006 UTC
    /// (cf. <https://gssc.esa.int/navipedia/index.php/Time_References_in_GNSS>).
    /// :rtype: float
    pub fn to_bdt_days(&self) -> f64 {
        self.to_bdt_duration().to_unit(Unit::Day)
    }

    /// Returns nanoseconds past BDT (BeiDou) Time Epoch, defined as Jan 01 2006 UTC
    /// (cf. <https://gssc.esa.int/navipedia/index.php/Time_References_in_GNSS>).
    /// NOTE: This function will return an error if the centuries past GST time are not zero.
    /// :rtype: int
    pub fn to_bdt_nanoseconds(&self) -> Result<u64, HifitimeError> {
        self.to_nanoseconds_in_time_scale(TimeScale::BDT)
    }

    #[allow(clippy::wrong_self_convention)]
    #[must_use]
    /// Returns the Duration since the UNIX epoch UTC midnight 01 Jan 1970.
    /// :rtype: Duration
    pub fn to_unix_duration(&self) -> Duration {
        self.to_duration_in_time_scale(TimeScale::UTC) - UNIX_REF_EPOCH.to_utc_duration()
    }

    #[must_use]
    /// Returns the duration since the UNIX epoch in the provided unit.
    /// :type unit: Unit
    /// :rtype: float
    pub fn to_unix(&self, unit: Unit) -> f64 {
        self.to_unix_duration().to_unit(unit)
    }

    #[must_use]
    /// Returns the number seconds since the UNIX epoch defined 01 Jan 1970 midnight UTC.
    /// :rtype: float
    pub fn to_unix_seconds(&self) -> f64 {
        self.to_unix(Unit::Second)
    }

    #[must_use]
    /// Returns the number milliseconds since the UNIX epoch defined 01 Jan 1970 midnight UTC.
    /// :rtype: float
    pub fn to_unix_milliseconds(&self) -> f64 {
        self.to_unix(Unit::Millisecond)
    }

    #[must_use]
    /// Returns the number days since the UNIX epoch defined 01 Jan 1970 midnight UTC.
    /// :rtype: float
    pub fn to_unix_days(&self) -> f64 {
        self.to_unix(Unit::Day)
    }

    #[must_use]
    /// Returns the Ephemeris Time seconds past 2000 JAN 01 midnight, matches NASA/NAIF SPICE.
    /// :rtype: float
    pub fn to_et_seconds(&self) -> f64 {
        self.to_et_duration().to_seconds()
    }

    #[must_use]
    /// Returns the duration between J2000 and the current epoch as per NAIF SPICE.
    ///
    /// # Warning
    /// The et2utc function of NAIF SPICE will assume that there are 9 leap seconds before 01 JAN 1972,
    /// as this date introduces 10 leap seconds. At the time of writing, this does _not_ seem to be in
    /// line with IERS and the documentation in the leap seconds list.
    ///
    /// In order to match SPICE, the as_et_duration() function will manually get rid of that difference.
    /// :rtype: Duration
    pub fn to_et_duration(&self) -> Duration {
        self.to_time_scale(TimeScale::ET).duration
    }

    #[must_use]
    /// Returns the Geocentric Coordinate Time (TCG) as a Duration its reference epoch (1977-01-01)
    /// :rtype: Duration
    pub fn to_tcg_duration(&self) -> Duration {
        self.to_time_scale(TimeScale::TCG).duration
    }

    #[must_use]
    /// Returns the Geocentric Coordinate Time (TCG) as seconds its reference epoch (1977-01-01)
    /// :rtype: float
    pub fn to_tcg_seconds(&self) -> f64 {
        self.to_tcg_duration().to_seconds()
    }

    #[must_use]
    /// Returns the Barycentric Coordinate Time (TCB) as a Duration its reference epoch (1977-01-01 + 65.5 µs)
    /// :rtype: Duration
    pub fn to_tcb_duration(&self) -> Duration {
        self.to_time_scale(TimeScale::TCB).duration
    }

    #[must_use]
    /// Returns the Barycentric Coordinate Time (TCB) as seconds its reference epoch (1977-01-01 + 65.5 µs)
    /// :rtype: float
    pub fn to_tcb_seconds(&self) -> f64 {
        self.to_tcb_duration().to_seconds()
    }

    #[must_use]
    /// Returns the Dynamics Barycentric Time (TDB) as a high precision Duration since J2000
    ///
    /// ## Algorithm
    /// Given the embedded sine functions in the equation to compute the difference between TDB and TAI from the number of TDB seconds
    /// past J2000, one cannot solve the revert the operation analytically. Instead, we iterate until the value no longer changes.
    ///
    /// 1. Assume that the TAI duration is in fact the TDB seconds from J2000.
    /// 2. Offset to J2000 because `Epoch` stores everything in the J1900 but the TDB duration is in J2000.
    /// 3. Compute the offset `g` due to the TDB computation with the current value of the TDB seconds (defined in step 1).
    /// 4. Subtract that offset to the latest TDB seconds and store this as a new candidate for the true TDB seconds value.
    /// 5. Compute the difference between this candidate and the previous one. If the difference is less than one nanosecond, stop iteration.
    /// 6. Set the new candidate as the TDB seconds since J2000 and loop until step 5 breaks the loop, or we've done five iterations.
    /// 7. At this stage, we have a good approximation of the TDB seconds since J2000.
    /// 8. Reverse the algorithm given that approximation: compute the `g` offset, compute the difference between TDB and TAI, add the TT offset (32.184 s), and offset by the difference between J1900 and J2000.
    ///
    /// :rtype: Duration
    pub fn to_tdb_duration(&self) -> Duration {
        self.to_time_scale(TimeScale::TDB).duration
    }

    #[must_use]
    /// Returns the Dynamic Barycentric Time (TDB) (higher fidelity SPICE ephemeris time) whose epoch is 2000 JAN 01 noon TAI (cf. <https://gssc.esa.int/navipedia/index.php/Transformations_between_Time_Systems#TDT_-_TDB.2C_TCB>)
    /// :rtype: float
    pub fn to_tdb_seconds(&self) -> f64 {
        self.to_tdb_duration().to_seconds()
    }

    #[must_use]
    /// Returns the Ephemeris Time JDE past epoch
    /// :rtype: float
    pub fn to_jde_et_days(&self) -> f64 {
        self.to_jde_et_duration().to_unit(Unit::Day)
    }

    #[must_use]
    /// :rtype: Duration
    pub fn to_jde_et_duration(&self) -> Duration {
        self.to_et_duration()
            + Unit::Day * (MJD_J1900 + MJD_OFFSET)
            + TimeScale::ET.prime_epoch_offset()
    }

    #[must_use]
    /// :type unit: Unit
    /// :rtype: float
    pub fn to_jde_et(&self, unit: Unit) -> f64 {
        self.to_jde_et_duration().to_unit(unit)
    }

    /// :rtype: Duration
    #[must_use]
    pub fn to_jde_tdb_duration(&self) -> Duration {
        self.to_tdb_duration()
            + Unit::Day * (MJD_J1900 + MJD_OFFSET)
            + TimeScale::TDB.prime_epoch_offset()
    }

    #[must_use]
    /// Returns the Dynamic Barycentric Time (TDB) (higher fidelity SPICE ephemeris time) whose epoch is 2000 JAN 01 noon TAI (cf. <https://gssc.esa.int/navipedia/index.php/Transformations_between_Time_Systems#TDT_-_TDB.2C_TCB>)
    /// :rtype: float
    pub fn to_jde_tdb_days(&self) -> f64 {
        self.to_jde_tdb_duration().to_unit(Unit::Day)
    }

    #[must_use]
    /// Returns the number of days since Dynamic Barycentric Time (TDB) J2000 (used for Archinal et al. rotations)
    /// :rtype: float
    pub fn to_tdb_days_since_j2000(&self) -> f64 {
        self.to_tdb_duration().to_unit(Unit::Day)
    }

    #[must_use]
    /// Returns the number of centuries since Dynamic Barycentric Time (TDB) J2000 (used for Archinal et al. rotations)
    /// :rtype: float
    pub fn to_tdb_centuries_since_j2000(&self) -> f64 {
        self.to_tdb_duration().to_unit(Unit::Century)
    }

    #[must_use]
    /// Returns the number of days since Ephemeris Time (ET) J2000 (used for Archinal et al. rotations)
    /// :rtype: float
    pub fn to_et_days_since_j2000(&self) -> f64 {
        self.to_et_duration().to_unit(Unit::Day)
    }

    #[must_use]
    /// Returns the number of centuries since Ephemeris Time (ET) J2000 (used for Archinal et al. rotations)
    /// :rtype: float
    pub fn to_et_centuries_since_j2000(&self) -> f64 {
        self.to_et_duration().to_unit(Unit::Century)
    }

    #[must_use]
    /// Returns the duration since the start of the year
    /// :rtype: Duration
    pub fn duration_in_year(&self) -> Duration {
        let start_of_year = Self::from_gregorian(self.year(), 1, 1, 0, 0, 0, 0, self.time_scale);
        self.duration - start_of_year.duration
    }

    #[must_use]
    /// Returns the duration since midnight, in the time scale this epoch was initialized in.
    ///
    /// # Example
    /// ```
    /// use hifitime::{Epoch, TimeScale, TimeUnits};
    ///
    /// let epoch = Epoch::from_gregorian_hms(2022, 12, 1, 18, 11, 12, TimeScale::TDB);
    /// assert_eq!(epoch.time_of_day(), 18.hours() + 11.minutes() + 12.seconds());
    /// ```
    /// :rtype: Duration
    pub fn time_of_day(&self) -> Duration {
        // The duration counts from the reference epoch, which is at noon for ET and TDB, and it is
        // negative before that epoch. Counting whole days from a midnight handles both, and since
        // whole_days rounds toward negative infinity, the result is never negative.
        let since_midnight_ref = self.duration + self.time_scale.gregorian_epoch_offset();
        since_midnight_ref - since_midnight_ref.whole_days() * Unit::Day
    }

    #[must_use]
    /// Returns the number of days since the start of the year.
    /// :rtype: float
    pub fn day_of_year(&self) -> f64 {
        self.duration_in_year().to_unit(Unit::Day) + 1.0
    }

    #[must_use]
    /// Returns the number of days since the start of the Gregorian month in the current time scale.
    ///
    /// # Example
    /// ```
    /// use hifitime::Epoch;
    /// let dt = Epoch::from_gregorian_tai_at_midnight(2025, 7, 3);
    /// assert_eq!(dt.day_of_month(), 3);
    /// ```
    /// :rtype: int
    pub fn day_of_month(&self) -> u8 {
        self.to_gregorian(self.time_scale).2
    }

    #[must_use]
    /// Returns the number of Gregorian years of this epoch in the current time scale.
    /// :rtype: int
    pub fn year(&self) -> i32 {
        Self::compute_gregorian(self.duration, self.time_scale).0
    }

    #[must_use]
    /// Returns the year and the days in the year so far (days of year).
    /// :rtype: tuple
    pub fn year_days_of_year(&self) -> (i32, f64) {
        (self.year(), self.day_of_year())
    }

    /// Returns the hours of the Gregorian representation  of this epoch in the time scale it was initialized in.
    /// :rtype: int
    pub fn hours(&self) -> u64 {
        self.time_of_day().decompose().2
    }

    /// Returns the minutes of the Gregorian representation  of this epoch in the time scale it was initialized in.
    /// :rtype: int
    pub fn minutes(&self) -> u64 {
        self.time_of_day().decompose().3
    }

    /// Returns the seconds of the Gregorian representation  of this epoch in the time scale it was initialized in.
    /// :rtype: int
    pub fn seconds(&self) -> u64 {
        self.time_of_day().decompose().4
    }

    /// Returns the milliseconds of the Gregorian representation  of this epoch in the time scale it was initialized in.
    /// :rtype: int
    pub fn milliseconds(&self) -> u64 {
        self.time_of_day().decompose().5
    }

    /// Returns the microseconds of the Gregorian representation  of this epoch in the time scale it was initialized in.
    /// :rtype: int
    pub fn microseconds(&self) -> u64 {
        self.time_of_day().decompose().6
    }

    /// Returns the nanoseconds of the Gregorian representation  of this epoch in the time scale it was initialized in.
    /// :rtype: int
    pub fn nanoseconds(&self) -> u64 {
        self.time_of_day().decompose().7
    }

    /// :rtype: MonthName
    pub fn month_name(&self) -> MonthName {
        let month = Self::compute_gregorian(self.duration, self.time_scale).1;
        month.into()
    }

    #[cfg(feature = "std")]
    /// Returns this epoch in UTC in the RFC3339 format
    /// :rtype: str
    pub fn to_rfc3339(&self) -> String {
        let ts = TimeScale::UTC;
        let (y, mm, dd, hh, min, s, nanos) =
            Self::compute_gregorian(self.to_duration_in_time_scale(ts), ts);
        if nanos == 0 {
            format!("{y:04}-{mm:02}-{dd:02}T{hh:02}:{min:02}:{s:02}+00:00")
        } else {
            format!("{y:04}-{mm:02}-{dd:02}T{hh:02}:{min:02}:{s:02}.{nanos:09}+00:00")
        }
    }
}

#[cfg(not(kani))]
impl FromStr for Epoch {
    type Err = HifitimeError;

    /// Attempts to convert a string to an Epoch.
    ///
    /// Format identifiers:
    ///  + JD: Julian days
    ///  + MJD: Modified Julian days
    ///  + SEC: Seconds past a given epoch (e.g. SEC 17.2 TAI is 17.2 seconds past TAI Epoch)
    /// # Example
    /// ```
    /// use hifitime::Epoch;
    /// use core::str::FromStr;
    ///
    /// assert!(Epoch::from_str("JD 2452312.500372511 TDB").is_ok());
    /// assert!(Epoch::from_str("JD 2452312.500372511 ET").is_ok());
    /// assert!(Epoch::from_str("JD 2452312.500372511 TAI").is_ok());
    /// assert!(Epoch::from_str("MJD 51544.5 TAI").is_ok());
    /// assert!(Epoch::from_str("SEC 0.5 TAI").is_ok());
    /// assert!(Epoch::from_str("SEC 66312032.18493909 TDB").is_ok());
    /// ```
    fn from_str(s_in: &str) -> Result<Self, Self::Err> {
        let s = s_in.trim();

        if s.len() < 7 {
            // We need at least seven characters for a valid epoch
            Err(HifitimeError::Parse {
                source: ParsingError::UnknownFormat,
                details: "less than 7 characters",
            })
        } else {
            let format = if s.starts_with("JD") {
                "JD"
            } else if s.starts_with("MJD") {
                "MJD"
            } else if s.starts_with("SEC") {
                "SEC"
            } else {
                // Not a valid format, hopefully it's a Gregorian date.
                return Self::from_gregorian_str(s_in);
            };

            // This is a valid numerical format.
            // Check that we can safely slice the last 3 characters and the numeric part.
            if s.len() < 3 || !s.is_char_boundary(s.len() - 3) {
                return Err(HifitimeError::Parse {
                    source: ParsingError::UnknownFormat,
                    details: "invalid character boundary",
                });
            }

            // Parse the time scale from the last three characters (TS trims white spaces).
            let ts = TimeScale::from_str(&s[s.len() - 3..]).with_context(|_| ParseSnafu {
                details: "parsing from string",
            })?;
            // Iterate through the string to figure out where the numeric data starts and ends.
            let start_idx = format.len();
            let end_idx = s.len().saturating_sub(ts.formatted_len());
            if !s.is_char_boundary(end_idx) {
                return Err(HifitimeError::Parse {
                    source: ParsingError::UnknownFormat,
                    details: "invalid character boundary for numeric portion",
                });
            }
            let num_str = s[start_idx..end_idx].trim();
            let value: f64 = match lexical_core::parse(num_str.as_bytes()) {
                Ok(val) if f64::is_finite(val) => val,
                _ => {
                    return Err(HifitimeError::Parse {
                        source: ParsingError::ValueError,
                        details: "parsing as JD, MJD, or SEC",
                    })
                }
            };

            match format {
                "JD" => match ts {
                    TimeScale::ET => Ok(Self::from_jde_et(value)),
                    TimeScale::TAI => Ok(Self::from_jde_tai(value)),
                    TimeScale::TDB => Ok(Self::from_jde_tdb(value)),
                    TimeScale::UTC => Ok(Self::from_jde_utc(value)),
                    _ => Err(HifitimeError::Parse {
                        source: ParsingError::UnsupportedTimeSystem,
                        details: "for Julian Date",
                    }),
                },
                "MJD" => match ts {
                    TimeScale::TAI => Ok(Self::from_mjd_tai(value)),
                    TimeScale::UTC
                    | TimeScale::GPST
                    | TimeScale::BDT
                    | TimeScale::GST
                    | TimeScale::QZSST
                    | TimeScale::IRNSST => Ok(Self::from_mjd_in_time_scale(value, ts)),
                    _ => Err(HifitimeError::Parse {
                        source: ParsingError::UnsupportedTimeSystem,
                        details: "for Modified Julian Date",
                    }),
                },
                "SEC" => match ts {
                    TimeScale::TAI => Ok(Self::from_tai_seconds(value)),
                    TimeScale::ET => Ok(Self::from_et_seconds(value)),
                    TimeScale::TDB => Ok(Self::from_tdb_seconds(value)),
                    TimeScale::TT => Ok(Self::from_tt_seconds(value)),
                    ts => {
                        let secs = value * Unit::Second;
                        Ok(Self::from_duration(secs, ts))
                    }
                },
                _ => Err(HifitimeError::Parse {
                    source: ParsingError::UnknownFormat,
                    details: "suffix not understood",
                }),
            }
        }
    }
}

#[cfg(test)]
mod ut_epoch {

    use super::{Duration, Epoch};

    #[test]
    fn test_days_et_j2000() {
        /*
        WARNING: THIS ASSUMES THE UTC EPOCH in SPICE!
        Verification via SPICE: load naif0012.txt (contains leap seconds until 2017-JAN-1)
        In [6]: sp.str2et("2022-11-30 12:00:00")
        Out[6]: 723081669.183061
        In [7]: from hifitime import *
        In [8]: Unit.Second*723081669.183061
        Out[8]: 8369 days 1 min 9 s 183 ms 60 μs 992 ns @ 0x7fcd1559ef80
        In [9]: (Unit.Second*723081669.183061).to_unit(Unit.Day)
        Out[9]: 8369.000800729873
        In [10]: (Unit.Second*723081669.183061).to_unit(Unit.Century)
        Out[10]: 0.2291307542978747

         */
        let e = Epoch::from_tai_duration(Duration::from_parts(1, 723038437000000000));
        let days_d = e.to_et_days_since_j2000();
        let centuries_t = e.to_et_centuries_since_j2000();
        assert!((days_d - 8369.000800729873).abs() < f64::EPSILON);
        assert!((centuries_t - 0.2291307542978747).abs() < f64::EPSILON);
    }

    #[test]
    #[cfg(feature = "serde")]
    fn test_serdes() {
        let e = Epoch::from_gregorian_utc_at_midnight(2020, 01, 01);
        let content = r#""2020-01-01T00:00:00 UTC""#;
        assert_eq!(content, serde_json::to_string(&e).unwrap());
        let parsed: Epoch = serde_json::from_str(content).unwrap();
        assert_eq!(e, parsed);
    }
}

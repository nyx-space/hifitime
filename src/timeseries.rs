/*
 * Hifitime
 * Copyright (C) 2017-onward Christopher Rabotin <christopher.rabotin@gmail.com> et al. (cf. https://github.com/nyx-space/hifitime/graphs/contributors)
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 *
 * Documentation: https://nyxspace.com/
 */

use super::{Duration, Epoch};

use core::fmt;

#[cfg(not(feature = "std"))]
#[allow(unused_imports)] // Import is indeed used.
use num_traits::Float;

#[cfg(feature = "python")]
use pyo3::prelude::*;

/*

NOTE: This is taken from itertools: https://docs.rs/itertools-num/0.1.3/src/itertools_num/linspace.rs.html#78-93 .

*/

/// An iterator of a sequence of evenly spaced Epochs.
///
/// (Python documentation hints)
/// :type start: Epoch
/// :type end: Epoch
/// :type step: Duration
/// :type inclusive: bool
#[cfg_attr(kani, derive(kani::Arbitrary))]
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "python", pyclass)]
#[cfg_attr(feature = "python", pyo3(module = "hifitime"))]
pub struct TimeSeries {
    start: Epoch,
    duration: Duration,
    step: Duration,
    cur: i64,
    incl: bool,
}

impl TimeSeries {
    /// Return an iterator of evenly spaced Epochs, **inclusive** on start and **exclusive** on end.
    /// ```
    /// use hifitime::{Epoch, Unit, TimeSeries};
    /// let start = Epoch::from_gregorian_utc_at_midnight(2017, 1, 14);
    /// let end = Epoch::from_gregorian_utc_at_noon(2017, 1, 14);
    /// let step = Unit::Hour * 2;
    /// let time_series = TimeSeries::exclusive(start, end, step);
    /// let mut cnt = 0;
    /// for epoch in time_series {
    ///     println!("{}", epoch);
    ///     cnt += 1
    /// }
    /// assert_eq!(cnt, 6)
    /// ```
    #[inline]
    pub fn exclusive(start: Epoch, end: Epoch, step: Duration) -> TimeSeries {
        // Start one step prior to start because next() just moves forward
        Self {
            start,
            duration: end - start,
            step,
            cur: 0,
            incl: false,
        }
    }

    /// Returns first [Epoch] of this [TimeSeries], without consuming
    /// the iterator.
    #[inline]
    pub fn first_epoch(&self) -> Epoch {
        self.start
    }

    /// Returns last [Epoch] of this [TimeSeries], without consuming
    /// the iterator.
    #[inline]
    pub fn last_epoch(&self) -> Epoch {
        let mut epoch = self.start + self.duration;
        if !self.incl {
            // remove one step
            epoch -= self.step;
        }
        epoch
    }

    /// Return an iterator of evenly spaced Epochs, inclusive on start **and** on end.
    /// ```
    /// use hifitime::{Epoch, Unit, TimeSeries};
    /// let start = Epoch::from_gregorian_utc_at_midnight(2017, 1, 14);
    /// let end = Epoch::from_gregorian_utc_at_noon(2017, 1, 14);
    /// let step = Unit::Hour * 2;
    /// let time_series = TimeSeries::inclusive(start, end, step);
    /// let mut cnt = 0;
    /// for epoch in time_series {
    ///     println!("{}", epoch);
    ///     cnt += 1
    /// }
    /// assert_eq!(cnt, 7)
    /// ```
    #[inline]
    pub fn inclusive(start: Epoch, end: Epoch, step: Duration) -> TimeSeries {
        // Start one step prior to start because next() just moves forward
        Self {
            start,
            duration: end - start,
            step,
            cur: 0,
            incl: true,
        }
    }
}

impl fmt::Display for TimeSeries {
    // Prints this duration with automatic selection of the units, i.e. everything that isn't zero is ignored
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "TimeSeries [{} : {} : {}]",
            self.start,
            if self.incl {
                self.start + self.duration
            } else {
                self.start + self.duration - self.step
            },
            self.step
        )
    }
}

impl fmt::LowerHex for TimeSeries {
    /// Prints the Epoch in TAI
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "TimeSeries [{:x} : {:x} : {}]",
            self.start,
            if self.incl {
                self.start + self.duration
            } else {
                self.start + self.duration - self.step
            },
            self.step
        )
    }
}

impl fmt::UpperHex for TimeSeries {
    /// Prints the Epoch in TT
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "TimeSeries [{:X} : {:X} : {}]",
            self.start,
            if self.incl {
                self.start + self.duration
            } else {
                self.start + self.duration - self.step
            },
            self.step
        )
    }
}

impl fmt::LowerExp for TimeSeries {
    /// Prints the Epoch in TDB
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "TimeSeries [{:e} : {:e} : {}]",
            self.start,
            if self.incl {
                self.start + self.duration
            } else {
                self.start + self.duration - self.step
            },
            self.step
        )
    }
}

impl fmt::UpperExp for TimeSeries {
    /// Prints the Epoch in ET
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "TimeSeries [{:E} : {:E} : {}]",
            self.start,
            if self.incl {
                self.start + self.duration
            } else {
                self.start + self.duration - self.step
            },
            self.step
        )
    }
}

impl fmt::Pointer for TimeSeries {
    /// Prints the Epoch in UNIX
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "TimeSeries [{:p} : {:p} : {}]",
            self.start,
            if self.incl {
                self.start + self.duration
            } else {
                self.start + self.duration - self.step
            },
            self.step
        )
    }
}

impl fmt::Octal for TimeSeries {
    /// Prints the Epoch in GPS
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "TimeSeries [{:o} : {:o} : {}]",
            self.start,
            if self.incl {
                self.start + self.duration
            } else {
                self.start + self.duration - self.step
            },
            self.step
        )
    }
}

#[cfg(feature = "python")]
#[pymethods]
impl TimeSeries {
    #[new]
    /// Return an iterator of evenly spaced Epochs
    /// If inclusive is set to true, this iterator is inclusive on start **and** on end.
    /// If inclusive is set to false, only the start epoch is included in the iteration.
    fn new_py(start: Epoch, end: Epoch, step: Duration, inclusive: bool) -> Self {
        if inclusive {
            Self::inclusive(start, end, step)
        } else {
            Self::exclusive(start, end, step)
        }
    }

    fn __getnewargs__(&self) -> Result<(Epoch, Epoch, Duration, bool), PyErr> {
        Ok((self.start, self.start + self.duration, self.step, self.incl))
    }

    fn __iter__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }

    fn __next__(mut slf: PyRefMut<'_, Self>) -> Option<Epoch> {
        slf.next()
    }

    fn __str__(&self) -> String {
        format!("{self}")
    }

    fn __repr__(&self) -> String {
        format!("{self:?} @ {self:p}")
    }

    #[cfg(feature = "python")]
    fn __eq__(&self, other: Self) -> bool {
        *self == other
    }
}

impl Iterator for TimeSeries {
    type Item = Epoch;

    #[inline]
    fn next(&mut self) -> Option<Epoch> {
        let next_offset = self.cur * self.step;
        if (!self.incl && next_offset >= self.duration)
            || (self.incl && next_offset > self.duration)
        {
            None
        } else {
            self.cur += 1;
            Some(self.start + next_offset)
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.len();
        (len, (len != usize::MAX).then_some(len))
    }
}

impl DoubleEndedIterator for TimeSeries {
    #[inline]
    fn next_back(&mut self) -> Option<Epoch> {
        self.cur += 1;
        // Offset from the end of the iterator.
        //
        // For an inclusive series the final epoch sits exactly at `duration`,
        // so the backward walk must start there (zero offset). For an exclusive
        // series the final epoch is one step inside the range, so it starts one
        // step in.
        let offset = if self.incl {
            (self.cur - 1) * self.step
        } else {
            self.cur * self.step
        };
        if offset > self.duration {
            None
        } else {
            Some(self.start + self.duration - offset)
        }
    }
}

impl ExactSizeIterator for TimeSeries
where
    TimeSeries: Iterator,
{
    fn len(&self) -> usize {
        let duration = self.duration.total_nanoseconds();
        let step = self.step.total_nanoseconds();
        if duration < 0 || (duration == 0 && !self.incl) {
            return 0;
        }
        if step <= 0 {
            // The offset never passes the end: this series does not terminate.
            return usize::MAX;
        }
        let total = if self.incl {
            duration / step + 1
        } else {
            // Ceiling division: a partial last step still yields an epoch.
            (duration + step - 1) / step
        };
        usize::try_from((total - i128::from(self.cur)).max(0)).unwrap_or(usize::MAX)
    }
}

#[cfg(test)]
mod tests {
    use crate::{Epoch, TimeSeries, Unit};

    #[test]
    fn test_exclusive_timeseries() {
        let start = Epoch::from_gregorian_utc_at_midnight(2017, 1, 14);
        let end = Epoch::from_gregorian_utc_at_noon(2017, 1, 14);
        let step = Unit::Hour * 2;

        let mut count = 0;
        let time_series = TimeSeries::exclusive(start, end, step);

        assert_eq!(time_series.first_epoch(), start, "invalid first epoch");
        assert_eq!(time_series.last_epoch(), end - step, "invalid last epoch");

        for epoch in time_series {
            if count == 0 {
                assert_eq!(
                    epoch, start,
                    "Starting epoch of exclusive time series is wrong"
                );
            } else if count == 5 {
                assert_ne!(epoch, end, "Ending epoch of exclusive time series is wrong");
            }
            #[cfg(feature = "std")]
            println!("tests::exclusive_timeseries::{epoch}");
            count += 1;
        }

        assert_eq!(count, 6, "Should have five items in this iterator");
    }

    #[test]
    fn test_inclusive_timeseries() {
        let start = Epoch::from_gregorian_utc_at_midnight(2017, 1, 14);
        let end = Epoch::from_gregorian_utc_at_noon(2017, 1, 14);
        let step = Unit::Hour * 2;

        let mut count = 0;
        let time_series = TimeSeries::inclusive(start, end, step);

        assert_eq!(time_series.first_epoch(), start, "invalid first epoch");
        assert_eq!(time_series.last_epoch(), end, "invalid last epoch");

        for epoch in time_series {
            if count == 0 {
                assert_eq!(
                    epoch, start,
                    "Starting epoch of inclusive time series is wrong"
                );
            } else if count == 6 {
                assert_eq!(epoch, end, "Ending epoch of inclusive time series is wrong");
            }
            #[cfg(feature = "std")]
            println!("tests::inclusive_timeseries::{epoch}");
            count += 1;
        }

        assert_eq!(count, 7, "Should have six items in this iterator");
    }

    #[test]
    fn gh131_regression() {
        let start = Epoch::from_gregorian_utc(2022, 7, 14, 2, 56, 11, 228271007);
        let step = 0.5 * Unit::Microsecond;
        let steps = 1_000_000_000;
        let end = start + steps * step; // This is 500 ms later
        let times = TimeSeries::exclusive(start, end, step);
        // An _exclusive_ time series skips the end epoch, so it's the steps count
        assert_eq!(times.len(), steps as usize);
        assert_eq!(times.len(), times.size_hint().0);

        // An _inclusive_ time series also yields the end epoch, so it's one more
        let times = TimeSeries::inclusive(start, end, step);
        assert_eq!(times.len(), steps as usize + 1);
        assert_eq!(times.len(), times.size_hint().0);
    }

    #[test]
    fn len_matches_remaining_items() {
        let start = Epoch::from_gregorian_utc_at_midnight(2020, 1, 1);
        let step = 1 * Unit::Hour;
        // Whole number of steps, partial last step, empty and reversed bounds.
        for minutes in [0, 30, 60, 90, 240, -60] {
            let end = start + minutes * Unit::Minute;
            for mut times in [
                TimeSeries::exclusive(start, end, step),
                TimeSeries::inclusive(start, end, step),
            ] {
                loop {
                    let len = times.len();
                    assert_eq!(times.size_hint(), (len, Some(len)));
                    assert_eq!(len, times.clone().count(), "{times}");
                    if times.next().is_none() {
                        break;
                    }
                }
            }
        }
    }

    #[test]
    fn len_after_exhausting_from_back() {
        let start = Epoch::from_gregorian_utc_at_midnight(2020, 1, 1);
        let mut times = TimeSeries::exclusive(start, start + 4 * Unit::Hour, 1 * Unit::Hour);
        while times.next_back().is_some() {}
        // `next_back` advances the counter even when it returns `None`,
        // so the counter ends past the total and `len()` must clamp to zero.
        assert!(times.next_back().is_none());
        assert_eq!(times.len(), 0);
        assert_eq!(times.size_hint(), (0, Some(0)));
    }

    #[test]
    fn len_sizes_a_buffer_filled_by_index() {
        // Preallocating from `len()` and filling by index panicked with
        // "index out of bounds" when `len()` undercounted the epochs.
        let start = Epoch::from_gregorian_utc_at_midnight(2020, 1, 1);
        for times in [
            TimeSeries::inclusive(start, start + 12 * Unit::Hour, 2 * Unit::Hour),
            TimeSeries::exclusive(start, start + 90 * Unit::Minute, 1 * Unit::Hour),
        ] {
            // Fixed backing array: these tests also run without `std`.
            let mut storage = [start; 8];
            let epochs = &mut storage[..times.len()];
            for (i, epoch) in times.clone().enumerate() {
                epochs[i] = epoch;
            }
            assert!(times.eq(epochs.iter().copied()));
        }
    }

    #[test]
    fn ts_over_leap_second() {
        let start = Epoch::from_gregorian_utc(2016, 12, 31, 23, 59, 59, 0);
        let end = start + Unit::Second * 5;
        let step = Unit::Second * 1;

        let times = TimeSeries::exclusive(start, end, step);
        let expect_end = start + Unit::Second * 4;
        let mut cnt = 0;
        let mut cur_epoch = start;

        assert_eq!(times.first_epoch(), start, "invalid first epoch");
        assert_eq!(times.last_epoch(), end - step, "invalid last epoch");

        for epoch in times {
            cnt += 1;
            cur_epoch = epoch;
        }

        assert_eq!(cnt, 5); // Five because the first item is always inclusive
        assert_eq!(cur_epoch, expect_end, "incorrect last item in iterator");
    }

    #[test]
    fn ts_backward() {
        let start = Epoch::from_gregorian_utc(2015, 1, 1, 12, 0, 0, 0);
        let end = start + Unit::Second * 5;
        let step = Unit::Second * 1;
        let times = TimeSeries::exclusive(start, end, step);
        let mut cnt = 0;
        let mut cur_epoch = start;

        assert_eq!(times.first_epoch(), start, "invalid first epoch");
        assert_eq!(times.last_epoch(), end - step, "invalid last epoch");

        for epoch in times.rev() {
            cnt += 1;
            cur_epoch = epoch;
            let expect = start + Unit::Second * (5 - cnt);
            assert_eq!(expect, epoch, "incorrect item in iterator");
        }

        assert_eq!(cnt, 5); // Five because the first item is always inclusive
        assert_eq!(cur_epoch, start, "incorrect last item in iterator");
    }

    #[cfg(feature = "std")]
    #[test]
    fn ts_backward_inclusive() {
        let start = Epoch::from_gregorian_utc(2015, 1, 1, 12, 0, 0, 0);
        let end = start + Unit::Second * 5;
        let step = Unit::Second * 1;

        // The inclusive series is `start, start+1s, ..., end` (six epochs).
        // Reversing it must yield those same epochs from `end` down to `start`,
        // never an epoch outside the `[start, end]` range.
        let forward: Vec<Epoch> = TimeSeries::inclusive(start, end, step).collect();
        let mut backward: Vec<Epoch> = TimeSeries::inclusive(start, end, step).rev().collect();
        backward.reverse();
        assert_eq!(
            forward, backward,
            "reversed inclusive series must match the forward series"
        );

        let times = TimeSeries::inclusive(start, end, step);
        let mut cnt = 0;
        let mut cur_epoch = end;
        for epoch in times.rev() {
            // First reversed item must be the end epoch, then one step less each time.
            let expect = end - Unit::Second * cnt;
            assert_eq!(expect, epoch, "incorrect item in reversed iterator");
            cnt += 1;
            cur_epoch = epoch;
        }

        assert_eq!(cnt, 6); // Six: inclusive on both start and end.
        assert_eq!(cur_epoch, start, "reversed iterator must end at start");
    }
}

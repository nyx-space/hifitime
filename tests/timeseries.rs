extern crate hifitime;

use hifitime::{Duration, Epoch, TimeSeries, TimeUnits, Unit};

#[test]
fn test_timeseries() {
    let start = Epoch::from_gregorian_utc_at_midnight(2017, 1, 14);
    let end = Epoch::from_gregorian_utc_at_noon(2017, 1, 14);
    let step = Unit::Hour * 2;

    let mut count = 0;
    let time_series = TimeSeries::exclusive(start, end, step);

    assert_eq!(time_series.first_epoch(), start);
    assert_eq!(time_series.last_epoch(), end - step);

    assert_eq!(
        format!("{time_series}"),
        "TimeSeries [2017-01-14T00:00:00 UTC : 2017-01-14T10:00:00 UTC : 2 h]"
    );

    assert_eq!(
        format!("{time_series:x}"),
        "TimeSeries [2017-01-14T00:00:37 TAI : 2017-01-14T10:00:37 TAI : 2 h]"
    );

    assert_eq!(
        format!("{time_series:X}"),
        "TimeSeries [2017-01-14T00:01:09.184000000 TT : 2017-01-14T10:01:09.184000000 TT : 2 h]"
    );

    assert_eq!(
        format!("{time_series:e}"),
        "TimeSeries [2017-01-14T00:01:09.184299750 TDB : 2017-01-14T10:01:09.184311622 TDB : 2 h]"
    );

    assert_eq!(
        format!("{time_series:E}"),
        "TimeSeries [2017-01-14T00:01:09.184304724 ET : 2017-01-14T10:01:09.184316581 ET : 2 h]"
    );

    assert_eq!(
        format!("{time_series:o}"),
        "TimeSeries [1168387218000000000 : 1168423218000000000 : 2 h]"
    );

    assert_eq!(
        format!("{time_series:p}"),
        "TimeSeries [1484352000 : 1484388000 : 2 h]"
    );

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
        println!("{epoch}");
        count += 1;
    }

    assert_eq!(count, 6, "Should have five items in this iterator");

    count = 0;
    let time_series = TimeSeries::inclusive(start, end, step);

    assert_eq!(time_series.first_epoch(), start);
    assert_eq!(time_series.last_epoch(), end);

    assert_eq!(
        format!("{time_series}"),
        "TimeSeries [2017-01-14T00:00:00 UTC : 2017-01-14T12:00:00 UTC : 2 h]"
    );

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
        println!("{epoch}");
        count += 1;
    }

    assert_eq!(count, 7, "Should have six items in this iterator");
}

#[test]
fn octal_format_pre_gps() {
    // {:o} on a TimeSeries formats both bound epochs in GPS nanoseconds; a series
    // starting before the GPS epoch (1980-01-06) used to panic.
    let start = Epoch::from_gregorian_utc_at_midnight(1970, 1, 1);
    let end = Epoch::from_gregorian_utc_at_midnight(1971, 1, 1);
    let series = TimeSeries::inclusive(start, end, Duration::from_days(1.0));
    assert_eq!(
        format!("{series:o}"),
        "TimeSeries [-315964819000000000 : -284428819000000000 : 1 day]"
    );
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

    assert_eq!(times.first_epoch(), start);
    assert_eq!(times.last_epoch(), end - step);

    // An _inclusive_ time series also yields the end epoch, so it's one more
    let times = TimeSeries::inclusive(start, end, step);
    assert_eq!(times.len(), steps as usize + 1);
    assert_eq!(times.len(), times.size_hint().0);

    assert_eq!(times.first_epoch(), start);
    assert_eq!(times.last_epoch(), end);
}

#[test]
fn gh154_reciprocity() {
    use core::str::FromStr;

    for epoch in TimeSeries::inclusive(
        Epoch::from_str("1970-03-02T00:00:00 UTC").unwrap(),
        Epoch::from_str("2023-01-01 00:00:00 UTC").unwrap(),
        30.days(),
    ) {
        #[cfg(feature = "std")]
        println!("{epoch:x}");
        let formatted = format!("{epoch:x}");
        let rebuilt = Epoch::from_str(&formatted).unwrap();
        assert_eq!(rebuilt, epoch, "got: {rebuilt:x}\nexp: {epoch:x}");
    }
}

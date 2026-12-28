#[cfg(feature = "std")]
extern crate core;

use hifitime::{
    is_gregorian_valid, Duration, Epoch, HifitimeError, ParsingError, Polynomial, TimeScale,
    TimeUnits, Unit, Weekday, BDT_REF_EPOCH, DAYS_GPS_TAI_OFFSET, DAYS_PER_YEAR, GPST_REF_EPOCH,
    GST_REF_EPOCH, J1900_REF_EPOCH, J2000_REF_EPOCH, JD_J2000, MJD_J1900, MJD_J2000, MJD_OFFSET,
    SECONDS_BDT_TAI_OFFSET, SECONDS_GPS_TAI_OFFSET, SECONDS_GPS_TAI_OFFSET_I64,
    SECONDS_GST_TAI_OFFSET, SECONDS_PER_DAY,
};

use hifitime::efmt::{Format, Formatter};
use sofars::ts::{tdbtcb, tttcg};

#[test]
fn test_basic_ops() {
    let utc_epoch = Epoch::from_gregorian_utc_at_midnight(2017, 1, 14) + 1 * Unit::Second;
    let epoch_bis = Epoch::from_gregorian_utc_hms(2017, 1, 14, 00, 00, 1);
    assert_eq!(utc_epoch, epoch_bis);
}

#[test]
fn test_const_ops() {
    // Tests that multiplying a constant with a unit returns the correct number in that same unit
    let mjd_offset = MJD_OFFSET * Unit::Day;
    assert!((mjd_offset.to_unit(Unit::Day) - MJD_OFFSET).abs() < f64::EPSILON);
    let j2000_mjd = MJD_J2000 * Unit::Day;
    assert!((j2000_mjd.to_unit(Unit::Day) - MJD_J2000).abs() < f64::EPSILON);
}

#[allow(clippy::float_equality_without_abs)]
#[test]
fn utc_epochs() {
    assert!(Epoch::from_mjd_tai(MJD_J1900).to_tai_seconds() < f64::EPSILON);
    assert!((Epoch::from_mjd_tai(MJD_J1900).to_mjd_tai_days() - MJD_J1900).abs() < f64::EPSILON);

    // Tests are chronological dates.
    // All of the following examples are cross validated against NASA HEASARC,
    // referred to as "X-Val" for "cross validation."

    // X-Val: 03 January 1938 04:12:48 - https://www.timeanddate.com/date/durationresult.html?m1=1&d1=1&y1=1900&m2=1&d2=03&y2=1938&h1=0&i1=0&s1=0&h2=4&i2=12&s2=48
    let this_epoch = Epoch::from_tai_seconds(1_199_333_568.0);
    let epoch_utc = Epoch::maybe_from_gregorian_utc(1938, 1, 3, 4, 12, 48, 0).expect("init epoch");
    assert_eq!(epoch_utc, this_epoch, "Incorrect epoch");

    // X-Val: 28 February 1938 00:00:00 - https://www.timeanddate.com/date/durationresult.html?m1=1&d1=1&y1=1900&m2=02&d2=28&y2=1938&h1=0&i1=0&s1=0&h2=0&i2=0&s2=0
    let this_epoch = Epoch::from_tai_seconds(1_204_156_800.0);
    let epoch_utc =
        Epoch::maybe_from_gregorian_utc(1938, 2, 28, 00, 00, 00, 0).expect("init epoch");
    assert_eq!(epoch_utc, this_epoch, "Incorrect epoch");

    // 28 February 1938 23:59:59 (no X-Val: took the next test and subtracted one second)
    let this_epoch = Epoch::from_tai_seconds(1_204_243_199.0);
    let epoch_utc =
        Epoch::maybe_from_gregorian_utc(1938, 2, 28, 23, 59, 59, 0).expect("init epoch");
    assert_eq!(epoch_utc, this_epoch, "Incorrect epoch");
    // X-Val: 01 March 1938 00:00:00 - https://www.timeanddate.com/date/durationresult.html?m1=1&d1=1&y1=1900&m2=3&d2=01&y2=1938&h1=0&i1=0&s1=0&h2=4&i2=12&s2=48
    let this_epoch = Epoch::from_tai_seconds(1_204_243_200.0);
    let epoch_utc = Epoch::maybe_from_gregorian_utc(1938, 3, 1, 00, 00, 00, 0).expect("init epoch");
    assert_eq!(epoch_utc, this_epoch, "Incorrect epoch");
    // X-Val: 31 March 1938 04:12:48 - https://www.timeanddate.com/date/durationresult.html?m1=1&d1=1&y1=1900&m2=03&d2=31&y2=1938&h1=0&i1=0&s1=0&h2=4&i2=12&s2=48
    let this_epoch = Epoch::from_tai_seconds(1_206_850_368.0);
    let epoch_utc = Epoch::maybe_from_gregorian_utc(1938, 3, 31, 4, 12, 48, 0).expect("init epoch");
    assert_eq!(epoch_utc, this_epoch, "Incorrect epoch");
    // X-Val: 24 June 1938 04:12:48 - https://www.timeanddate.com/date/durationresult.html?m1=1&d1=1&y1=1900&m2=6&d2=24&y2=1938&h1=0&i1=0&s1=0&h2=4&i2=12&s2=48
    let this_epoch = Epoch::from_tai_seconds(1_214_194_368.0);
    let epoch_utc = Epoch::maybe_from_gregorian_utc(1938, 6, 24, 4, 12, 48, 0).expect("init epoch");
    assert_eq!(epoch_utc, this_epoch, "Incorrect epoch");

    // X-Val: 31 August 1938 04:12:48 - https://www.timeanddate.com/date/durationresult.html?m1=1&d1=1&y1=1900&m2=8&d2=31&y2=1938&h1=0&i1=0&s1=0&h2=4&i2=12&s2=48
    let this_epoch = Epoch::from_tai_seconds(1_220_069_568.0);
    let epoch_utc = Epoch::maybe_from_gregorian_utc(1938, 8, 31, 4, 12, 48, 0).expect("init epoch");
    assert_eq!(epoch_utc, this_epoch, "Incorrect epoch");
    // X-Val: 31 December 1938 04:12:48 - https://www.timeanddate.com/date/durationresult.html?m1=1&d1=1&y1=1900&m2=12&d2=31&y2=1938&h1=0&i1=0&s1=0&h2=4&i2=12&s2=48
    let this_epoch = Epoch::from_tai_seconds(1_230_610_368.0);
    let epoch_utc =
        Epoch::maybe_from_gregorian_utc(1938, 12, 31, 4, 12, 48, 0).expect("init epoch");
    assert_eq!(epoch_utc, this_epoch, "Incorrect epoch");

    // X-Val: 01 January 1939 04:12:48 - https://www.timeanddate.com/date/durationresult.html?m1=1&d1=1&y1=1900&m2=01&d2=1&y2=1939&h1=0&i1=0&s1=0&h2=4&i2=12&s2=48
    let this_epoch = Epoch::from_tai_seconds(1_230_696_768.0);
    let epoch_utc = Epoch::maybe_from_gregorian_utc(1939, 1, 1, 4, 12, 48, 0).expect("init epoch");
    assert_eq!(epoch_utc, this_epoch, "Incorrect epoch");

    // X-Val: 01 March 1939 04:12:48 - https://www.timeanddate.com/date/durationresult.html?m1=1&d1=1&y1=1900&m2=3&d2=1&y2=1939&h1=0&i1=0&s1=0&h2=4&i2=12&s2=48
    let this_epoch = Epoch::from_tai_seconds(1_235_794_368.0);
    let epoch_utc = Epoch::maybe_from_gregorian_utc(1939, 3, 1, 4, 12, 48, 0).expect("init epoch");
    assert_eq!(epoch_utc, this_epoch, "Incorrect epoch");
    // X-Val: 01 March 1940 04:12:48 - https://www.timeanddate.com/date/durationresult.html?m1=1&d1=1&y1=1900&m2=3&d2=1&y2=1940&h1=0&i1=0&s1=0&h2=4&i2=12&s2=48
    let this_epoch = Epoch::from_tai_seconds(1_267_416_768.0);
    let epoch_utc = Epoch::maybe_from_gregorian_utc(1940, 3, 1, 4, 12, 48, 0).expect("init epoch");
    assert_eq!(epoch_utc, this_epoch, "Incorrect epoch");

    // X-Val: 01 February 1939 04:12:48 - https://www.timeanddate.com/date/durationresult.html?m1=1&d1=1&y1=1900&m2=2&d2=1&y2=1939&h1=0&i1=0&s1=0&h2=4&i2=12&s2=48
    let this_epoch = Epoch::from_tai_seconds(1_233_375_168.0);
    let epoch_utc = Epoch::maybe_from_gregorian_utc(1939, 2, 1, 4, 12, 48, 0).expect("init epoch");
    assert_eq!(epoch_utc, this_epoch, "Incorrect epoch");

    // X-Val: 01 February 1940 04:12:48 - https://www.timeanddate.com/date/durationresult.html?m1=1&d1=1&y1=1900&m2=2&d2=01&y2=1940&h1=0&i1=0&s1=0&h2=4&i2=12&s2=48
    let this_epoch = Epoch::from_tai_seconds(1_264_911_168.0);
    let epoch_utc = Epoch::maybe_from_gregorian_utc(1940, 2, 1, 4, 12, 48, 0).expect("init epoch");
    assert_eq!(epoch_utc, this_epoch, "Incorrect epoch");

    // X-Val: 28 February 1940 04:12:48 - https://www.timeanddate.com/date/durationresult.html?m1=1&d1=1&y1=1900&m2=2&d2=28&y2=1940&h1=0&i1=0&s1=0&h2=4&i2=12&s2=48
    let this_epoch = Epoch::from_tai_seconds(1_267_243_968.0);
    let epoch_utc = Epoch::maybe_from_gregorian_utc(1940, 2, 28, 4, 12, 48, 0).expect("init epoch");
    assert_eq!(epoch_utc, this_epoch, "Incorrect epoch");

    // X-Val: 29 February 1940 04:12:48 - https://www.timeanddate.com/date/durationresult.html?m1=1&d1=1&y1=1900&m2=2&d2=29&y2=1940&h1=0&i1=0&s1=0&h2=04&i2=12&s2=48
    let this_epoch = Epoch::from_tai_seconds(1_267_330_368.0);
    let epoch_utc = Epoch::maybe_from_gregorian_utc(1940, 2, 29, 4, 12, 48, 0).expect("init epoch");
    assert_eq!(epoch_utc, this_epoch, "Incorrect epoch");

    // Test the specific leap second times
    let epoch_from_tai_secs = Epoch::from_gregorian_tai_at_midnight(1972, 1, 1);
    assert!(epoch_from_tai_secs.to_tai_seconds() - 2_272_060_800.0 < f64::EPSILON);
    let epoch_from_tai_greg = Epoch::from_tai_seconds(2_272_060_800.0);
    assert_eq!(epoch_from_tai_greg, epoch_from_tai_secs, "Incorrect epoch");

    // Check that second leap second happens
    let epoch_from_utc_greg = Epoch::from_gregorian_utc_hms(1972, 6, 30, 23, 59, 59);
    let epoch_from_utc_greg1 = Epoch::from_gregorian_utc_hms(1972, 7, 1, 0, 0, 0);
    assert!(
        (epoch_from_utc_greg1.to_tai_seconds() - epoch_from_utc_greg.to_tai_seconds() - 2.0).abs()
            < f64::EPSILON
    );

    // Just prior to the 2017 leap second, there should be an offset of 36 seconds between UTC and TAI
    let this_epoch = Epoch::from_tai_seconds(3_692_217_599.0);
    let epoch_utc = Epoch::from_gregorian_utc_hms(2016, 12, 31, 23, 59, 23);
    assert_eq!(epoch_utc, this_epoch, "Incorrect epoch");
    assert!(this_epoch.to_tai_seconds() - epoch_utc.to_utc_seconds() - 36.0 < f64::EPSILON);

    // Just after to the 2017 leap second, there should be an offset of 37 seconds between UTC and TAI
    let this_epoch = Epoch::from_tai_seconds(3_692_217_600.0);
    let epoch_utc = Epoch::from_gregorian_utc_hms(2016, 12, 31, 23, 59, 24);

    assert_eq!(epoch_utc, this_epoch, "Incorrect epoch");
    assert!(this_epoch.to_tai_seconds() - epoch_utc.to_utc_seconds() - 37.0 < f64::EPSILON);

    let mut this_epoch = Epoch::from_tai_seconds(3_692_217_600.0);
    let epoch_utc = Epoch::from_gregorian_utc_hms(2016, 12, 31, 23, 59, 24);
    assert_eq!(epoch_utc, this_epoch, "Incorrect epoch");
    this_epoch += Unit::Second * 3600.0;
    assert_eq!(
        this_epoch,
        Epoch::from_gregorian_utc_hms(2017, 1, 1, 0, 59, 23),
        "Incorrect epoch when adding an hour across leap second"
    );
    this_epoch -= Unit::Hour;
    assert_eq!(epoch_utc, this_epoch, "Incorrect epoch after sub");
    // Revert and then subassign with duration
    this_epoch += Unit::Hour;
    this_epoch -= 1 * Unit::Hour;
    assert_eq!(epoch_utc, this_epoch, "Incorrect epoch after sub");

    let this_epoch = Epoch::from_gregorian_tai_at_midnight(2020, 1, 1);
    assert!((this_epoch.to_jde_tai_days() - 2_458_849.5).abs() < f64::EPSILON)
}

#[allow(clippy::float_equality_without_abs)]
#[test]
fn utc_tai() {
    // General note: TAI "ahead" of UTC means that there are _less_ TAI seconds since epoch for a given date
    // than there are seconds for that UTC epoch: the same TAI time happens _before_ that UTC time.

    // flp = first leap second
    let flp_from_secs_tai = Epoch::from_tai_seconds(2_272_060_800.0);
    let flp_from_greg_tai = Epoch::from_gregorian_tai_at_midnight(1972, 1, 1);
    assert_eq!(flp_from_secs_tai, flp_from_greg_tai);
    // Right after the discontinuity, UTC time should be ten seconds behind TAI, i.e. TAI is ten seconds ahead of UTC
    // In other words, the following date times are equal:
    let in_tai = Epoch::from_gregorian_tai_hms(1972, 1, 1, 0, 0, 10);
    let in_utc = Epoch::from_gregorian_utc_at_midnight(1972, 1, 1);
    assert_eq!(
        in_tai, in_utc,
        "UTC discontinuity failed:\n{:?}\t{:?}",
        in_tai.duration, in_utc.duration
    );
    // Noon UTC after the first leap second is in fact ten seconds _after_ noon TAI.
    // Hence, there are as many TAI seconds since Epoch between UTC Noon and TAI Noon + 10s.
    assert!(
        Epoch::from_gregorian_utc_at_noon(1972, 1, 1)
            > Epoch::from_gregorian_tai_at_noon(1972, 1, 1),
        "TAI is not ahead of UTC (via PartialEq) at noon after first leap second"
    );
    assert_eq!(
        Epoch::from_gregorian_utc_at_noon(1972, 1, 1)
            .min(Epoch::from_gregorian_tai_at_noon(1972, 1, 1)),
        Epoch::from_gregorian_tai_at_noon(1972, 1, 1),
        "TAI is not ahead of UTC (via PartialEq) at noon after first leap second"
    );
    assert_eq!(
        Epoch::from_gregorian_utc_at_noon(1972, 1, 1)
            .max(Epoch::from_gregorian_tai_at_noon(1972, 1, 1)),
        Epoch::from_gregorian_utc_at_noon(1972, 1, 1),
        "TAI is not ahead of UTC (via PartialEq) at noon after first leap second"
    );

    assert!(
        flp_from_secs_tai.to_tai_seconds() > flp_from_secs_tai.to_utc_seconds(),
        "TAI is not ahead of UTC (via function call)"
    );
    assert!(
        (flp_from_secs_tai.to_tai_seconds() - flp_from_secs_tai.to_utc_seconds() - 10.0)
            < f64::EPSILON,
        "TAI is not ahead of UTC"
    );

    // Check that all of the TAI/UTC time differences are of 37.0 as of today.
    let epoch_utc = Epoch::from_gregorian_utc_hms(2019, 8, 1, 20, 10, 23);
    let epoch_tai = Epoch::from_gregorian_tai_hms(2019, 8, 1, 20, 10, 23);
    assert!(epoch_tai < epoch_utc, "TAI is not ahead of UTC");
    let delta: Duration = epoch_utc - epoch_tai - Unit::Second * 37.0;
    assert!(delta < Unit::Nanosecond, "TAI is not ahead of UTC");
    assert!(
        (epoch_utc.to_tai_seconds() - epoch_tai.to_tai_seconds() - 37.0).abs() < f64::EPSILON,
        "TAI is not ahead of UTC"
    );
    assert!(
        (epoch_utc.to_utc_seconds() - epoch_tai.to_utc_seconds() - 37.0).abs() < f64::EPSILON,
        "TAI is not ahead of UTC"
    );

    // Test from_utc_seconds and from_utc_days. Any effects from leap seconds
    // should have no bearing when testing two "from UTC" methods.
    assert_eq!(
        Epoch::from_gregorian_utc_at_midnight(1972, 1, 1),
        Epoch::from_utc_seconds(2_272_060_800.0)
    );
    assert_eq!(
        Epoch::from_gregorian_utc_hms(1972, 1, 1, 0, 0, 10),
        Epoch::from_utc_seconds(2_272_060_810.0)
    );
    assert_eq!(
        Epoch::from_gregorian_utc_at_midnight(1972, 1, 1),
        Epoch::from_utc_days(26297.0)
    );

    let now = Epoch::from_gregorian_tai_hms(2019, 8, 24, 3, 49, 9);
    assert!(
        now.to_tai_seconds() > now.to_utc_seconds(),
        "TAI is not ahead of UTC"
    );
    assert!((now.to_tai_seconds() - now.to_utc_seconds() - 37.0).abs() < f64::EPSILON);
    assert!(
        now.to_tai_seconds() > now.to_gpst_seconds(),
        "TAI is not ahead of GPS Time"
    );
}

#[test]
fn julian_epoch() {
    // X-Val: https://heasarc.gsfc.nasa.gov/cgi-bin/Tools/xTime/xTime.pl?time_in_i=1900-01-01+00%3A00%3A00&time_in_c=&time_in_d=&time_in_j=&time_in_m=&time_in_sf=&time_in_wf=&time_in_sl=&time_in_snu=&time_in_s=&time_in_h=&time_in_n=&time_in_f=&time_in_sz=&time_in_ss=&time_in_sn=&timesys_in=u&timesys_out=u&apply_clock_offset=yes
    // X-Val: https://heasarc.gsfc.nasa.gov/cgi-bin/Tools/xTime/xTime.pl?time_in_i=1900-01-01+00%3A00%3A00&time_in_c=&time_in_d=&time_in_j=&time_in_m=&time_in_sf=&time_in_wf=&time_in_sl=&time_in_snu=&time_in_s=&time_in_h=&time_in_n=&time_in_f=&time_in_sz=&time_in_ss=&time_in_sn=&timesys_in=u&timesys_out=u&apply_clock_offset=yes
    let nist_j1900 = Epoch::from_tai_days(0.0);
    assert!((nist_j1900.to_mjd_tai_days() - 15_020.0).abs() < f64::EPSILON);
    assert!((nist_j1900.to_jde_tai_days() - 2_415_020.5).abs() < f64::EPSILON);
    let mjd = Epoch::from_gregorian_utc_at_midnight(1900, 1, 1);
    assert!((mjd.to_mjd_tai_days() - 15_020.0).abs() < f64::EPSILON);

    // X-Val: https://heasarc.gsfc.nasa.gov/cgi-bin/Tools/xTime/xTime.pl?time_in_i=1900-01-01+12%3A00%3A00&time_in_c=&time_in_d=&time_in_j=&time_in_m=&time_in_sf=&time_in_wf=&time_in_sl=&time_in_snu=&time_in_s=&time_in_h=&time_in_n=&time_in_f=&time_in_sz=&time_in_ss=&time_in_sn=&timesys_in=u&timesys_out=u&apply_clock_offset=yes
    let j1900 = Epoch::from_tai_days(0.5);
    assert!((j1900.to_mjd_tai_days() - 15_020.5).abs() < f64::EPSILON);
    assert!((j1900.to_jde_tai_days() - 2_415_021.0).abs() < f64::EPSILON);
    let mjd = Epoch::from_gregorian_utc_at_noon(1900, 1, 1);
    assert!((mjd.to_mjd_tai_days() - 15_020.5).abs() < f64::EPSILON);

    // X-Val: https://heasarc.gsfc.nasa.gov/cgi-bin/Tools/xTime/xTime.pl?time_in_i=1900-01-08+00%3A00%3A00&time_in_c=&time_in_d=&time_in_j=&time_in_m=&time_in_sf=&time_in_wf=&time_in_sl=&time_in_snu=&time_in_s=&time_in_h=&time_in_n=&time_in_f=&time_in_sz=&time_in_ss=&time_in_sn=&timesys_in=u&timesys_out=u&apply_clock_offset=yes
    let mjd = Epoch::from_gregorian_utc_at_midnight(1900, 1, 8);
    assert!((mjd.to_mjd_tai_days() - 15_027.0).abs() < f64::EPSILON);
    assert!((mjd.to_jde_tai_days() - 2_415_027.5).abs() < f64::EPSILON);
    // X-Val: https://heasarc.gsfc.nasa.gov/cgi-bin/Tools/xTime/xTime.pl?time_in_i=1980-01-06+00%3A00%3A00&time_in_c=&time_in_d=&time_in_j=&time_in_m=&time_in_sf=&time_in_wf=&time_in_sl=&time_in_snu=&time_in_s=&time_in_h=&time_in_n=&time_in_f=&time_in_sz=&time_in_ss=&time_in_sn=&timesys_in=u&timesys_out=u&apply_clock_offset=yes
    let gps_std_epoch = Epoch::from_gregorian_tai_at_midnight(1980, 1, 6);
    assert!((gps_std_epoch.to_mjd_tai_days() - 44_244.0).abs() < f64::EPSILON);
    assert!((gps_std_epoch.to_jde_tai_days() - 2_444_244.5).abs() < f64::EPSILON);

    // X-Val: https://heasarc.gsfc.nasa.gov/cgi-bin/Tools/xTime/xTime.pl?time_in_i=2000-01-01+00%3A00%3A00&time_in_c=&time_in_d=&time_in_j=&time_in_m=&time_in_sf=&time_in_wf=&time_in_sl=&time_in_snu=&time_in_s=&time_in_h=&time_in_n=&time_in_f=&time_in_sz=&time_in_ss=&time_in_sn=&timesys_in=u&timesys_out=u&apply_clock_offset=yes
    let j2000 = Epoch::from_gregorian_tai_at_midnight(2000, 1, 1);
    assert!((j2000.to_mjd_tai_days() - 51_544.0).abs() < f64::EPSILON);
    assert!((j2000.to_jde_tai_days() - 2_451_544.5).abs() < f64::EPSILON);

    assert!(
        Epoch::from_gregorian_tai_at_midnight(2000, 1, 1)
            < Epoch::from_gregorian_utc_at_midnight(2000, 1, 1),
        "TAI not ahead of UTC on J2k"
    );

    assert_eq!(
        (Epoch::from_gregorian_utc_at_midnight(2000, 1, 1)
            - Epoch::from_gregorian_tai_at_midnight(2000, 1, 1)),
        Unit::Second * 32.0
    );

    let j2000 = Epoch::from_gregorian_utc_at_midnight(2000, 1, 1);
    assert!((j2000.to_mjd_utc_days() - 51_544.0).abs() < f64::EPSILON);
    assert!((j2000.to_jde_utc_days() - 2_451_544.5).abs() < f64::EPSILON);

    // X-Val: https://heasarc.gsfc.nasa.gov/cgi-bin/Tools/xTime/xTime.pl?time_in_i=2002-02-07+00%3A00%3A00&time_in_c=&time_in_d=&time_in_j=&time_in_m=&time_in_sf=&time_in_wf=&time_in_sl=&time_in_snu=&time_in_s=&time_in_h=&time_in_n=&time_in_f=&time_in_sz=&time_in_ss=&time_in_sn=&timesys_in=u&timesys_out=u&apply_clock_offset=yes
    let jd020207 = Epoch::from_gregorian_tai_at_midnight(2002, 2, 7);
    assert!((jd020207.to_mjd_tai_days() - 52_312.0).abs() < f64::EPSILON);
    assert!((jd020207.to_jde_tai_days() - 2_452_312.5).abs() < f64::EPSILON);

    // Test leap seconds and Julian at the same time
    // X-Val: https://heasarc.gsfc.nasa.gov/cgi-bin/Tools/xTime/xTime.pl?time_in_i=2015-06-30+23%3A59%3A59&time_in_c=&time_in_d=&time_in_j=&time_in_m=&time_in_sf=&time_in_wf=&time_in_sl=&time_in_snu=&time_in_s=&time_in_h=&time_in_n=&time_in_f=&time_in_sz=&time_in_ss=&time_in_sn=&timesys_in=u&timesys_out=u&apply_clock_offset=yes
    // NOTE: Precision of HEASARC is less than hifitime, hence the last four digit difference
    // HEASARC reports 57203.99998843 but hifitime computes 57203.99998842592 (three additional)
    // significant digits.
    assert!(
        (Epoch::from_gregorian_utc_hms(2015, 6, 30, 23, 59, 59).to_mjd_utc_days()
            - 57_203.999_988_425_92)
            .abs()
            < f64::EPSILON,
        "Incorrect July 2015 leap second MJD computed"
    );

    // X-Val: https://heasarc.gsfc.nasa.gov/cgi-bin/Tools/xTime/xTime.pl?time_in_i=2015-06-30+23%3A59%3A60&time_in_c=&time_in_d=&time_in_j=&time_in_m=&time_in_sf=&time_in_wf=&time_in_sl=&time_in_snu=&time_in_s=&time_in_h=&time_in_n=&time_in_f=&time_in_sz=&time_in_ss=&time_in_sn=&timesys_in=u&timesys_out=u&apply_clock_offset=yes
    // IMPORTANT: HEASARC leaps forward; hifitime leaps backward. Hence, on the 60th second, hifitime "cancels" this second
    // in non-leap-second time scales. Handling of leap seconds is implementation specific.
    // This is why the expected MJD at the 60th second equals that of the 59th seconds.

    assert!(
        (Epoch::from_gregorian_utc_hms(2015, 6, 30, 23, 59, 60).to_mjd_utc_days()
            - 57_203.999_988_425_92)
            .abs()
            < f64::EPSILON,
        "Incorrect July 2015 leap second MJD computed, with backward leap second"
    );
    // X-Val: https://heasarc.gsfc.nasa.gov/cgi-bin/Tools/xTime/xTime.pl?time_in_i=2015-07-01+00%3A00%3A00&time_in_c=&time_in_d=&time_in_j=&time_in_m=&time_in_sf=&time_in_wf=&time_in_sl=&time_in_snu=&time_in_s=&time_in_h=&time_in_n=&time_in_f=&time_in_sz=&time_in_ss=&time_in_sn=&timesys_in=u&timesys_out=u&apply_clock_offset=yes
    assert!(
        (Epoch::from_gregorian_utc_at_midnight(2015, 7, 1).to_mjd_utc_days() - 57_204.0).abs()
            < f64::EPSILON,
        "Incorrect July 2015 leap second MJD computed"
    );

    // X-Val: https://heasarc.gsfc.nasa.gov/cgi-bin/Tools/xTime/xTime.pl?time_in_i=2015-07-01+00%3A00%3A00&time_in_c=&time_in_d=&time_in_j=&time_in_m=&time_in_sf=&time_in_wf=&time_in_sl=&time_in_snu=&time_in_s=&time_in_h=&time_in_n=&time_in_f=&time_in_sz=&time_in_ss=&time_in_sn=&timesys_in=u&timesys_out=u&apply_clock_offset=yes
    assert!(
        (Epoch::from_gregorian_tai_at_midnight(2015, 7, 1).to_mjd_tai_days() - 57_204.0).abs()
            < f64::EPSILON,
        "Incorrect Post July 2015 leap second MJD computed"
    );
}

#[test]
fn datetime_invalid_dates() {
    assert!(!is_gregorian_valid(2001, 2, 29, 22, 8, 47, 0));
    assert!(!is_gregorian_valid(2016, 12, 31, 23, 59, 61, 0));
    assert!(!is_gregorian_valid(2015, 6, 30, 23, 59, 61, 0));

    // The last valid nanosecond of a day, and the first values past each bound.
    assert!(is_gregorian_valid(2020, 1, 1, 23, 59, 59, 999_999_999));
    assert!(!is_gregorian_valid(2020, 1, 1, 23, 59, 59, 1_000_000_000));
    assert!(!is_gregorian_valid(2020, 1, 1, 24, 0, 0, 0));
    assert!(!is_gregorian_valid(2020, 1, 1, 24, 59, 59, 0));
    assert!(Epoch::maybe_from_gregorian_utc(2020, 1, 1, 24, 59, 59, 0).is_err());

    // The check for a leap second must not overflow in the last representable year.
    assert!(is_gregorian_valid(i32::MAX, 12, 31, 23, 59, 59, 0));
    assert!(!is_gregorian_valid(i32::MAX, 12, 31, 23, 59, 60, 0));
}

#[test]
fn gpst() {
    use core::str::FromStr;
    let ref_gps = Epoch::from_gregorian_utc_at_midnight(1980, 01, 06);

    let gpst_from_str = Epoch::from_str("1980-01-06T00:00:00 GPST").unwrap();
    assert_eq!(
        gpst_from_str.duration,
        Duration::ZERO,
        "Initialization at ref epoch should be zero"
    );

    assert_eq!(gpst_from_str, Epoch::from_gpst_seconds(0.0),);

    // Test 1sec into GPS timescale
    let gps_1sec = Epoch::from_gpst_seconds(1.0);
    assert_eq!(format!("{gps_1sec}"), "1980-01-06T00:00:01 GPST");

    assert_eq!(gps_1sec, ref_gps + 1.0 * Unit::Second);

    // 1sec into QZSS time scale returns the same date
    let qzss_1sec = Epoch::from_qzsst_seconds(1.0);
    assert_eq!(gps_1sec.to_utc_duration(), qzss_1sec.to_utc_duration());

    // GPS and QZSS share the same properties at all times
    assert_eq!(gps_1sec.to_gpst_seconds(), qzss_1sec.to_qzsst_seconds());
    assert_eq!(
        gps_1sec.to_gpst_nanoseconds(),
        qzss_1sec.to_qzsst_nanoseconds()
    );

    // Test 1+1/2 day into GPS timescale
    let gps = Epoch::from_gpst_days(1.5);
    assert_eq!(gps, ref_gps + 1.5 * Unit::Day);

    // 1sec into QZSS time scale returns the same date
    let qzss = Epoch::from_qzsst_days(1.5);
    assert_eq!(gps.to_utc_duration(), qzss.to_utc_duration());

    // GPS and QZSS share the same properties at all times
    assert_eq!(gps.to_gpst_seconds(), qzss.to_qzsst_seconds());
    assert_eq!(gps.to_gpst_nanoseconds(), qzss.to_qzsst_nanoseconds());

    let gpst = Epoch::from_gregorian(2019, 8, 24, 3, 49, 9, 0, TimeScale::GPST);

    let nanos = gpst.to_gpst_nanoseconds();
    assert!(nanos.is_ok(), "to_gpst_nanos should have been feasible");
    let nanos = nanos.unwrap();

    let recip = Epoch::from_gpst_nanoseconds(nanos);
    assert_eq!(gpst, recip, "GPST reciprocal failure");

    assert!(
        (gpst.to_tai_seconds() - SECONDS_GPS_TAI_OFFSET - gpst.to_gpst_seconds()).abs()
            < f64::EPSILON
    );

    assert!(
        gpst.to_gpst_seconds() < gpst.to_utc_seconds(),
        "GPS Time is not ahead of UTC"
    );

    assert_eq!(format!("{GPST_REF_EPOCH:?}"), "1980-01-06T00:00:00 UTC");
    assert_eq!(format!("{GPST_REF_EPOCH:x}"), "1980-01-06T00:00:19 TAI");
    assert_eq!(format!("{GPST_REF_EPOCH:o}"), "0");

    assert_eq!(
        format!("{:?}", TimeScale::GPST.reference_epoch()),
        "1980-01-06T00:00:00 UTC"
    );
    assert_eq!(
        format!("{:x}", TimeScale::GPST.reference_epoch()),
        "1980-01-06T00:00:19 TAI"
    );
    assert_eq!(format!("{:o}", TimeScale::GPST.reference_epoch()), "0");
    assert_eq!(
        format!("{}", TimeScale::GPST.reference_epoch()),
        "1980-01-06T00:00:00 GPST"
    );

    assert_eq!(
        Epoch::from_gpst_days(0.0).to_duration_since_j1900(),
        GPST_REF_EPOCH.duration
    );

    assert!(
        GPST_REF_EPOCH.to_gpst_seconds().abs() < f64::EPSILON,
        "The number of seconds from the GPS epoch was not 0: {}",
        GPST_REF_EPOCH.to_gpst_seconds()
    );

    assert!(
        GPST_REF_EPOCH.to_gpst_days().abs() < f64::EPSILON,
        "The number of days from the GPS epoch was not 0: {}",
        GPST_REF_EPOCH.to_gpst_days()
    );

    let epoch = Epoch::from_gregorian_utc_at_midnight(1972, 1, 1);
    assert!(
        (epoch.to_tai_seconds() - SECONDS_GPS_TAI_OFFSET - epoch.to_gpst_seconds()).abs()
            < f64::EPSILON
    );
    assert!((epoch.to_tai_days() - DAYS_GPS_TAI_OFFSET - epoch.to_gpst_days()).abs() < 1e-11);

    // 1 Jan 1980 is 5 days before the GPS epoch.
    let epoch = Epoch::from_gregorian_utc_at_midnight(1980, 1, 1);
    assert!((epoch.to_gpst_seconds() + 5.0 * SECONDS_PER_DAY).abs() < f64::EPSILON);
    assert!((epoch.to_gpst_days() + 5.0).abs() < f64::EPSILON);

    // test other GPS / QZSS equalities
    assert_eq!(
        Epoch::from_mjd_gpst(0.77).to_utc_duration(),
        Epoch::from_mjd_qzsst(0.77).to_utc_duration()
    );
    assert_eq!(
        Epoch::from_jde_gpst(1.23).to_utc_duration(),
        Epoch::from_jde_qzsst(1.23).to_utc_duration()
    );
    assert_eq!(
        Epoch::from_qzsst_seconds(1024.768).to_utc_duration(),
        Epoch::from_gpst_seconds(1024.768).to_utc_duration()
    );
    assert_eq!(
        Epoch::from_qzsst_days(987.654).to_utc_duration(),
        Epoch::from_gpst_days(987.654).to_utc_duration()
    );
    assert_eq!(
        Epoch::from_qzsst_nanoseconds(543210987).to_utc_duration(),
        Epoch::from_gpst_nanoseconds(543210987).to_utc_duration()
    );
}

#[test]
fn octal_format_gpst() {
    // {:o} on an Epoch prints GPST nanoseconds (decimal), signed. The u64 form
    // overflowed more than one century from the GPS epoch and panicked via unwrap;
    // the signed total nanoseconds never overflow.
    assert_eq!(format!("{:o}", TimeScale::GPST.reference_epoch()), "0");

    // In-range epochs are unchanged.
    let mid = Epoch::from_gregorian_utc_at_midnight(2019, 8, 24);
    assert_eq!(
        format!("{:o}", mid),
        format!("{}", mid.to_gpst_nanoseconds().unwrap())
    );

    // Pre-1980 (the UNIX epoch): negative GPST offset, no panic.
    let unix = Epoch::from_gregorian_utc_at_midnight(1970, 1, 1);
    let expected = unix.to_tai_duration().total_nanoseconds()
        - SECONDS_GPS_TAI_OFFSET_I64 as i128 * 1_000_000_000;
    assert!(expected < 0);
    assert_eq!(format!("{:o}", unix), format!("{}", expected));

    // One day either side of the GPS epoch.
    assert_eq!(
        format!("{:o}", Epoch::from_gregorian_utc_at_midnight(1980, 1, 5)),
        "-86400000000000"
    );
    assert_eq!(
        format!("{:o}", Epoch::from_gregorian_utc_at_midnight(1980, 1, 7)),
        "86400000000000"
    );

    // Post-2080: to_gpst_nanoseconds errors (more than one century past the GPS
    // epoch); the octal format no longer panics and prints the signed total.
    let far = Epoch::from_gregorian_utc_at_midnight(2100, 1, 1);
    assert!(far.to_gpst_nanoseconds().is_err());
    let far_expected = far.to_tai_duration().total_nanoseconds()
        - SECONDS_GPS_TAI_OFFSET_I64 as i128 * 1_000_000_000;
    assert_eq!(format!("{:o}", far), format!("{}", far_expected));
}

#[test]
fn galileo_time_scale() {
    let now = Epoch::from_gregorian_tai_hms(2019, 8, 24, 3, 49, 9);
    let gst_nanos = now.to_gst_nanoseconds().unwrap();
    assert_eq!(
        Epoch::from_gst_nanoseconds(gst_nanos),
        now,
        "To/from (recip.) GPST nanoseconds failed"
    );
    assert!(
        (now.to_tai_seconds() - SECONDS_GST_TAI_OFFSET - now.to_gst_seconds()).abs() < f64::EPSILON
    );
    assert!(
        now.to_gst_seconds() + SECONDS_GST_TAI_OFFSET > now.to_utc_seconds(),
        "GST Time is not ahead of UTC"
    );

    let ref_gst = Epoch::from_gst_nanoseconds(0);
    assert_eq!(format!("{ref_gst:?}"), "1999-08-21T23:59:47 UTC");

    let gst_epoch = Epoch::from_tai_seconds(SECONDS_GST_TAI_OFFSET);
    assert_eq!(gst_epoch, Epoch::from_gst_days(0.0));
    assert_eq!(gst_epoch, Epoch::from_gst_seconds(0.0));
    assert_eq!(gst_epoch, Epoch::from_gst_nanoseconds(0));
    assert_eq!(gst_epoch, GST_REF_EPOCH);
    assert_eq!(format!("{GST_REF_EPOCH:?}"), "1999-08-21T23:59:47 UTC");
    assert_eq!(format!("{GST_REF_EPOCH:x}"), "1999-08-22T00:00:19 TAI");
    assert_eq!(
        Epoch::from_gst_days(0.0).to_duration_since_j1900(),
        gst_epoch.duration
    );

    assert_eq!(
        gst_epoch.to_tai_seconds(),
        Epoch::from_gregorian_utc_at_midnight(1999, 08, 22).to_tai_seconds() - 13.0
    );
    assert!(
        gst_epoch.to_gst_seconds().abs() < f64::EPSILON,
        "The number of seconds from the GST epoch was not 0: {}",
        gst_epoch.to_gst_seconds()
    );
    assert!(
        gst_epoch.to_gst_days().abs() < f64::EPSILON,
        "The number of days from the GST epoch was not 0: {}",
        gst_epoch.to_gst_days()
    );
}

#[test]
fn beidou_time_scale() {
    let now = Epoch::from_gregorian_tai_hms(2019, 8, 24, 3, 49, 9);
    let nanos = now.to_bdt_nanoseconds().unwrap();
    assert_eq!(
        Epoch::from_bdt_nanoseconds(nanos),
        now,
        "To/from (recip.) BDT nanoseconds failed"
    );
    assert!(
        (now.to_tai_seconds() - SECONDS_BDT_TAI_OFFSET - now.to_bdt_seconds()).abs() < f64::EPSILON
    );
    assert!(
        now.to_bdt_seconds() + SECONDS_BDT_TAI_OFFSET > now.to_utc_seconds(),
        "BDT Time is not ahead of UTC"
    );

    let bdt_epoch = Epoch::from_tai_seconds(SECONDS_BDT_TAI_OFFSET);
    assert_eq!(bdt_epoch, Epoch::from_bdt_days(0.0));
    assert_eq!(bdt_epoch, Epoch::from_bdt_seconds(0.0));
    assert_eq!(bdt_epoch, Epoch::from_bdt_nanoseconds(0));
    assert_eq!(bdt_epoch, BDT_REF_EPOCH);

    assert_eq!(format!("{bdt_epoch:?}"), "2006-01-01T00:00:00 UTC");
    assert_eq!(format!("{bdt_epoch:x}"), "2006-01-01T00:00:33 TAI");

    assert_eq!(
        Epoch::from_bdt_days(0.0).to_duration_since_j1900(),
        bdt_epoch.duration
    );

    assert_eq!(
        bdt_epoch.to_tai_seconds(),
        Epoch::from_gregorian_utc_at_midnight(2006, 01, 01).to_tai_seconds()
    );
    assert!(
        bdt_epoch.to_bdt_seconds().abs() < f64::EPSILON,
        "The number of seconds from the BDT epoch was not 0: {}",
        bdt_epoch.to_bdt_seconds()
    );
    assert!(
        bdt_epoch.to_bdt_days().abs() < f64::EPSILON,
        "The number of days from the BDT epoch was not 0: {}",
        bdt_epoch.to_bdt_days()
    );
}

#[test]
fn ptp() {
    assert_eq!(
        format!("{}", Epoch::from_ptp_seconds(0.0)),
        "1970-01-01T00:00:00 TAI"
    );

    assert_eq!(
        format!("{}", Epoch::from_ptp_seconds(1_744_360_085.799_052)),
        "2025-04-11T08:28:05.799052032 TAI"
    );

    assert_eq!(
        format!("{}", Epoch::from_ptp_nanoseconds(1744360085799052032)),
        "2025-04-11T08:28:05.799052032 TAI"
    );

    assert_eq!(
        format!(
            "{}",
            Epoch::from_ptp_duration(Duration::from_parts(0, 1744360085799052032))
        ),
        "2025-04-11T08:28:05.799052032 TAI"
    );
}

#[test]
fn unix() {
    // Continuous check that the system time as reported by this machine is within millisecond accuracy of what we compute
    #[cfg(feature = "std")]
    {
        use web_time::SystemTime;

        let std_unix_time_s = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_secs_f64();

        let epoch_unix_time_s = Epoch::now().unwrap().to_unix_seconds();

        assert!(
            (std_unix_time_s - epoch_unix_time_s).abs() < 1e-4,
            "hifitime and std differ in UNIX: hifitime = {}\tstd = {}\tdelta = {}",
            epoch_unix_time_s,
            std_unix_time_s,
            (std_unix_time_s - epoch_unix_time_s).abs()
        );
    }

    let now = Epoch::from_gregorian_utc_hms(2022, 5, 2, 10, 39, 15);
    assert!((now.to_unix_seconds() - 1651487955.0_f64).abs() < f64::EPSILON);
    assert!((now.to_unix_milliseconds() - 1651487955000.0_f64).abs() < f64::EPSILON);
    assert_eq!(
        Epoch::from_unix_seconds(now.to_unix_seconds()),
        now,
        "To/from UNIX seconds failed"
    );
    assert_eq!(
        Epoch::from_unix_milliseconds(now.to_unix_milliseconds()),
        now,
        "To/from UNIX milliseconds failed"
    );

    let unix_epoch = Epoch::from_gregorian_utc_at_midnight(1970, 1, 1);

    assert_eq!(
        format!("{}", unix_epoch.to_time_scale(TimeScale::UTC)),
        "1970-01-01T00:00:00 UTC"
    );
    assert_eq!(
        format!("{:x}", unix_epoch.to_time_scale(TimeScale::TAI)),
        "1970-01-01T00:00:00 TAI"
    );
    // Print as UNIX seconds
    assert_eq!(format!("{unix_epoch:p}"), "0");

    assert_eq!(
        unix_epoch.to_tai_seconds(),
        Epoch::from_gregorian_utc_at_midnight(1970, 1, 1).to_tai_seconds()
    );
    assert!(
        unix_epoch.to_unix_seconds().abs() < f64::EPSILON,
        "The number of seconds from the UNIX epoch was not 0: {}",
        unix_epoch.to_unix_seconds()
    );
    assert!(
        unix_epoch.to_unix_milliseconds().abs() < f64::EPSILON,
        "The number of milliseconds from the UNIX epoch was not 0: {}",
        unix_epoch.to_unix_seconds()
    );
    assert!(
        unix_epoch.to_unix_days().abs() < f64::EPSILON,
        "The number of days from the UNIX epoch was not 0: {}",
        unix_epoch.to_unix_days()
    );
}

/// This test has a series of verifications between NAIF SPICE and hifitime.
/// All of the test cases were create using spiceypy and cover a range of values from J1900 to J2100.
/// All of the test cases include the UTC conversion, the JDE computation, and the reciprocity within hifitime.
/// To compute the JD date, the following function is used: sp.et2utc(sp.utc2et(date_str), "J", 9)
#[test]
fn naif_spice_et_tdb_verification() {
    // The maximum error due to small perturbations accounted for in ESA algorithm but not SPICE algorithm.
    let max_tdb_et_err = 32 * Unit::Microsecond;
    // Prior to 01 JAN 1972, IERS claims that there is no leap second at all but SPICE claims that there are nine (9) leap seconds
    // between TAI and UTC. Hifitime also claims that there are zero leap seconds (to ensure correct computation of UNIX time at its reference time).
    let spice_utc_tai_ls_err = 9.0;
    // SPICE will only output up to 6 digits for the JDE computation. This is likely due to the precision limitation of the `double`s type.
    // This means that a SPICE JDE is precise to 0.008 seconds, whereas a JDE in Hifitime maintains its nanosecond precision.
    let spice_jde_precision = 1e-7;
    // We allow for 2 microseconds of error in the reciprocity because the SPICE input is in microseconds as well.
    let recip_err_s = 2e-6;

    // The general test function used throughout this verification.
    let spice_verif_func = |epoch: Epoch, et_s: f64, utc_jde_d: f64| {
        // Test reciprocity
        assert!(
            (Epoch::from_et_seconds(et_s).to_et_seconds() - et_s).abs() < recip_err_s,
            "{} failed ET reciprocity test:\nwant: {}\tgot: {}\nerror: {} ns",
            epoch,
            et_s,
            Epoch::from_et_seconds(et_s).to_et_seconds(),
            (et_s - Epoch::from_et_seconds(et_s).to_et_seconds()).abs() * 1e9
        );
        assert!(
            (Epoch::from_tdb_seconds(et_s).to_tdb_seconds() - et_s).abs() < recip_err_s,
            "{} failed TDB reciprocity test:\nwant: {}\tgot: {}\nerror: {} ns",
            epoch,
            et_s,
            Epoch::from_tdb_seconds(et_s).to_tdb_seconds(),
            (et_s - Epoch::from_tdb_seconds(et_s).to_et_seconds()).abs() * 1e9
        );

        // Test ET computation
        let extra_seconds = if epoch.leap_seconds_iers() == 0 {
            spice_utc_tai_ls_err
        } else {
            0.0
        };
        assert!(
            (epoch.to_et_seconds() - et_s + extra_seconds).abs() < f64::EPSILON,
            "{epoch} failed ET test"
        );

        // Test TDB computation
        assert!(
            (epoch.to_tdb_duration() - et_s * Unit::Second + extra_seconds * Unit::Second).abs()
                <= max_tdb_et_err,
            "{epoch} failed TDB test"
        );

        // TEST JDE computation
        assert!(
            (epoch.to_jde_utc_days() - utc_jde_d).abs() < spice_jde_precision,
            "{} failed JDE UTC days test:\nwant: {}\tgot: {}\nerror = {} days",
            epoch,
            utc_jde_d,
            epoch.to_jde_utc_days(),
            (epoch.to_jde_utc_days() - utc_jde_d).abs()
        );
    };

    // sp.utc2et('1900-01-09 00:17:15.0 UTC')
    spice_verif_func(
        Epoch::from_gregorian_utc(1900, 1, 9, 0, 17, 15, 0),
        -3155024523.8157988,
        2415028.5119792,
    );

    // sp.utc2et('1920-07-23 14:39:29.0 UTC')
    spice_verif_func(
        Epoch::from_gregorian_utc(1920, 7, 23, 14, 39, 29, 0),
        -2506972789.816543,
        2422529.1107523,
    );

    // sp.utc2et('1954-12-24 06:06:31.0 UTC')
    spice_verif_func(
        Epoch::from_gregorian_utc(1954, 12, 24, 6, 6, 31, 0),
        -1420782767.8162904,
        2435100.7545255,
    );

    // Test prior to official leap seconds but with some scaling, valid from 1960 to 1972 according to IAU SOFA.
    spice_verif_func(
        Epoch::from_gregorian_utc(1960, 2, 14, 6, 6, 31, 0),
        -1258523567.8148985,
        2436978.7545255,
    );

    // First test with some leap seconds
    // sp.utc2et('1983 APR 13 12:09:14.274')
    spice_verif_func(
        Epoch::from_gregorian_utc(1983, 4, 13, 12, 9, 14, 274_000_000),
        -527644192.54036534,
        2445438.0064152,
    );

    // Once every 400 years, there is a leap day on the new century! Joyeux anniversaire, Papa!
    // sp.utc2et('2000-02-29 14:57:29.0')
    spice_verif_func(
        Epoch::from_gregorian_utc(2000, 2, 29, 14, 57, 29, 0),
        5108313.185383182,
        2451604.1232523,
    );

    // sp.utc2et('2022-11-29 07:58:49.782')
    spice_verif_func(
        Epoch::from_gregorian_utc(2022, 11, 29, 7, 58, 49, 782_000_000),
        722980798.9650334,
        2459912.8325206,
    );

    // sp.utc2et('2044-06-06 12:18:54.0')
    spice_verif_func(
        Epoch::from_gregorian_utc(2044, 6, 6, 12, 18, 54, 0),
        1402100403.1847699,
        2467773.0131250,
    );

    // sp.utc2et('2075-04-30 23:59:54.0')
    spice_verif_func(
        Epoch::from_gregorian_utc(2075, 4, 30, 23, 59, 54, 0),
        2377166463.185493,
        2479058.4999306,
    );
}

#[test]
fn spice_et_tdb() {
    // NOTE: This test has been mostly superseded by the much more thorough `naif_spice_et_tdb_verification`.
    // But it is kept for posteriority.

    // The maximum error due to small perturbations accounted for in ESA algorithm but not SPICE algorithm.
    let max_tdb_et_err = 30 * Unit::Microsecond;
    // The maximum precision that spiceypy/SPICE allow when calling `utc2et`
    let max_prec = 10 * Unit::Nanosecond;
    /*
    >>> sp.str2et("2012-02-07 11:22:33 UTC")
    381885819.18493587
    >>> sp.et2utc(381885819.18493587, 'C', 9)
    '2012 FEB 07 11:22:33.000000000'
    >>> sp.et2utc(381885819.18493587, 'J', 9)
    'JD 2455964.9739931'
    */
    let sp_ex = Epoch::from_gregorian_utc_hms(2012, 2, 7, 11, 22, 33);
    let expected_et_s = 381_885_819.184_935_87;
    // Check reciprocity
    let from_et_s = Epoch::from_tdb_seconds(expected_et_s);
    assert!((from_et_s.to_tdb_seconds() - expected_et_s).abs() < f64::EPSILON);
    // Validate UTC to ET when initializing from UTC
    assert!((sp_ex.to_et_seconds() - expected_et_s).abs() < f64::EPSILON);
    assert!((sp_ex.to_tdb_seconds() - expected_et_s).abs() < max_tdb_et_err.to_seconds());
    assert!((sp_ex.to_jde_utc_days() - 2455964.9739931).abs() < 1e-7);
    assert!((sp_ex.to_tai_seconds() - from_et_s.to_tai_seconds()).abs() < 3e-6);

    // Second example
    let sp_ex = Epoch::from_gregorian_utc_at_midnight(2002, 2, 7);
    let expected_et_s = 66_312_064.184_938_76;
    assert!((sp_ex.to_et_seconds() - expected_et_s).abs() < max_prec.to_seconds());
    assert!((sp_ex.to_tdb_seconds() - expected_et_s).abs() < max_tdb_et_err.to_seconds());
    assert!(
        (sp_ex.to_tai_seconds() - Epoch::from_tdb_seconds(expected_et_s).to_tai_seconds()).abs()
            < 1e-5
    );

    // Third example
    let sp_ex = Epoch::from_gregorian_utc_hms(1996, 2, 7, 11, 22, 33);
    let expected_et_s = -123_035_784.815_060_48;
    assert!((sp_ex.to_et_seconds() - expected_et_s).abs() < max_prec.to_seconds());
    assert!((sp_ex.to_tdb_seconds() - expected_et_s).abs() < max_tdb_et_err.to_seconds());
    assert!(
        (sp_ex.to_tai_seconds() - Epoch::from_tdb_seconds(expected_et_s).to_tai_seconds()).abs()
            < 1e-5
    );
    // Fourth example
    /*
    >>> sp.str2et("2015-02-07 11:22:33 UTC")
    476580220.1849411
    >>> sp.et2utc(476580220.1849411, 'C', 9)
    '2015 FEB 07 11:22:33.000000000'
    >>> sp.et2utc(476580220.1849411, 'J', 9)
    'JD 2457060.9739931'
    >>>
    */
    let sp_ex = Epoch::from_gregorian_utc_hms(2015, 2, 7, 11, 22, 33);
    let expected_et_s = 476580220.1849411;
    assert!((sp_ex.to_et_seconds() - expected_et_s).abs() < max_prec.to_seconds());
    assert!((sp_ex.to_tdb_seconds() - expected_et_s).abs() < max_tdb_et_err.to_seconds());
    assert!((sp_ex.to_jde_utc_days() - 2457060.9739931).abs() < 1e-7);

    // JDE TDB tests
    /* Initial JDE from sp.et2utc:
    >>> sp.str2et("JD 2452312.500372511 TDB")
    66312032.18493909
    */
    // 2002-02-07T00:00:00.4291 TAI
    let sp_ex = Epoch::from_tdb_seconds(66_312_032.184_939_09);
    assert!((2452312.500372511 - sp_ex.to_jde_et_days()).abs() < f64::EPSILON);
    assert!((2452312.500372511 - sp_ex.to_jde_tdb_days()).abs() < f64::EPSILON);
    // Confirm that they are _not_ equal, only that the number of days in f64 is equal
    assert_ne!(sp_ex.to_jde_et_duration(), sp_ex.to_jde_tdb_duration());

    // 2012-02-07T11:22:00.818924427 TAI
    let sp_ex = Epoch::from_tdb_seconds(381_885_753.003_859_5);
    assert!((2455964.9739931 - sp_ex.to_jde_et_days()).abs() < f64::EPSILON);
    assert!((2455964.9739931 - sp_ex.to_jde_tdb_days()).abs() < max_tdb_et_err.to_seconds());
}

#[test]
fn test_from_str() {
    use core::str::FromStr;

    let dt = Epoch::from_gregorian_utc(2017, 1, 14, 0, 31, 55, 0);
    assert_eq!(dt, Epoch::from_str("2017-01-14T00:31:55 UTC").unwrap());
    assert_eq!(dt, Epoch::from_str("2017-01-14T00:31:55").unwrap());
    assert_eq!(dt, Epoch::from_str("2017-01-14 00:31:55").unwrap());
    assert!(Epoch::from_str("2017-01-14 00:31:55 TAI").is_ok());
    assert!(Epoch::from_str("2017-01-14 00:31:55 TT").is_ok());
    assert!(Epoch::from_str("2017-01-14 00:31:55 ET").is_ok());
    assert!(Epoch::from_str("2017-01-14 00:31:55 TDB").is_ok());

    let jde = 2_452_312.500_372_511;
    let to_tdb = Epoch::from_str("JD 2452312.500372511 TDB").unwrap();
    let to_et = Epoch::from_str("JD 2452312.500372511 ET").unwrap();
    let to_tai = Epoch::from_str("JD 2452312.500372511 TAI").unwrap();

    // The JDE only has a precision of 1e-9 days, so we can only compare down to that
    const SPICE_EPSILON: f64 = 1e-9;
    assert!((to_tdb.to_jde_tdb_days() - jde).abs() < SPICE_EPSILON);
    assert!((to_et.to_jde_et_days() - jde).abs() < SPICE_EPSILON);
    assert!((to_tai.to_jde_tai_days() - jde).abs() < SPICE_EPSILON);
    assert!(
        (Epoch::from_str("MJD 51544.5 TAI")
            .unwrap()
            .to_mjd_tai_days()
            - 51544.5)
            .abs()
            < f64::EPSILON
    );
    assert!((Epoch::from_str("SEC 0.5 TAI").unwrap().to_tai_seconds() - 0.5).abs() < f64::EPSILON);

    // Must account for the precision error
    assert!(
        (Epoch::from_str("SEC 66312032.18493909 TDB")
            .unwrap()
            .to_tdb_seconds()
            - 66312032.18493909)
            .abs()
            < 1e-4
    );

    // Check reciprocity of string
    let greg = "2020-01-31T00:00:00 UTC";
    assert_eq!(greg, format!("{}", Epoch::from_str(greg).unwrap()));

    let greg = "2020-01-31T00:00:00 TAI";
    assert_eq!(greg, format!("{:x}", Epoch::from_str(greg).unwrap()));

    let greg = "2020-01-31T00:00:00 TDB";
    assert_eq!(greg, format!("{:e}", Epoch::from_str(greg).unwrap()));

    let greg = "2020-01-31T00:00:00 ET";
    assert_eq!(
        "2020-01-31T00:00:00 ET",
        format!("{:E}", Epoch::from_str(greg).unwrap())
    );

    // Regression test for #90
    assert_eq!(
        Epoch::from_gregorian_utc(2017, 1, 14, 0, 31, 55, 811000000),
        Epoch::from_gregorian_str("2017-01-14 00:31:55.811 UTC").unwrap()
    );

    assert_eq!(
        Epoch::from_gregorian_utc(2017, 1, 14, 0, 31, 55, 811000000),
        Epoch::from_gregorian(2017, 1, 14, 0, 31, 55, 811000000, TimeScale::UTC),
    );

    // Check that we can correctly parse the result from a hardware clock.
    assert!(Epoch::from_str("2022-12-15 13:32:16.421857-07:00").is_ok());

    assert_eq!(
        Epoch::from_str("blah"),
        Err(HifitimeError::Parse {
            source: ParsingError::UnknownFormat,
            details: "less than 7 characters"
        })
    );
}

#[test]
fn test_rfc3339() {
    use core::str::FromStr;

    assert_eq!(
        Epoch::from_gregorian_utc_hms(1994, 11, 5, 13, 15, 30),
        Epoch::from_str("1994-11-05T08:15:30-05:00").unwrap()
    );
    assert_eq!(
        Epoch::from_gregorian_utc_hms(1994, 11, 5, 13, 15, 30),
        Epoch::from_str("1994-11-05T13:15:30Z").unwrap()
    );
    // Same test with different time systems
    // TAI
    assert_eq!(
        Epoch::from_gregorian_tai_hms(1994, 11, 5, 13, 15, 30),
        Epoch::from_str("1994-11-05T08:15:30-05:00 TAI").unwrap()
    );
    assert_eq!(
        Epoch::from_gregorian_tai_hms(1994, 11, 5, 13, 15, 30),
        Epoch::from_str("1994-11-05T13:15:30Z TAI").unwrap()
    );
    // TDB
    assert_eq!(
        Epoch::from_gregorian_hms(1994, 11, 5, 13, 15, 30, TimeScale::TDB),
        Epoch::from_str("1994-11-05T08:15:30-05:00 TDB").unwrap()
    );
    assert_eq!(
        Epoch::from_gregorian_hms(1994, 11, 5, 13, 15, 30, TimeScale::TDB),
        Epoch::from_str("1994-11-05T13:15:30Z TDB").unwrap()
    );
}

#[test]
fn test_rfc3339_offset_hours() {
    use core::str::FromStr;
    use hifitime::efmt::consts::{RFC3339, RFC3339_FLEX};

    for nanos in [0, 123_456_789] {
        let local = Epoch::from_gregorian_utc(2024, 6, 1, 12, 0, 0, nanos);
        for (zone, minutes) in [
            ("+00:00", 0),
            ("+05:00", 300),
            ("+05:30", 330),
            ("+09:00", 540),
            ("+10:00", 600),
            ("+10:30", 630),
            ("+11:00", 660),
            ("+12:00", 720),
            ("+13:00", 780),
            ("+23:59", 1439),
            ("-08:00", -480),
            ("-10:00", -600),
            ("-10:30", -630),
            ("-23:59", -1439),
        ] {
            let offset = minutes * Unit::Minute;
            let text = format!("2024-06-01T12:00:00.{nanos:09}{zone}");
            assert_eq!(Epoch::from_str(&text).unwrap(), local - offset, "{text}");

            for format in [RFC3339, RFC3339_FLEX] {
                let text = Formatter::with_timezone(local, offset, format).to_string();
                assert_eq!(Epoch::from_str(&text).unwrap(), local, "{text}");
            }
        }
    }
}

#[test]
fn test_format() {
    use core::str::FromStr;
    use hifitime::Epoch;

    let epoch = Epoch::from_gregorian_utc_hms(2022, 9, 6, 23, 24, 29);

    // Check the ET computation once more
    assert!((epoch.to_et_seconds() - 715778738.1825389).abs() < f64::EPSILON);

    assert_eq!(format!("{epoch}"), "2022-09-06T23:24:29 UTC");
    // This was initialized as UTC, so the debug print is UTC.
    assert_eq!(format!("{epoch:?}"), "2022-09-06T23:24:29 UTC");
    assert_eq!(format!("{epoch:x}"), "2022-09-06T23:25:06 TAI");
    assert_eq!(format!("{epoch:X}"), "2022-09-06T23:25:38.184000000 TT");
    assert_eq!(format!("{epoch:E}"), "2022-09-06T23:25:38.182538909 ET");
    assert_eq!(format!("{epoch:e}"), "2022-09-06T23:25:38.182541259 TDB");
    assert_eq!(format!("{epoch:p}"), "1662506669"); // UNIX seconds
    assert_eq!(format!("{epoch:o}"), "1346541887000000000"); // GPS nanoseconds

    // Ensure that the appropriate time system is used in the debug print.
    for ts_u8 in 0..=7 {
        let ts: TimeScale = ts_u8.into();

        let recent = Epoch::from_gregorian(2020, 9, 6, 23, 24, 29, 2, ts);
        let post_ref = Epoch::from_gregorian_hms(1900, 1, 1, 0, 0, 1, ts);
        let pre_ref = Epoch::from_gregorian_hms(1899, 12, 31, 23, 59, 59, ts);
        let way_old = Epoch::from_gregorian(1820, 9, 6, 23, 24, 29, 2, ts);

        // TDB building may have a 2 nanosecond error is seems
        assert!(
            ((post_ref - pre_ref) - 2 * Unit::Second).abs() < 2 * Unit::Nanosecond,
            "delta time should be 2 s in {ts} but is {}",
            post_ref - pre_ref
        );

        for (i, epoch) in [recent, post_ref, pre_ref, way_old].iter().enumerate() {
            // Check that the formatting is correct (and duration for the easy ones)
            if ts == TimeScale::TAI {
                match i {
                    0 => assert_eq!(format!("{epoch:x}"), "2020-09-06T23:24:29.000000002 TAI"),
                    1 => {
                        assert_eq!(epoch.duration, 1 * Unit::Second);
                        assert_eq!(format!("{epoch:x}"), "1900-01-01T00:00:01 TAI")
                    }
                    2 => {
                        assert_eq!(epoch.duration, -1 * Unit::Second);
                        assert_eq!(format!("{epoch:x}"), "1899-12-31T23:59:59 TAI")
                    }
                    3 => assert_eq!(format!("{epoch:x}"), "1820-09-06T23:24:29.000000002 TAI"),
                    _ => {}
                }
            }

            let with_direct_fmt = match ts {
                TimeScale::TAI => Some(format!("{epoch:x}")),
                TimeScale::ET => Some(format!("{epoch:E}")),
                TimeScale::TDB => Some(format!("{epoch:e}")),
                TimeScale::TT => Some(format!("{epoch:X}")),
                TimeScale::UTC => Some(format!("{epoch}")),
                _ => None,
            };

            if let Some(fmt) = with_direct_fmt {
                assert_eq!(format!("{epoch}"), fmt, "issue with {ts}");
            }

            // Check that we can correctly parse the date we print.
            match Epoch::from_str(&format!("{epoch}")) {
                Ok(rebuilt) => {
                    if ts == TimeScale::ET {
                        // ET has a Newton Raphston iteration for rebuilding, so we allow for a small time error.
                        assert!(
                            (rebuilt - *epoch) < 30.0 * Unit::Microsecond,
                            "#{i} error = {}\ngot = {}\nwant: {}",
                            rebuilt - *epoch,
                            rebuilt.duration,
                            epoch.duration
                        )
                    } else {
                        assert_eq!(
                            &rebuilt,
                            epoch,
                            "#{i} error = {}\ngot = {}\nwant: {}",
                            rebuilt - *epoch,
                            rebuilt.duration,
                            epoch.duration
                        )
                    }
                }
                Err(e) => {
                    panic!(
                        "#{i} {e} with {epoch} (duration since j1900 = {})",
                        epoch.duration
                    )
                }
            };
        }
    }

    // Check the leap day formatting to/from works correctly.
    let epoch = Epoch::from_gregorian_utc_hms(2020, 1, 2, 23, 24, 29);
    assert_eq!(format!("{epoch}"), "2020-01-02T23:24:29 UTC");

    // Try with epochs near 1900, reference of TAI
    let epoch_post = Epoch::from_gregorian_tai_hms(1900, 1, 1, 0, 0, 1);
    let epoch_pre = Epoch::from_gregorian_tai_hms(1899, 12, 31, 23, 59, 59);

    assert_eq!(epoch_post.duration.decompose().0, 0);
    assert_eq!(epoch_pre.duration.decompose().0, -1);
}

#[test]
fn ops() {
    // Test adding a second
    let sp_ex: Epoch = Epoch::from_gregorian_utc_hms(2012, 2, 7, 11, 22, 33) + Unit::Second * 1.0;
    let expected_et_s = 381_885_819.184_935_87;
    assert!((sp_ex.to_et_seconds() - expected_et_s - 1.0).abs() < 2.6e-6);
    let sp_ex: Epoch = sp_ex - Unit::Second * 1.0;
    assert!((sp_ex.to_et_seconds() - expected_et_s).abs() < 2.6e-6);
}

#[test]
fn test_range() {
    let start = Epoch::from_gregorian_utc_hms(2012, 2, 7, 11, 22, 33);
    let middle = Epoch::from_gregorian_utc_hms(2012, 2, 29, 0, 11, 22);
    let end = Epoch::from_gregorian_utc_hms(2012, 3, 7, 11, 22, 33);
    let rng = start..end;
    assert_eq!(rng, core::ops::Range { start, end });
    assert!(rng.contains(&middle));
}

#[test]
fn regression_test_gh_85() {
    let earlier_epoch =
        Epoch::maybe_from_gregorian(2020, 1, 8, 16, 1, 17, 100, TimeScale::TAI).unwrap();
    let later_epoch =
        Epoch::maybe_from_gregorian(2020, 1, 8, 16, 1, 17, 200, TimeScale::TAI).unwrap();

    assert!(
        later_epoch > earlier_epoch,
        "later_epoch should be 100ns after earlier_epoch"
    );
}

#[test]
fn test_leap_seconds_iers() {
    // Just before the very first leap second.
    let epoch_from_utc_greg = Epoch::from_gregorian_tai_hms(1971, 12, 31, 23, 59, 59);
    // Just after it.
    let epoch_from_utc_greg1 = Epoch::from_gregorian_tai_hms(1972, 1, 1, 0, 0, 0);
    assert_eq!(epoch_from_utc_greg1.day_of_year(), 1.0);
    assert_eq!(epoch_from_utc_greg.leap_seconds_iers(), 0);
    // The first leap second is special; it adds 10 seconds.
    assert_eq!(epoch_from_utc_greg1.leap_seconds_iers(), 10);

    // Just before the second leap second.
    let epoch_from_utc_greg = Epoch::from_gregorian_tai_hms(1972, 6, 30, 23, 59, 59);
    assert_eq!(
        epoch_from_utc_greg.duration_in_year(),
        (31 + 29 + 31 + 30 + 31 + 30) * Unit::Day - Unit::Second
    );
    // Just after it.
    let epoch_from_utc_greg1 = Epoch::from_gregorian_tai_hms(1972, 7, 1, 0, 0, 0);
    assert_eq!(epoch_from_utc_greg.leap_seconds_iers(), 10);
    assert_eq!(epoch_from_utc_greg1.leap_seconds_iers(), 11);
}

#[test]
fn test_leap_seconds_nanosecond_boundaries() {
    // Keep the existing lookup coordinates; UTC/TAI whole-second alignment is separate.
    for (seconds, before, after) in [
        (2_287_785_600_i64, 10, 11), // 1972-07-01
        (3_124_137_600, 31, 32),     // 1999-01-01
        (3_692_217_600, 36, 37),     // 2017-01-01
    ] {
        for nanos in [-1_000, -239, -238, -1, 0, 1, 238, 239] {
            let duration = seconds * Unit::Second + nanos * Unit::Nanosecond;
            let offset = if nanos < 0 { before } else { after };
            let tai = Epoch::from_tai_duration(duration);
            assert_eq!(tai.leap_seconds(true), Some(offset as f64));
            assert_eq!(tai.leap_seconds(false), Some(offset as f64));
            assert_eq!(tai.to_utc_duration(), duration - offset * Unit::Second);

            let (y, m, d, h, min, s, ns) = tai.to_gregorian_tai();
            let utc = Epoch::from_gregorian_utc(y, m, d, h, min, s, ns);
            let parsed = Epoch::from_gregorian_str(&format!(
                "{y:04}-{m:02}-{d:02}T{h:02}:{min:02}:{s:02}.{ns:09} UTC"
            ))
            .unwrap();
            let expected = duration + offset * Unit::Second;
            assert_eq!(utc.to_tai_duration(), expected);
            assert_eq!(parsed.to_tai_duration(), expected);
            assert_eq!(
                Epoch::from_utc_duration(duration).to_tai_duration(),
                expected
            );
        }
    }

    // A non-leap year-end must keep the same offset, even at the last nanosecond.
    assert_eq!(
        Epoch::from_gregorian_utc(2017, 12, 31, 23, 59, 59, 999_999_999)
            .to_tai_duration()
            .total_nanoseconds(),
        3_723_753_636_999_999_999
    );
}

#[cfg(feature = "std")]
#[test]
fn test_utc_str() {
    let dt_str = "2017-01-14T00:31:55 UTC";
    let dt = Epoch::from_gregorian_str(dt_str).unwrap();
    let (centuries, nanos) = dt.to_tai_duration().to_parts();
    assert_eq!(centuries, 1);
    assert_eq!(nanos, 537582752000000000);
}

#[test]
fn test_floor_ceil_round() {
    // NOTE: This test suite is more limited than the Duration equivalent because Epoch uses Durations for these operations.
    use hifitime::TimeUnits;

    let e = Epoch::from_gregorian_tai_hms(2022, 5, 20, 17, 57, 43);
    assert_eq!(
        e.ceil(1.hours()),
        Epoch::from_gregorian_tai_hms(2022, 5, 20, 18, 0, 0)
    );
    assert_eq!(
        e.floor(1.hours()),
        Epoch::from_gregorian_tai_hms(2022, 5, 20, 17, 0, 0)
    );
    assert_eq!(
        e.round(1.hours()),
        Epoch::from_gregorian_tai_hms(2022, 5, 20, 18, 0, 0)
    );
}

#[test]
fn test_ord() {
    let epoch1 = Epoch::maybe_from_gregorian(2020, 1, 8, 16, 1, 17, 100, TimeScale::TAI).unwrap();
    let epoch2 = Epoch::maybe_from_gregorian(2020, 1, 8, 16, 1, 17, 200, TimeScale::TAI).unwrap();

    assert_eq!(epoch1.max(epoch2), epoch2);
    assert_eq!(epoch2.min(epoch1), epoch1);
    assert_eq!(epoch1.cmp(&epoch1), core::cmp::Ordering::Equal);
}

#[test]
fn test_ord_same_time_scale() {
    // Epochs of one time scale are compared without a conversion to TAI. Check that the order is
    // that of TAI, including across a leap second and the reference epoch.
    let start = Epoch::from_gregorian_utc_hms(2016, 12, 31, 23, 59, 58);
    for ts in [
        TimeScale::TAI,
        TimeScale::TT,
        TimeScale::ET,
        TimeScale::TDB,
        TimeScale::UTC,
        TimeScale::GPST,
        TimeScale::GST,
        TimeScale::BDT,
        TimeScale::QZSST,
        TimeScale::IRNSST,
        TimeScale::TCG,
        TimeScale::TCB,
        TimeScale::TL,
        TimeScale::TCL,
    ] {
        for origin in [start.to_time_scale(ts).duration, Duration::ZERO] {
            for step in [
                1.nanoseconds(),
                333.nanoseconds(),
                1.microseconds(),
                250.milliseconds(),
                1.days(),
            ] {
                let epochs: Vec<Epoch> = (-20..20)
                    .map(|i| Epoch::from_duration(origin + i * step, ts))
                    .collect();
                for a in &epochs {
                    for b in &epochs {
                        assert_eq!(
                            a.cmp(b),
                            a.to_tai_duration().cmp(&b.to_tai_duration()),
                            "{a:?} {b:?}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn test_ord_same_tai_nanosecond() {
    // The conversion to TAI rounds to whole nanoseconds, so it can map two epochs 1 ns apart to
    // the same TAI epoch. They keep their order in their own time scale, in line with `==`.
    for (ts, nanoseconds) in [
        (TimeScale::ET, 851_169_671_373_827_755),
        (TimeScale::TDB, 851_169_672_180_397_689),
        (TimeScale::TCG, 1_576_972_839_225_464_795),
        (TimeScale::TCB, 1_576_972_861_464_415_434),
        (TimeScale::TCL, 1_576_972_839_307_635_583),
    ] {
        let a = Epoch::from_duration(Duration::from_parts(0, nanoseconds), ts);
        let b = a + 1.nanoseconds();
        assert_ne!(a, b);
        if matches!(ts, TimeScale::TCG | TimeScale::TCL) {
            // The other conversions use sines, whose last digit depends on the platform.
            assert_eq!(a.to_tai_duration(), b.to_tai_duration());
        }
        assert!(a < b && b > a);
    }
}

/// Regression test for the PartialEq/Ord inconsistency at the zero crossing.
///
/// This bug was invisible to conventional testing because:
/// 1. It only manifests for epochs constructed from raw Duration parts near
///    the zero crossing (centuries = -1, nanoseconds close to NPC).
/// 2. All Gregorian constructors produce normalized durations that never
///    hit the zero-crossing representation.
/// 3. The existing test_ord test above uses Gregorian dates (year 2020),
///    which are far from the zero crossing.
///
/// The test below constructs epochs directly from Duration parts to hit
/// the exact representation that triggers the inconsistency. Without
/// formal verification, finding this would require knowing the internal
/// Duration encoding AND the interaction between Duration::PartialEq's
/// zero-crossing special case and the derived Duration::Ord.
#[test]
fn test_epoch_eq_ord_consistency_at_zero_crossing() {
    use hifitime::prelude::*;

    // These two durations represent the same absolute offset (1 nanosecond)
    // but with opposite signs in the internal representation:
    //   pos = { centuries: 0, nanoseconds: 1 }  → +1 ns from J1900
    //   neg = { centuries: -1, nanoseconds: NPC-1 } → -1 ns from J1900
    //
    // Duration::PartialEq says pos == neg (opposite durations are equal).
    // But as Epochs, these are DIFFERENT points in time.
    let pos = Epoch::from_tai_duration(Duration::from_parts(0, 1));
    let neg = Epoch::from_tai_duration(Duration::from_parts(
        -1,
        hifitime::NANOSECONDS_PER_CENTURY - 1,
    ));

    // These must NOT be equal as epochs — they are 2 nanoseconds apart.
    assert_ne!(pos, neg, "Epochs at +1ns and -1ns from J1900 must differ");

    // And ordering must be consistent: pos > neg.
    assert!(pos > neg, "Epoch at +1ns must be after epoch at -1ns");

    // Verify the contract: if two epochs ARE equal, cmp must say Equal.
    let same = Epoch::from_tai_duration(Duration::from_parts(0, 1));
    assert_eq!(pos, same);
    assert_eq!(pos.cmp(&same), core::cmp::Ordering::Equal);
}

#[test]
fn regression_test_gh_145() {
    // Ceil and floor in the TAI time system
    let e = Epoch::from_gregorian_tai(2022, 10, 3, 17, 44, 29, 898032665);
    assert_eq!(
        e.floor(3.minutes()),
        Epoch::from_gregorian_tai_hms(2022, 10, 3, 17, 42, 0)
    );

    assert_eq!(
        e.ceil(3.minutes()),
        Epoch::from_gregorian_tai_hms(2022, 10, 3, 17, 45, 0)
    );

    assert_eq!(
        e.round(3.minutes()),
        Epoch::from_gregorian_tai_hms(2022, 10, 3, 17, 45, 0)
    );

    assert_eq!(
        e.round(3.minutes()),
        Epoch::from_gregorian_tai_hms(2022, 10, 3, 17, 45, 0)
    );

    // Same in UTC
    let e = Epoch::from_gregorian_utc(2022, 10, 3, 17, 44, 29, 898032665);
    assert_eq!(
        e.floor(3.minutes()),
        Epoch::from_gregorian_utc_hms(2022, 10, 3, 17, 42, 0)
    );

    assert_eq!(
        e.ceil(3.minutes()),
        Epoch::from_gregorian_utc_hms(2022, 10, 3, 17, 45, 0)
    );

    assert_eq!(
        e.round(3.minutes()),
        Epoch::from_gregorian_utc_hms(2022, 10, 3, 17, 45, 0)
    );

    // Same in TT
    let e = Epoch::from_gregorian(2022, 10, 3, 17, 44, 29, 898032665, TimeScale::TT);
    assert_eq!(
        e.floor(3.minutes()),
        Epoch::from_gregorian_hms(2022, 10, 3, 17, 42, 0, TimeScale::TT)
    );

    assert_eq!(
        e.ceil(3.minutes()),
        Epoch::from_gregorian_hms(2022, 10, 3, 17, 45, 0, TimeScale::TT)
    );

    assert_eq!(
        e.round(3.minutes()),
        Epoch::from_gregorian_hms(2022, 10, 3, 17, 45, 0, TimeScale::TT)
    );

    // Same in TDB
    let e = Epoch::from_gregorian(2022, 10, 3, 17, 44, 29, 898032665, TimeScale::TDB);
    assert_eq!(
        e.floor(3.minutes()),
        Epoch::from_gregorian_hms(2022, 10, 3, 17, 42, 0, TimeScale::TDB)
    );

    assert_eq!(
        e.ceil(3.minutes()),
        Epoch::from_gregorian_hms(2022, 10, 3, 17, 45, 0, TimeScale::TDB)
    );

    assert_eq!(
        e.round(3.minutes()),
        Epoch::from_gregorian_hms(2022, 10, 3, 17, 45, 0, TimeScale::TDB)
    );

    // Same in ET
    let e = Epoch::from_gregorian(2022, 10, 3, 17, 44, 29, 898032665, TimeScale::ET);
    assert_eq!(
        e.floor(3.minutes()),
        Epoch::from_gregorian_hms(2022, 10, 3, 17, 42, 0, TimeScale::ET)
    );

    assert_eq!(
        e.ceil(3.minutes()),
        Epoch::from_gregorian_hms(2022, 10, 3, 17, 45, 0, TimeScale::ET)
    );

    assert_eq!(
        e.round(3.minutes()),
        Epoch::from_gregorian_hms(2022, 10, 3, 17, 45, 0, TimeScale::ET)
    );
}

/// Tests that for a number of epochs covering different leap seconds, creating an Epoch with a given time scale will allow us to retrieve in that same time scale with the same value.
#[test]
fn test_timescale_recip() {
    // The general test function used throughout this verification.
    let recip_func = |utc_epoch: Epoch| {
        // Test that we can convert this epoch into another time scale and re-initialize it correctly from that value.
        for ts in &[
            TimeScale::TAI,
            TimeScale::ET,
            TimeScale::TDB,
            TimeScale::TT,
            TimeScale::UTC,
        ] {
            let converted = utc_epoch.to_duration_in_time_scale(*ts);
            let from_dur = Epoch::from_duration(converted, *ts);
            assert_eq!(utc_epoch, from_dur);

            // RFC3339 test
            #[cfg(feature = "std")]
            {
                use core::str::FromStr;
                let to_rfc = utc_epoch.to_rfc3339();
                let from_rfc = Epoch::from_str(&to_rfc).unwrap();

                println!(
                    "{} for {utc_epoch}\tto = {to_rfc}\tfrom={from_rfc}",
                    from_rfc - utc_epoch
                );

                assert_eq!(from_rfc, utc_epoch);
            }
        }
    };

    recip_func(Epoch::from_gregorian_utc(1900, 1, 9, 0, 17, 15, 0));

    recip_func(Epoch::from_gregorian_utc(1920, 7, 23, 14, 39, 29, 0));

    recip_func(Epoch::from_gregorian_utc(1954, 12, 24, 6, 6, 31, 0));

    // Test prior to official leap seconds but with some scaling, valid from 1960 to 1972 according to IAU SOFA.
    recip_func(Epoch::from_gregorian_utc(1960, 2, 14, 6, 6, 31, 0));

    // First test with some leap seconds
    recip_func(Epoch::from_gregorian_utc(
        1983,
        4,
        13,
        12,
        9,
        14,
        274_000_000,
    ));

    // Once every 400 years, there is a leap day on the new century! Joyeux anniversaire, Papa!
    recip_func(Epoch::from_gregorian_utc(2000, 2, 29, 14, 57, 29, 0));

    recip_func(Epoch::from_gregorian_utc(
        2022,
        11,
        29,
        7,
        58,
        49,
        782_000_000,
    ));

    recip_func(Epoch::from_gregorian_utc(2044, 6, 6, 12, 18, 54, 0));

    recip_func(Epoch::from_gregorian_utc(2075, 4, 30, 23, 59, 54, 0));
}

/// Tests that the time scales are included when performing operations on Epochs.
#[test]
fn test_add_durations_over_leap_seconds() {
    // Noon UTC after the first leap second is in fact ten seconds _after_ noon TAI.
    // Hence, there are as many TAI seconds since Epoch between UTC Noon and TAI Noon + 10s.
    let pre_ls_utc = Epoch::from_gregorian_utc_at_noon(1971, 12, 31);
    let pre_ls_tai = pre_ls_utc.to_time_scale(TimeScale::TAI);

    // Before the first leap second, there is no time difference between both epochs (because only IERS announced leap seconds are accounted for by default).
    assert_eq!(pre_ls_utc - pre_ls_tai, Duration::ZERO);
    // When add 24 hours to either of the them, the UTC initialized epoch will increase the duration by 36 hours in UTC, which will cause a leap second jump.
    // Therefore the difference between both epochs then becomes 10 seconds.
    assert_eq!(
        (pre_ls_utc + 1 * Unit::Day) - (pre_ls_tai + 1 * Unit::Day),
        10 * Unit::Second
    );
    // Of course this works the same way the other way around
    let post_ls_utc = pre_ls_utc + Unit::Day;
    let post_ls_tai = pre_ls_tai + Unit::Day;
    assert_eq!(
        (post_ls_utc - Unit::Day) - (post_ls_tai - Unit::Day),
        Duration::ZERO
    );
}

#[test]
fn test_add_f64_seconds() {
    let e = Epoch::from_gregorian_tai(2044, 6, 6, 12, 18, 54, 0);
    assert_eq!(e + 159 * Unit::Second, e + 159.0);
}

#[test]
#[should_panic]
fn from_infinite_tai_seconds() {
    let _ = Epoch::from_tai_seconds(f64::NAN);
}

#[test]
#[should_panic]
fn from_infinite_tai_days() {
    let _ = Epoch::from_tai_days(f64::NAN);
}

#[test]
#[should_panic]
fn from_infinite_mjd_tai_days() {
    let _ = Epoch::from_mjd_tai(f64::NAN);
}

#[test]
#[should_panic]
fn from_infinite_mjd_utc_days() {
    let _ = Epoch::from_mjd_utc(f64::NAN);
}

#[test]
#[should_panic]
fn from_infinite_jde_tai_days() {
    let _ = Epoch::from_jde_tai(f64::NAN);
}

#[test]
#[should_panic]
fn from_infinite_jde_et_days() {
    let _ = Epoch::from_jde_et(f64::NAN);
}

#[test]
#[should_panic]
fn from_infinite_jde_tdb_days() {
    let _ = Epoch::from_jde_tdb(f64::NAN);
}

#[test]
#[should_panic]
fn from_infinite_tdb_seconds() {
    let _ = Epoch::from_tdb_seconds(f64::NAN);
}

#[test]
fn test_minmax() {
    use hifitime::Epoch;

    let e0 = Epoch::from_gregorian_utc_at_midnight(2022, 10, 20);
    let e1 = Epoch::from_gregorian_utc_at_midnight(2022, 10, 21);

    assert_eq!(e0, e1.min(e0));
    assert_eq!(e0, e0.min(e1));

    assert_eq!(e1, e1.max(e0));
    assert_eq!(e1, e0.max(e1));
}

#[test]
fn test_weekday() {
    // Ensure that even when we switch the time scale of the underlying Epoch, we're still correctly computing the weekday.
    let permutate_time_scale = |e: Epoch, expect: Weekday| {
        for new_time_scale in [
            TimeScale::BDT,
            TimeScale::ET,
            TimeScale::GPST,
            TimeScale::GST,
            TimeScale::TAI,
            TimeScale::TDB,
            TimeScale::TT,
            TimeScale::UTC,
        ] {
            let e_ts = e.to_time_scale(new_time_scale);
            assert_eq!(e_ts.weekday(), expect, "error with {new_time_scale}");
        }
    };
    // J1900 was a monday
    let j1900 = J1900_REF_EPOCH;
    assert_eq!(j1900.weekday(), Weekday::Sunday);
    permutate_time_scale(j1900, Weekday::Sunday);
    // 1 nanosec into TAI: still a monday
    let j1900_1ns = Epoch::from_gregorian_tai(1900, 01, 01, 0, 0, 0, 1);
    assert_eq!(j1900_1ns.weekday(), Weekday::Monday);
    permutate_time_scale(j1900_1ns, Weekday::Monday);
    // some portion of that day: still a mon day
    let j1900_10h_123_ns = Epoch::from_gregorian_tai(1900, 01, 01, 10, 00, 00, 123);
    assert_eq!(j1900_10h_123_ns.weekday(), Weekday::Monday);
    permutate_time_scale(j1900_10h_123_ns, Weekday::Monday);
    // Day +1: tuesday
    let j1901 = j1900 + Duration::from_days(1.0);
    assert_eq!(j1901.weekday(), Weekday::Monday);
    permutate_time_scale(j1901, Weekday::Monday);
    // 1 ns into tuesday, still a tuesday
    let j1901 = j1901 + Duration::from_nanoseconds(1.0);
    assert_eq!(j1901.weekday(), Weekday::Monday);
    permutate_time_scale(j1901, Weekday::Monday);
    // 6 days into TAI was a sunday
    let e = j1900 + Duration::from_days(6.0);
    assert_eq!(e.weekday(), Weekday::Saturday);
    permutate_time_scale(e, Weekday::Saturday);
    // 6 days + some tiny offset, still a sunday
    let e = e + Duration::from_nanoseconds(10000.0);
    assert_eq!(e.weekday(), Weekday::Saturday);
    permutate_time_scale(e, Weekday::Saturday);
    // 7 days into TAI: back to a monday
    let e = j1900 + Duration::from_days(7.0);
    assert_eq!(e.weekday(), Weekday::Sunday);
    permutate_time_scale(e, Weekday::Sunday);
    // 2022/12/01 was a thursday
    let epoch = Epoch::from_gregorian_utc_at_midnight(2022, 12, 01);
    assert_eq!(epoch.weekday_utc(), Weekday::Thursday);
    permutate_time_scale(epoch, Weekday::Thursday);
    // 2022/11/28 was a monday
    let epoch = Epoch::from_gregorian_utc_at_midnight(2022, 11, 28);
    assert_eq!(epoch.weekday_utc(), Weekday::Monday);
    permutate_time_scale(epoch, Weekday::Monday);
    // 1988/01/02 was a Saturday
    let epoch = Epoch::from_gregorian_utc_at_midnight(1988, 1, 2);
    assert_eq!(epoch.weekday_utc(), Weekday::Saturday);
    permutate_time_scale(epoch, Weekday::Saturday);

    let epoch_tai = BDT_REF_EPOCH;
    assert_eq!(epoch_tai.weekday(), Weekday::Sunday);

    let epoch_tai = GST_REF_EPOCH;
    assert_eq!(epoch_tai.weekday(), Weekday::Sunday);
}

#[test]
fn test_weekday_near_midnight() {
    // 2026-10-25 was a Sunday: in its last nanoseconds, the f64 day count rounded up to Monday.
    let monday = Epoch::from_gregorian_tai_at_midnight(2026, 10, 26);
    for ns in [1, 100, 1_000] {
        let sunday = monday - ns * Unit::Nanosecond;
        assert_eq!(sunday.weekday(), Weekday::Sunday, "{sunday}");
        assert_eq!(sunday.next(Weekday::Monday), sunday + 1 * Unit::Day);
    }
    assert_eq!(monday.weekday(), Weekday::Monday);

    let monday = Epoch::from_gregorian_utc_at_midnight(2026, 10, 26);
    assert_eq!(
        (monday - 1 * Unit::Nanosecond).weekday_utc(),
        Weekday::Sunday
    );
    assert_eq!(monday.weekday_utc(), Weekday::Monday);

    // Before 1900-01-01 (a Monday), the duration is negative.
    let monday = Epoch::from_gregorian_tai_at_midnight(1900, 1, 1);
    assert_eq!((monday - 1 * Unit::Nanosecond).weekday(), Weekday::Sunday);
    assert_eq!((monday - 7 * Unit::Day).weekday(), Weekday::Monday);
}

#[test]
fn test_get_time() {
    let epoch = Epoch::from_gregorian_utc(2022, 12, 01, 10, 11, 12, 13);
    assert_eq!(epoch.hours(), 10);
    assert_eq!(epoch.minutes(), 11);
    assert_eq!(epoch.seconds(), 12);
    assert_eq!(epoch.milliseconds(), 0);
    assert_eq!(epoch.microseconds(), 0);
    assert_eq!(epoch.nanoseconds(), 13);

    let epoch_midnight = epoch.with_hms(0, 0, 0);
    assert_eq!(
        epoch_midnight,
        Epoch::from_gregorian_utc_at_midnight(2022, 12, 01) + 13 * Unit::Nanosecond
    );

    let epoch_midnight = epoch.with_hms_strict(0, 0, 0);
    assert_eq!(
        epoch_midnight,
        Epoch::from_gregorian_utc_at_midnight(2022, 12, 01)
    );

    let epoch = Epoch::from_gregorian_utc(2022, 12, 01, 10, 11, 12, 13);
    let other_utc = Epoch::from_gregorian_utc(2024, 12, 01, 20, 21, 22, 23);
    let other = other_utc.to_time_scale(TimeScale::TDB);

    assert_eq!(
        epoch.with_hms_from(other),
        Epoch::from_gregorian_utc(2022, 12, 01, 20, 21, 22, 13)
    );

    assert_eq!(
        epoch.with_hms_strict_from(other),
        Epoch::from_gregorian_utc(2022, 12, 01, 20, 21, 22, 0)
    );

    assert_eq!(
        epoch.with_time_from(other),
        Epoch::from_gregorian_utc(2022, 12, 01, 20, 21, 22, 23)
    );
}

#[test]
fn test_start_of_week() {
    // 2022/12/01 + some offset, was a thursday
    let epoch = Epoch::from_gregorian_utc(2022, 12, 01, 10, 11, 12, 13);
    assert_eq!(epoch.weekday_utc(), Weekday::Thursday);
    // 2022/11/27 was the related sunday / start of week
    assert_eq!(
        epoch.previous_weekday_at_midnight(Weekday::Sunday),
        Epoch::from_gregorian_utc_at_midnight(2022, 11, 27)
    );
    assert_eq!(
        epoch
            .previous_weekday_at_midnight(Weekday::Sunday)
            .weekday_utc(),
        Weekday::Sunday
    );

    let epoch = Epoch::from_gregorian_utc(2022, 09, 15, 01, 01, 01, 01);
    assert_eq!(epoch.weekday_utc(), Weekday::Thursday);
    assert_eq!(
        epoch.previous_weekday_at_midnight(Weekday::Sunday),
        Epoch::from_gregorian_utc_at_midnight(2022, 09, 11)
    );
    assert_eq!(
        epoch
            .previous_weekday_at_midnight(Weekday::Sunday)
            .weekday_utc(),
        Weekday::Sunday
    );
}

#[test]
fn test_time_of_week() {
    // TAI
    // 0W + 10s + 10ns into TAI
    let epoch = Epoch::from_time_of_week(0, 10 * 1_000_000_000 + 10, TimeScale::TAI);
    assert_eq!(epoch.to_gregorian_utc(), (1900, 01, 01, 00, 00, 10, 10));
    assert_eq!(epoch.to_time_of_week(), (0, 10 * 1_000_000_000 + 10));

    // TAI<=>UTC
    let epoch_utc = epoch.to_time_scale(TimeScale::UTC);
    let (week, tow) = epoch_utc.to_time_of_week();
    assert_eq!(
        Epoch::from_time_of_week(week, tow, TimeScale::UTC),
        epoch_utc
    );

    // 1W + 10s + 10ns into TAI
    let epoch = Epoch::from_time_of_week(1, 10 * 1_000_000_000 + 10, TimeScale::TAI);
    assert_eq!(epoch.to_gregorian_utc(), (1900, 01, 08, 00, 00, 10, 10));

    // GPST
    // https://www.labsat.co.uk/index.php/en/gps-time-calculator
    // 01/12/2022 00:00:00 <=> (2238, 345_618_000_000_000)
    //      2238 weeks since 1980 + 345_600_000_000_000 ns since previous Sunday
    //                            +      18_000_000_000 ns for elapsed leap seconds
    let epoch = Epoch::from_time_of_week(2238, 345_618_000_000_000, TimeScale::GPST);
    assert_eq!(epoch.to_gregorian_utc(), (2022, 12, 01, 00, 00, 00, 00));
    assert_eq!(epoch.to_time_of_week(), (2238, 345_618_000_000_000));

    let epoch_utc = epoch.to_time_scale(TimeScale::UTC);
    let (utc_wk, utc_tow) = epoch_utc.to_time_of_week();
    assert_eq!(
        Epoch::from_time_of_week(utc_wk, utc_tow, TimeScale::UTC),
        epoch_utc
    );

    // GPST and QZSST share the same properties at all times
    let epoch_qzsst = epoch.to_time_scale(TimeScale::QZSST);
    assert_eq!(epoch.to_gregorian_utc(), epoch_qzsst.to_gregorian_utc());

    let gps_qzss_offset = TimeScale::GPST.reference_epoch() - TimeScale::QZSST.reference_epoch();
    assert_eq!(gps_qzss_offset.total_nanoseconds(), 0); // no offset

    // 06/01/1980 01:00:00 = 1H into GPST <=> (0, 3_618_000_000_000)
    let epoch = Epoch::from_time_of_week(0, 3_618_000_000_000, TimeScale::GPST);
    assert_eq!(epoch.to_gregorian_utc(), (1980, 01, 06, 01, 00, 18, 00));
    assert_eq!(epoch.to_time_of_week(), (0, 3_618_000_000_000));

    let epoch_utc = epoch.to_time_scale(TimeScale::UTC);
    let (utc_wk, utc_tow) = epoch_utc.to_time_of_week();
    assert_eq!(
        Epoch::from_time_of_week(utc_wk, utc_tow, TimeScale::UTC),
        epoch_utc
    );

    // 01/01/1981 01:00:00 = 51W + 1 hour into GPS epoch <=> 51, 349_218_000_000_000
    let epoch = Epoch::from_time_of_week(51, 349_218_000_000_000, TimeScale::GPST);
    assert_eq!(epoch.to_gregorian_utc(), (1981, 01, 01, 01, 00, 18, 00));
    assert_eq!(epoch.to_time_of_week(), (51, 349_218_000_000_000));

    // 06/25/1980 13:07:19 = 24W + 13:07:19 into GPS epoch <=> 24, 306_457_000_000_000
    let epoch = Epoch::from_time_of_week(24, 306_457_000_000_000, TimeScale::GPST);
    assert_eq!(
        epoch.to_gregorian_utc(),
        (1980, 06, 25, 13, 07, 18 + 19, 00)
    );
    assert_eq!(epoch.to_time_of_week(), (24, 306_457_000_000_000));

    // <=>UTC
    let epoch_utc = epoch.to_time_scale(TimeScale::UTC);
    let (week, tow) = epoch_utc.to_time_of_week();
    assert_eq!(
        Epoch::from_time_of_week(week, tow, TimeScale::UTC),
        epoch_utc
    );

    // add 1 nanos
    let epoch = Epoch::from_time_of_week(2238, 345_618_000_000_001, TimeScale::GPST);
    assert_eq!(epoch.to_gregorian_utc(), (2022, 12, 01, 00, 00, 00, 01));

    // <=>UTC
    let epoch_utc = epoch.to_time_scale(TimeScale::UTC);
    let (week, tow) = epoch_utc.to_time_of_week();
    assert_eq!(
        Epoch::from_time_of_week(week, tow, TimeScale::UTC),
        epoch_utc
    );

    // add 1/2 day
    let epoch = Epoch::from_time_of_week(2238, 475_218_000_000_000, TimeScale::GPST);
    assert_eq!(epoch.to_gregorian_utc(), (2022, 12, 02, 12, 00, 00, 00));

    // <=>UTC
    let epoch_utc = epoch.to_time_scale(TimeScale::UTC);
    let (week, tow) = epoch_utc.to_time_of_week();
    assert_eq!(
        Epoch::from_time_of_week(week, tow, TimeScale::UTC),
        epoch_utc
    );

    // add 1/2 day + 3 hours + 27 min + 19s +10ns
    let epoch = Epoch::from_time_of_week(2238, 487_657_000_000_010, TimeScale::GPST);
    assert_eq!(epoch.to_gregorian_utc(), (2022, 12, 02, 15, 27, 19, 10));

    // <=>UTC
    let epoch_utc = epoch.to_time_scale(TimeScale::UTC);
    let (week, tow) = epoch_utc.to_time_of_week();
    assert_eq!(
        Epoch::from_time_of_week(week, tow, TimeScale::UTC),
        epoch_utc
    );

    // 1H into Galileo timescale
    let epoch = Epoch::from_time_of_week(0, 3_600_000_000_000, TimeScale::GST);
    let expected_tai = TimeScale::GST.reference_epoch() + Duration::from_hours(1.0);
    assert_eq!(epoch.to_gregorian_utc(), expected_tai.to_gregorian_utc());
    assert_eq!(epoch.to_time_of_week(), (0, 3_600_000_000_000));

    // <=>UTC
    let epoch_utc = epoch.to_time_scale(TimeScale::UTC);
    let (week, tow) = epoch_utc.to_time_of_week();
    assert_eq!(
        Epoch::from_time_of_week(week, tow, TimeScale::UTC),
        epoch_utc
    );

    // 1W + 128H into Galileo timescale
    let epoch = Epoch::from_time_of_week(1, 128 * 3600 * 1_000_000_000, TimeScale::GST);
    let expected_tai =
        TimeScale::GST.reference_epoch() + Duration::from_days(7.0) + Duration::from_hours(128.0);
    assert_eq!(epoch.to_gregorian_utc(), expected_tai.to_gregorian_utc());
    assert_eq!(epoch.to_time_of_week(), (1, 128 * 3600 * 1_000_000_000));

    // <=>UTC
    let epoch_utc = epoch.to_time_scale(TimeScale::UTC);
    let (week, tow) = epoch_utc.to_time_of_week();
    assert_eq!(
        Epoch::from_time_of_week(week, tow, TimeScale::UTC),
        epoch_utc
    );

    // 13.5H into BeiDou timescale
    let epoch = Epoch::from_time_of_week(
        0,
        13 * 3600 * 1_000_000_000 + 1800 * 1_000_000_000,
        TimeScale::BDT,
    );
    let expected_tai = TimeScale::BDT.reference_epoch() + Duration::from_hours(13.5);
    assert_eq!(epoch.to_gregorian_utc(), expected_tai.to_gregorian_utc());
    assert_eq!(
        epoch.to_time_of_week(),
        (0, 13 * 3600 * 1_000_000_000 + 1800 * 1_000_000_000)
    );

    // <=>UTC
    let epoch_utc = epoch.to_time_scale(TimeScale::UTC);
    let (week, tow) = epoch_utc.to_time_of_week();
    assert_eq!(
        Epoch::from_time_of_week(week, tow, TimeScale::UTC),
        epoch_utc
    );

    // 10W + 36.25 H into BeiDou Timescale
    let epoch = Epoch::from_time_of_week(
        10,
        36 * 3600 * 1_000_000_000 + 900 * 1_000_000_000,
        TimeScale::BDT,
    );
    let expected_tai =
        TimeScale::BDT.reference_epoch() + Duration::from_days(70.0) + Duration::from_hours(36.25);
    assert_eq!(epoch.to_gregorian_utc(), expected_tai.to_gregorian_utc());
    assert_eq!(
        epoch.to_time_of_week(),
        (10, 36 * 3600 * 1_000_000_000 + 900 * 1_000_000_000)
    );

    // <=>UTC
    let epoch_utc = epoch.to_time_scale(TimeScale::UTC);
    let (week, tow) = epoch_utc.to_time_of_week();
    assert_eq!(
        Epoch::from_time_of_week(week, tow, TimeScale::UTC),
        epoch_utc
    );
}

/// Tests that for a number of epochs covering different leap seconds, creating an Epoch with a given time scale will allow us to retrieve in that same time scale with the same value.
#[test]
fn test_day_of_year() {
    // The general test function used throughout this verification.
    let recip_func = |utc_epoch: Epoch| {
        // Test that we can convert this epoch into another time scale and re-initialize it correctly from that value.
        for ts in &[
            TimeScale::UTC,
            TimeScale::TAI,
            TimeScale::TT,
            TimeScale::ET,
            TimeScale::TDB,
        ] {
            let epoch = utc_epoch.to_time_scale(*ts);
            let (year, days) = epoch.year_days_of_year();
            let rebuilt = Epoch::from_day_of_year(year, days, *ts);
            assert!(
                (epoch - rebuilt).abs() < 50 * Unit::Nanosecond,
                "{} recip error = {} for {}",
                ts,
                epoch - rebuilt,
                epoch
            );
        }
    };

    recip_func(Epoch::from_gregorian_utc(1900, 1, 9, 0, 17, 15, 0));

    recip_func(Epoch::from_gregorian_utc(1920, 7, 23, 14, 39, 29, 0));

    recip_func(Epoch::from_gregorian_utc(1954, 12, 24, 6, 6, 31, 0));

    // Test prior to official leap seconds but with some scaling, valid from 1960 to 1972 according to IAU SOFA.
    recip_func(Epoch::from_gregorian_utc(1960, 2, 14, 6, 6, 31, 0));

    // First test with some leap seconds
    recip_func(Epoch::from_gregorian_utc(
        1983,
        4,
        13,
        12,
        9,
        14,
        274_000_000,
    ));

    // Once every 400 years, there is a leap day on the new century! Joyeux anniversaire, Papa!
    recip_func(Epoch::from_gregorian_utc(2000, 2, 29, 14, 57, 29, 0));

    recip_func(Epoch::from_gregorian_utc(
        2022,
        11,
        29,
        7,
        58,
        49,
        782_000_000,
    ));

    recip_func(Epoch::from_gregorian_utc(2044, 6, 6, 12, 18, 54, 0));

    recip_func(Epoch::from_gregorian_utc(2075, 4, 30, 23, 59, 54, 0));
}

/// Tests that for a number of epochs covering different leap seconds, creating an Epoch with a given time scale will allow us to retrieve in that same time scale with the same value.
#[test]
fn test_epoch_formatter() {
    use core::str::FromStr;
    use hifitime::efmt::consts::*;

    let bday = Epoch::from_gregorian_utc(2000, 2, 29, 14, 57, 29, 37);

    let fmt_iso_ord = Formatter::new(bday, ISO8601_ORDINAL);
    assert_eq!(format!("{fmt_iso_ord}"), "2000-060");

    let fmt_iso_ord = Formatter::new(bday, Format::from_str("%j").unwrap());
    assert_eq!(format!("{fmt_iso_ord}"), "060");

    // The last nanosecond of a day stays on that day.
    let new_years_eve = Epoch::from_gregorian_utc(2026, 12, 31, 23, 59, 59, 999_999_999);
    let fmt_iso_ord = Formatter::new(new_years_eve, ISO8601_ORDINAL);
    assert_eq!(format!("{fmt_iso_ord}"), "2026-365");
    let fmt_iso_ord = Formatter::new(new_years_eve - 1 * Unit::Day, ISO8601_ORDINAL);
    assert_eq!(format!("{fmt_iso_ord}"), "2026-364");

    let fmt_iso = Formatter::new(bday, ISO8601);
    assert_eq!(format!("{fmt_iso}"), format!("{bday}"));

    let fmt = Formatter::new(bday, ISO8601_DATE);
    assert_eq!(format!("{fmt}"), format!("2000-02-29"));

    let fmt = Formatter::new(bday, RFC2822);
    assert_eq!(format!("{fmt}"), format!("Tue, 29 Feb 2000 14:57:29"));

    let fmt = Formatter::new(bday, RFC2822_LONG);
    assert_eq!(
        format!("{fmt}"),
        format!("Tuesday, 29 February 2000 14:57:29")
    );

    // Decimal week day starts counting at zero ... it's dumb.
    let fmt = Formatter::new(bday, Format::from_str("%w").unwrap());
    assert_eq!(format!("{fmt}"), format!("2"));

    let init_str = "1994-11-05T08:15:30-05:00";
    let e = Epoch::from_str(init_str).unwrap();

    let fmt = Format::from_str("%Y-%m-%dT%H:%M:%S.%f%z").unwrap();
    assert_eq!(fmt, RFC3339);

    let fmtd = Formatter::with_timezone(e, Duration::from_str("-05:00").unwrap(), RFC3339_FLEX);

    assert_eq!(init_str, format!("{fmtd}"));

    let init_str = "1994-11-05T08:15:30+05:00";
    let e = Epoch::from_str(init_str).unwrap();

    let fmtd = Formatter::with_timezone(e, Duration::from_str("+05:00").unwrap(), RFC3339_FLEX);

    assert_eq!(init_str, format!("{fmtd}"));

    assert_eq!(
        format!("{:?}", Format::from_str("%A, ").unwrap()),
        "EpochFormat:`Weekday, `"
    );
    assert_eq!(
        format!("{:?}", Format::from_str("%A,?").unwrap()),
        "EpochFormat:`Weekday,?`"
    );

    assert_eq!(
        format!("{:?}", Format::from_str("%y,?").unwrap()),
        "EpochFormat:`YearShort,?`"
    );

    // Test an invalid token
    assert_eq!(
        Format::from_str("%p"),
        Err(hifitime::ParsingError::UnknownToken { token: 'p' })
    );
}

#[test]
fn test_to_tai_time_scale() {
    let j1900_ref = J1900_REF_EPOCH;
    assert_eq!(j1900_ref, j1900_ref.to_time_scale(TimeScale::TAI));
    let j2000_ref = J2000_REF_EPOCH;
    assert_eq!(j2000_ref, j2000_ref.to_time_scale(TimeScale::TAI));
    let j2000_to_j1900 = j2000_ref - j1900_ref;
    assert_eq!(j2000_to_j1900, Duration::from_parts(1, 0));
}

#[cfg(feature = "std")]
#[test]
fn test_leap_seconds_file() {
    use hifitime::leap_seconds::{LatestLeapSeconds, LeapSecondsFile};

    let provider = LeapSecondsFile::from_path("data/leap-seconds.list").unwrap();

    let default = LatestLeapSeconds::default();

    // Check that we read the data correctly knowing that the IERS data only contains the announced leap seconds.
    let mut pos = 0;
    for expected in default {
        if expected.announced_by_iers {
            assert_eq!(expected, provider[pos]);
            pos += 1;
        }
    }
}

#[test]
fn test_leap_second_iteration() {
    use hifitime::leap_seconds::{LatestLeapSeconds, LeapSecondProvider};
    use std::collections::VecDeque;

    fn check(provider: impl LeapSecondProvider + Clone) {
        for reverse_first in [false, true] {
            let mut remaining: VecDeque<_> = provider.clone().collect();
            let mut iter = provider.clone();
            let mut reverse = reverse_first;
            assert_eq!(iter.size_hint(), (remaining.len(), Some(remaining.len())));
            while !remaining.is_empty() {
                if reverse {
                    assert_eq!(iter.next_back(), remaining.pop_back());
                } else {
                    assert_eq!(iter.next(), remaining.pop_front());
                }
                assert_eq!(iter.size_hint(), (remaining.len(), Some(remaining.len())));
                reverse = !reverse;
            }
            for _ in 0..2 {
                assert_eq!(iter.next(), None);
                assert_eq!(iter.next_back(), None);
                assert_eq!(iter.size_hint(), (0, Some(0)));
            }
        }
    }

    check(LatestLeapSeconds::default());
    #[cfg(feature = "std")]
    {
        use hifitime::leap_seconds::LeapSecondsFile;
        check(LeapSecondsFile::from_path("data/leap-seconds.list").unwrap());
        check(LeapSecondsFile::default());
        check(LeapSecondsFile::from_content("0 10".to_string()).unwrap());
    }
}

#[test]
fn test_leap_seconds_with_partial_provider() {
    use hifitime::leap_seconds::{LatestLeapSeconds, LeapSecondProvider};

    fn check(mut provider: impl LeapSecondProvider) {
        let epoch = Epoch::from_gregorian_utc_at_midnight(2020, 1, 1);
        assert!(provider.next().is_some());
        assert_eq!(epoch.leap_seconds_with(true, provider), Some(37.0));
    }

    check(LatestLeapSeconds::default());
    #[cfg(feature = "std")]
    use hifitime::leap_seconds::LeapSecondsFile;
    #[cfg(feature = "std")]
    check(LeapSecondsFile::from_path("data/leap-seconds.list").unwrap());
}

#[test]
fn test_from_str_invalid_char_boundary_regression() {
    use core::str::FromStr;
    // This starts with '\u{202b}' which is a 3-byte RTL override char in UTF-8: "\xe2\x80\xab"
    // Previously, checking if &s[..2] == "JD" would panic on this string.
    let s = "\u{202b}xxxxxxx";
    let res = Epoch::from_str(s);
    assert!(res.is_err());
}

#[test]
fn regression_test_gh_204() {
    use core::str::FromStr;

    let e1700 = Epoch::from_str("1700-01-01T00:00:00 TAI").unwrap();
    assert_eq!(format!("{e1700:x}"), "1700-01-01T00:00:00 TAI");

    let e1700 = Epoch::from_str("1700-04-17T02:10:09 TAI").unwrap();
    assert_eq!(format!("{e1700:x}"), "1700-04-17T02:10:09 TAI");

    let e1799 = Epoch::from_str("1799-01-01T00:00:01 TAI").unwrap();
    assert_eq!(format!("{e1799:x}"), "1799-01-01T00:00:01 TAI");

    let e1899 = Epoch::from_str("1899-01-01T00:00:00 TAI").unwrap();
    assert_eq!(format!("{e1899:x}"), "1899-01-01T00:00:00 TAI");

    let e1900_m1 = Epoch::from_str("1899-12-31T23:59:59 TAI").unwrap();
    assert_eq!(format!("{e1900_m1:x}"), "1899-12-31T23:59:59 TAI");
}

#[test]
fn regression_test_gh_272() {
    use core::str::FromStr;

    let epoch = Epoch::from_str("2021-12-21T00:00:00 GPST").unwrap();

    let (years, day_of_year) = epoch.year_days_of_year();

    assert!((day_of_year) < DAYS_PER_YEAR);
    assert!(day_of_year > 0.0);
    assert_eq!(day_of_year, 355.0);

    assert_eq!(years, 2021);

    // Check that even in GPST, we start counting the days at one, in all timescales.
    for ts in [
        TimeScale::TAI,
        TimeScale::GPST,
        TimeScale::UTC,
        TimeScale::GST,
        TimeScale::BDT,
    ] {
        let epoch = Epoch::from_gregorian_at_midnight(2021, 12, 31, ts);
        let (years, day_of_year) = epoch.year_days_of_year();
        assert_eq!(years, 2021);
        assert_eq!(day_of_year, 365.0);

        let epoch = Epoch::from_gregorian_at_midnight(2020, 12, 31, ts);
        let (years, day_of_year) = epoch.year_days_of_year();
        assert_eq!(years, 2020);
        // 366 days in 2020, leap year.
        assert_eq!(day_of_year, 366.0);

        let epoch = Epoch::from_gregorian_at_midnight(2021, 1, 1, ts);
        let (years, day_of_year) = epoch.year_days_of_year();
        assert_eq!(years, 2021);
        assert_eq!(day_of_year, 1.0);
    }
}

#[test]
fn regression_test_gh_261() {
    // Validation cases from https://aa.usno.navy.mil/calculated/juliandate?ID=AA&date=1607-01-25&era=AD&time=00%3A00%3A00.000&submit=Get+Date
    let validation_cases = &[2308028.5, 2308087.5, 2308240.5, 2308362.5];
    for year in [1607, 1809, 1988, 2027, 2021] {
        for (mcnt, month) in [1, 3, 8, 12].iter().enumerate() {
            for day in 25..=30 {
                let epoch = Epoch::from_gregorian_utc(year, *month, day, 0, 0, 0, 0);

                // Check the Julian date only for the validation cases we have.
                if year == 1607 {
                    // The initial validation cases is 25 days away.
                    let expected = validation_cases[mcnt] - 25.0 + (day as f64);

                    assert_eq!(
                        epoch.to_jde_utc_days(),
                        expected,
                        "err = {}",
                        epoch.to_jde_utc_days() - expected
                    );
                }

                // Always check the formatting of the date.
                assert_eq!(
                    format!("{epoch}"),
                    format!("{year}-{month:02}-{day:02}T00:00:00 UTC")
                );
            }
        }
    }
}

#[test]
fn regression_test_gh_209() {
    let t = Epoch::from_time_of_week(1983, 0, TimeScale::GPST);

    println!("{t}");
    // Should print

    assert_eq!(format!("{t}"), format!("2018-01-07T00:00:00 GPST"));

    let t = Epoch::from_time_of_week(1982, 604800000000000 - 19000000000, TimeScale::GPST);
    println!("{t}");
}

#[cfg(feature = "std")]
#[test]
fn regression_test_gh_282() {
    assert_eq!(
        "1900-01-01T00:00:00 UTC",
        format!("{}", Epoch::from_utc_duration(0_f64.nanoseconds()))
    );
    // NOTE: Hifitime's prime epoch is midnight on 1900-01-01, but the Julian date J1900 is at noon.
    // This explains why the calculation returns `0.5` with a zero duration UTC epoch.
    assert_eq!(
        "2415020.5",
        format!(
            "{}",
            Epoch::from_utc_duration(0_f64.nanoseconds()).to_jde_utc_days()
        )
    );
    assert_eq!(
        "2000-01-01T12:00:00 TAI",
        format!(
            "{}",
            Epoch::from_jde_tai(JD_J2000).to_gregorian_str(hifitime::TimeScale::TAI)
        )
    );
}

#[cfg(feature = "std")]
#[test]
fn regression_test_gh_288() {
    use core::str::FromStr;
    let epoch = Epoch::from_str("2021-03-06 11:14:40.9960 GPST").unwrap();
    let epoch_from_gpst =
        Epoch::from_gregorian(2021, 3, 6, 11, 14, 40, 996_000_000, TimeScale::GPST);

    assert_eq!(
        "2021-03-06T11:14:40.996000000 GPST",
        format!("{}", epoch.to_gregorian_str(TimeScale::GPST))
    );
    assert_eq!(
        format!("{}", epoch_from_gpst.to_gregorian_str(TimeScale::GPST)),
        format!("{}", epoch.to_gregorian_str(TimeScale::GPST))
    );
    assert_eq!("2021-03-06T11:14:40.996000000 GPST", format!("{epoch}"));
    assert_eq!(
        "2021-03-06T11:14:40.996000",
        format!("{}", epoch.to_isoformat())
    );
    assert_eq!(
        "2021-03-06T11:14:22.996000000 UTC",
        format!("{}", epoch.to_gregorian_str(TimeScale::UTC))
    );
    assert_eq!("2021-03-06T11:14:22.996000000 UTC", format!("{epoch:?}"));

    let epoch = Epoch::from_str("2021-03-06 11:14:40.9960 UTC").unwrap();
    assert_eq!(
        "2021-03-06T11:14:58.996000000 GPST",
        format!("{}", epoch.to_gregorian_str(TimeScale::GPST))
    );
    assert_eq!("2021-03-06T11:14:40.996000000 UTC", format!("{epoch:?}"));
    assert_eq!(
        "2021-03-06T11:14:40.996000000 UTC",
        format!("{}", epoch.to_gregorian_str(TimeScale::UTC))
    );
    assert_eq!("2021-03-06T11:14:40.996000000 UTC", format!("{epoch}"));

    assert_eq!(
        "2021-03-06T11:14:40.996000",
        format!("{}", epoch.to_isoformat())
    );
}

#[test]
fn regression_test_gh_317() {
    // This bug was due to "now-ish" GNSS times being rounded when converted to f64 upon initialization from their u64 nanoseconds.

    use core::str::FromStr;
    let epoch = Epoch::from_str("2020-11-15 12:34:56.789 GPST").unwrap();
    let nanos = epoch.to_gpst_nanoseconds().unwrap();

    // We'll use these nanoseconds to initialize any of the GNSS time scales and ensure that we can retrieve the correct nanoseconds.
    assert_eq!(
        Epoch::from_gpst_nanoseconds(nanos)
            .to_gpst_nanoseconds()
            .unwrap(),
        nanos
    );
    assert_eq!(
        Epoch::from_gst_nanoseconds(nanos)
            .to_gst_nanoseconds()
            .unwrap(),
        nanos
    );
    assert_eq!(
        Epoch::from_bdt_nanoseconds(nanos)
            .to_bdt_nanoseconds()
            .unwrap(),
        nanos
    );
    assert_eq!(
        Epoch::from_qzsst_nanoseconds(nanos)
            .to_qzsst_nanoseconds()
            .unwrap(),
        nanos
    );
}

#[test]
fn mjd_calendar_reference() {
    let constructors: [(TimeScale, fn(f64) -> Epoch); 6] = [
        (TimeScale::TAI, Epoch::from_mjd_tai),
        (TimeScale::UTC, Epoch::from_mjd_utc),
        (TimeScale::GPST, Epoch::from_mjd_gpst),
        (TimeScale::QZSST, Epoch::from_mjd_qzsst),
        (TimeScale::GST, Epoch::from_mjd_gst),
        (TimeScale::BDT, Epoch::from_mjd_bdt),
    ];

    for (time_scale, from_mjd) in constructors {
        for (days, year, month, day, hour) in [
            (60_310.0, 2024, 1, 1, 0),
            (60_310.5, 2024, 1, 1, 12),
            (44_244.0, 1980, 1, 6, 0),
            (0.0, 1858, 11, 17, 0),
        ] {
            let expected = Epoch::from_gregorian(year, month, day, hour, 0, 0, 0, time_scale);
            assert_eq!(from_mjd(days), expected, "{time_scale} MJD {days}");
            assert_eq!(Epoch::from_mjd_in_time_scale(days, time_scale), expected);
        }
    }
}

#[test]
fn regression_test_gh_533_jde_and_mjd_agree() {
    // JD is by definition MJD + 2400000.5, so both initializers must describe the same instant.
    // This used to be off by 19 seconds in the GNSS time scales because the Julian date path
    // subtracted the full reference epoch offset while the modified Julian date path subtracted
    // that offset rounded down to a whole minute. The four relativistic time scales (TCG, TL,
    // TCL and TCB) are excluded on purpose: their reference epochs are defined in TT, so their
    // Julian date is defined from the exact reference epoch, as SOFA expects, and is covered by
    // the SOFA validation tests.
    for time_scale in [
        TimeScale::TAI,
        TimeScale::UTC,
        TimeScale::TT,
        TimeScale::ET,
        TimeScale::TDB,
        TimeScale::GPST,
        TimeScale::QZSST,
        TimeScale::GST,
        TimeScale::BDT,
    ] {
        for mjd in [60_310.0, 51_544.5, 44_244.0, 0.0] {
            let from_mjd = Epoch::from_mjd_in_time_scale(mjd, time_scale);
            let from_jde = Epoch::from_jde_in_time_scale(mjd + MJD_OFFSET, time_scale);
            assert_eq!(from_mjd, from_jde, "{time_scale} at MJD {mjd}");
        }
    }

    // Spot check: 2024-01-01T00:00:00 GPST is 2023-12-31T23:59:42 UTC because GPST runs 18 seconds
    // ahead of UTC.
    assert_eq!(
        Epoch::from_jde_gpst(2_460_310.5).to_time_scale(TimeScale::UTC),
        Epoch::from_gregorian_utc(2023, 12, 31, 23, 59, 42, 0)
    );
}

#[cfg(feature = "std")]
#[test]
fn regression_test_gh_302() {
    let days = 60660.0;
    let mjd = Epoch::from_mjd_utc(days);
    let extra_duration = 2 * Unit::Hour + 5 * Unit::Minute + 8 * Unit::Second;
    let mjd_plus_duration = mjd + extra_duration;
    assert_eq!(
        mjd_plus_duration.to_mjd_utc_days(),
        days + extra_duration.to_unit(Unit::Day)
    );
    assert_eq!(
        mjd_plus_duration.to_gregorian_str(TimeScale::UTC),
        "2024-12-16T02:05:08 UTC"
    );

    // Repeat with JDE
    let jde = Epoch::from_jde_utc(days + MJD_OFFSET);
    let extra_duration = 2 * Unit::Hour + 5 * Unit::Minute + 8 * Unit::Second;
    let jde_plus_duration = jde + extra_duration;
    assert_eq!(
        mjd_plus_duration.to_mjd_utc_days(),
        days + extra_duration.to_unit(Unit::Day)
    );
    assert_eq!(
        jde_plus_duration.to_gregorian_str(TimeScale::UTC),
        "2024-12-16T02:05:08 UTC"
    );
}

#[cfg(feature = "std")]
#[test]
fn regression_test_gh_409_far_future_printing() {
    let future = Epoch::from_gregorian_tai(20000, 2, 9, 14, 57, 29, 37);
    assert_eq!("20000-02-09T14:57:29.000000037 TAI", format!("{future}"));
    assert_eq!(future.to_gregorian_tai(), (20000, 2, 9, 14, 57, 29, 37));

    let past = Epoch::from_gregorian_tai(-20000, 2, 9, 14, 57, 29, 37);
    assert_eq!("-20000-02-09T14:57:29.000000037 TAI", format!("{past}"));
    assert_eq!(past.to_gregorian_tai(), (-20000, 2, 9, 14, 57, 29, 37));
}

#[cfg(feature = "std")]
#[test]
fn extreme_gregorian_print_roundtrip() {
    fn assert_roundtrip(
        time_scale: TimeScale,
        year: i32,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: u8,
        nanos: u32,
    ) {
        let epoch =
            Epoch::from_gregorian(year, month, day, hour, minute, second, nanos, time_scale);
        let expected = if nanos == 0 {
            format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02} {time_scale}")
        } else {
            format!(
                "{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{nanos:09} {time_scale}"
            )
        };

        assert_eq!(format!("{epoch}"), expected);
        assert_eq!(
            epoch.to_gregorian(time_scale),
            (year, month, day, hour, minute, second, nanos)
        );
    }

    for &time_scale in &[TimeScale::TAI, TimeScale::UTC] {
        for &(year, month, day, hour, minute, second, nanos) in &[
            (-200_000, 1, 1, 0, 0, 0, 0),
            (-20_000, 12, 31, 23, 59, 59, 999_999_999),
            (-19_000, 3, 1, 14, 57, 29, 37),
            (-1, 12, 31, 23, 59, 59, 0),
            (0, 1, 1, 0, 0, 0, 0),
            (1, 1, 1, 0, 0, 0, 0),
            (1600, 2, 29, 0, 0, 0, 0),
            (1607, 1, 25, 0, 0, 0, 0),
            (1700, 1, 1, 0, 0, 0, 0),
            (1700, 4, 17, 2, 10, 9, 0),
            (1800, 3, 1, 0, 0, 0, 0),
            (1899, 12, 31, 23, 59, 59, 0),
            (1900, 1, 1, 0, 0, 0, 0),
            (1900, 3, 1, 0, 0, 0, 0),
            (2000, 2, 29, 12, 0, 0, 0),
            (20_000, 2, 9, 14, 57, 29, 37),
            (200_000, 2, 29, 14, 57, 29, 37),
        ] {
            assert_roundtrip(time_scale, year, month, day, hour, minute, second, nanos);
        }
    }
}

#[test]
fn precise_timescale_conversion() {
    // Arbitrary GPST Epoch for forward conversion to UTC
    let t_gpst = Epoch::from_gregorian(2020, 01, 01, 0, 0, 0, 0, TimeScale::GPST);

    // Let's say we know the GPST-UTC polynomials for that day,
    // which means we can precisely convert GPST to UTC or UTC to GPST for that day.
    // This is a simplistic example, where any precise correction will "simply" be
    // a 1 nanosecond offset, regardless of the gap at interpolation time.
    let gpst_utc_polynomials = Polynomial::from_constant_offset_nanoseconds(1.0);

    // This is the reference [Epoch] attached in the publication of these polynomials.
    // You should use polynomials that remain valid and were provided recently (usually one day at most).
    // For example, here the polynomials were published 1 hour ago.
    let gpst_reference = t_gpst - 1.0 * Unit::Hour;

    // Forward conversion (to UTC) GPST - a0 + a1 *dt + a2*dt² = UTC
    let t_utc = t_gpst
        .precise_timescale_conversion(true, gpst_reference, gpst_utc_polynomials, TimeScale::UTC)
        .unwrap();

    // Verify we did transition to UTC
    assert_eq!(t_utc.time_scale, TimeScale::UTC);

    // Verify the resulting [Epoch] is the coarse GPST->UTC transition + correction
    let reversed = t_utc.to_time_scale(TimeScale::GPST) + 1.0 * Unit::Nanosecond;
    assert_eq!(reversed, t_gpst);

    // Apply the backward transition, from t_utc back to t_gpst.
    // The timescale conversion works both ways: (from UTC) GPST = UTC + a0 + a1 *dt + a2*dt²
    let backwards = t_utc
        .precise_timescale_conversion(false, gpst_reference, gpst_utc_polynomials, TimeScale::GPST)
        .unwrap();

    assert_eq!(backwards, t_gpst);

    // It is important to understand that your reference point does not have to be in the past.
    // The only logic that should prevail is to always minimize interpolation gap.
    // In other words, if you can access new interpolation information in advance and it minimizes the interpolation gap,
    // they should replace previous information.
    // Example: +30' in the future now
    let gpst_reference = t_gpst - 30.0 * Unit::Minute;

    // Forward conversion (to UTC) but using polynomials that were released 1 hour after t_gpst
    let t_utc = t_gpst
        .precise_timescale_conversion(true, gpst_reference, gpst_utc_polynomials, TimeScale::UTC)
        .unwrap();

    // Verifications
    assert_eq!(t_utc.time_scale, TimeScale::UTC);

    let reversed = t_utc.to_time_scale(TimeScale::GPST) + 1.0 * Unit::Nanosecond;
    assert_eq!(reversed, t_gpst);
}

#[test]
fn test_tdb_continuity_around_j2000() {
    let j2000_tdb = Epoch::from_tdb_seconds(0.0);
    let small_offset = Unit::Microsecond; // 1 microsecond
    let tolerance = 1.0 * Unit::Nanosecond; // Tolerance for round-trip conversion

    let epoch_before_j2000_tdb = Epoch::from_tdb_seconds(-small_offset.in_seconds());
    let epoch_at_j2000_tdb = j2000_tdb;
    let epoch_after_j2000_tdb = Epoch::from_tdb_seconds(small_offset.in_seconds());

    // Test ordering
    assert!(
        epoch_before_j2000_tdb < epoch_at_j2000_tdb,
        "TDB: before < at J2000 failed"
    );
    assert!(
        epoch_at_j2000_tdb < epoch_after_j2000_tdb,
        "TDB: at < after J2000 failed"
    );

    // Test round-trip conversion (TDB -> TAI -> TDB)
    let round_trip_before = epoch_before_j2000_tdb
        .to_time_scale(TimeScale::TAI)
        .to_time_scale(TimeScale::TDB);
    let round_trip_at = epoch_at_j2000_tdb
        .to_time_scale(TimeScale::TAI)
        .to_time_scale(TimeScale::TDB);
    let round_trip_after = epoch_after_j2000_tdb
        .to_time_scale(TimeScale::TAI)
        .to_time_scale(TimeScale::TDB);

    assert!(
        (epoch_before_j2000_tdb - round_trip_before).abs() < tolerance,
        "TDB round-trip 'before' failed: original: {:?}, round_trip: {:?}, diff: {:?}",
        epoch_before_j2000_tdb,
        round_trip_before,
        epoch_before_j2000_tdb - round_trip_before
    );
    assert!(
        (epoch_at_j2000_tdb - round_trip_at).abs() < tolerance,
        "TDB round-trip 'at' failed: original: {:?}, round_trip: {:?}, diff: {:?}",
        epoch_at_j2000_tdb,
        round_trip_at,
        epoch_at_j2000_tdb - round_trip_at
    );
    assert!(
        (epoch_after_j2000_tdb - round_trip_after).abs() < tolerance,
        "TDB round-trip 'after' failed: original: {:?}, round_trip: {:?}, diff: {:?}",
        epoch_after_j2000_tdb,
        round_trip_after,
        epoch_after_j2000_tdb - round_trip_after
    );
}

#[test]
fn test_et_continuity_around_j2000() {
    let j2000_et = Epoch::from_et_seconds(0.0);
    let small_offset = Unit::Microsecond; // 1 microsecond

    // ET conversion can have larger errors due to Newton-Raphson
    let tolerance = 1.0 * Unit::Nanosecond;

    let epoch_before_j2000_et = Epoch::from_et_seconds(-small_offset.in_seconds());
    let epoch_at_j2000_et = j2000_et;
    let epoch_after_j2000_et = Epoch::from_et_seconds(small_offset.in_seconds());

    // Test ordering
    assert!(
        epoch_before_j2000_et < epoch_at_j2000_et,
        "ET: before < at J2000 failed"
    );
    assert!(
        epoch_at_j2000_et < epoch_after_j2000_et,
        "ET: at < after J2000 failed"
    );

    // Test round-trip conversion (ET -> TAI -> ET)
    let round_trip_before = epoch_before_j2000_et
        .to_time_scale(TimeScale::TAI)
        .to_time_scale(TimeScale::ET);
    let round_trip_at = epoch_at_j2000_et
        .to_time_scale(TimeScale::TAI)
        .to_time_scale(TimeScale::ET);
    let round_trip_after = epoch_after_j2000_et
        .to_time_scale(TimeScale::TAI)
        .to_time_scale(TimeScale::ET);

    assert!(
        (epoch_before_j2000_et - round_trip_before).abs() < tolerance,
        "ET round-trip 'before' failed: original: {:?}, round_trip: {:?}, diff: {:?}",
        epoch_before_j2000_et,
        round_trip_before,
        epoch_before_j2000_et - round_trip_before
    );
    assert!(
        (epoch_at_j2000_et - round_trip_at).abs() < tolerance,
        "ET round-trip 'at' failed: original: {:?}, round_trip: {:?}, diff: {:?}",
        epoch_at_j2000_et,
        round_trip_at,
        epoch_at_j2000_et - round_trip_at
    );
    assert!(
        (epoch_after_j2000_et - round_trip_after).abs() < tolerance,
        "ET round-trip 'after' failed: original: {:?}, round_trip: {:?}, diff: {:?}",
        epoch_after_j2000_et,
        round_trip_after,
        epoch_after_j2000_et - round_trip_after
    );
}

#[test]
#[should_panic]
fn test_regression_gh_440_february_epoch() {
    let _ = Epoch::from_gregorian_tai(2024, 2, 31, 00, 00, 0, 0);
}

#[test]
#[should_panic]
fn test_regression_gh_440_60s_non_leap() {
    let _ = Epoch::from_gregorian_tai(1971, 12, 31, 23, 59, 60, 0);
}

#[test]
fn test_gh_450() {
    use hifitime::TimeScale;
    let e = Epoch::from_gregorian(2024, 1, 1, 0, 1, 9, 183906049, TimeScale::ET);
    assert_eq!(
        format!("{}", e.to_time_scale(TimeScale::UTC)),
        "2023-12-31T23:59:59.999999933 UTC"
    );
}

/// Regression test for TDB reciprocity with a specific duration value.
/// Originally in src/epoch/kani_verif.rs but never ran because that file
/// is gated behind #[cfg(kani)].
#[test]
fn formal_epoch_reciprocity_tdb() {
    use hifitime::prelude::*;

    let duration = Duration::from_parts(19510, 3155759999999997938);

    let ts_offset = TimeScale::TDB.reference_epoch() - TimeScale::TAI.reference_epoch();
    if duration > Duration::MIN + ts_offset && duration < Duration::MAX - ts_offset {
        let time_scale: TimeScale = TimeScale::TDB;
        let epoch: Epoch = Epoch::from_duration(duration, time_scale);
        let out_duration = epoch.to_duration_in_time_scale(time_scale);
        assert_eq!((out_duration - duration).to_seconds(), 0.0);
        let (out_c, out_n) = out_duration.to_parts();
        let (in_c, in_n) = duration.to_parts();
        assert_eq!(out_c, in_c);
        assert_eq!(out_n, in_n);
        let error = (out_n as i64 - in_n as i64) as f64;
        assert!(error.abs() < 500_000.0, "error: {}", error);
    }
}

/// Initialize four arbitrary epochs before leap seconds, at TCG ref epoch, near J2000, and at a modern time,
/// initialized from TAI, TT, and TCG, to exercise all of the code paths relative to TCG in the to_time_scale function.
/// Compare against SOFA.
#[test]
fn sofa_val_tcg() {
    use core::str::FromStr;
    for ts in [TimeScale::TAI, TimeScale::GPST, TimeScale::TCG] {
        for (y, m, d) in [(1970, 4, 27), (1977, 1, 1), (2000, 1, 1), (2024, 2, 29)] {
            let e = Epoch::from_gregorian_at_midnight(y, m, d, ts);

            // Convert to TT for SOFA
            let e_jde_duration = e.to_jde_tt_duration();

            let tt1_days = e_jde_duration.to_unit(Unit::Day).trunc();
            let tt2_subdays = (e_jde_duration - Unit::Day * tt1_days).to_unit(Unit::Day);

            let (tcg1, tcg2) = tttcg(tt1_days, tt2_subdays).unwrap();

            // Rebuild with two operations from SOFA result avoiding loss of precision
            let sofa_e = Epoch::from_jde_in_time_scale(tcg1, TimeScale::TCG) + Unit::Day * tcg2;

            #[cfg(feature = "std")]
            {
                println!("{e}");
            }

            assert!(
                (sofa_e - e).abs() <= Unit::Nanosecond * 1,
                "more than one nanosecond error between SOFA and Hifitime TCG"
            );

            // Reciprocity test
            let rt = e.to_time_scale(TimeScale::TCG).to_time_scale(ts);
            assert!(
                (rt - e).abs() <= Unit::Nanosecond,
                "{ts} {e}: got {rt}, error {}",
                rt - e
            );

            #[cfg(feature = "std")]
            if ts == TimeScale::TCG {
                println!("{e}");
                assert_eq!(Epoch::from_str(&format!("{e}")).unwrap(), e);
            }
        }
    }
}

#[test]
fn sofa_val_tcb() {
    use core::str::FromStr;
    for ts in [TimeScale::TAI, TimeScale::GPST, TimeScale::TCB] {
        for (y, m, d) in [(1970, 4, 27), (1977, 1, 1), (2000, 1, 1), (2024, 2, 29)] {
            let e = Epoch::from_gregorian_at_midnight(y, m, d, ts);

            // Convert to TDB for SOFA
            let e_jde_duration = e.to_jde_tdb_duration();

            let tdb1_days = e_jde_duration.to_unit(Unit::Day).trunc();
            let tdb2_subdays = (e_jde_duration - Unit::Day * tdb1_days).to_unit(Unit::Day);

            let (tcb1, tcb2) = tdbtcb(tdb1_days, tdb2_subdays).unwrap();

            // Rebuild with two operations from SOFA result avoiding loss of precision
            let sofa_e = Epoch::from_jde_in_time_scale(tcb1, TimeScale::TCB) + Unit::Day * tcb2;

            assert!(
                (sofa_e - e).abs() <= Unit::Nanosecond * 1,
                "more than one nanosecond error between SOFA and Hifitime TCB"
            );

            // Reciprocity test
            let rt = e.to_time_scale(TimeScale::TCB).to_time_scale(ts);
            assert!(
                (rt - e).abs() <= Unit::Nanosecond,
                "{ts} {e}: got {rt}, error {}",
                rt - e
            );

            #[cfg(feature = "std")]
            if ts == TimeScale::TCB {
                println!("{e}");
                assert_eq!(Epoch::from_str(&format!("{e}")).unwrap(), e);
            }
        }
    }
}

#[test]
fn from_jde_tdb_j2000_is_zero_duration() {
    let e = Epoch::from_jde_in_time_scale(MJD_J2000 + MJD_OFFSET, TimeScale::TDB);
    assert_eq!(e.duration, Duration::ZERO);
}

#[test]
fn tl_option_iii_matches_tt_mean_model() {
    for (y, m, d) in [(1977, 1, 1), (2000, 1, 1), (2024, 2, 29), (2050, 1, 1)] {
        let tt = Epoch::from_gregorian_at_midnight(y, m, d, TimeScale::TT);
        let tl = tt.to_time_scale(TimeScale::TL);
        let back = tl.to_time_scale(TimeScale::TT);

        assert_eq!(back.time_scale, TimeScale::TT);

        // Pick the existing hifitime near-equality assertion style here.
        assert!(
            (back.duration - tt.duration).abs() <= 1.nanoseconds(),
            "{tt} -> {tl} -> {back}"
        );
    }
}

#[test]
fn tcl_tl_round_trip() {
    use core::str::FromStr;
    for (y, m, d) in [(1977, 1, 1), (2000, 1, 1), (2024, 2, 29), (2050, 1, 1)] {
        let tcl = Epoch::from_gregorian_at_midnight(y, m, d, TimeScale::TCL);
        let tl = tcl.to_time_scale(TimeScale::TL);
        let back = tl.to_time_scale(TimeScale::TCL);

        assert!(
            (back.duration - tcl.duration).abs() <= 1.nanoseconds(),
            "{tcl} -> {tl} -> {back}"
        );

        #[cfg(feature = "std")]
        {
            println!("{tl} <=> {tcl}");
            assert_eq!(Epoch::from_str(&format!("{tl}")).unwrap(), tl);
            assert_eq!(Epoch::from_str(&format!("{tcl}")).unwrap(), tcl);
        }
    }
}

#[test]
fn test_gh_210_irnss_time_scale() {
    use hifitime::{TimeScale, Unit};

    // The IRNSS (NavIC) system time starts on 1999 August 22nd at midnight IRNSST, which is
    // 13 leap seconds ahead of UTC, i.e. 1999-08-21T23:59:47 UTC.
    // cf. ISRO IRNSS SPS ICD v1.1 and RINEX 4.00 section 4.1.6.
    let irnss_epoch = TimeScale::IRNSST.reference_epoch();
    assert_eq!(
        irnss_epoch,
        Epoch::from_gregorian_utc(1999, 8, 21, 23, 59, 47, 0)
    );

    // IRNSS week zero starts at the first GPS week roll-over, i.e. 1024 weeks after the GPS epoch.
    assert_eq!(
        irnss_epoch - TimeScale::GPST.reference_epoch(),
        1024.0 * Unit::Week
    );

    // IRNSST runs 19 seconds behind TAI, like GPS time, and therefore never counts leap seconds.
    assert!(TimeScale::IRNSST.is_gnss());
    assert!(!TimeScale::IRNSST.uses_leap_seconds());
    assert!((irnss_epoch.to_tai_duration().to_seconds() - 3_144_268_819.0).abs() < 1e-9);

    // Conversions must be lossless in both directions.
    let epoch = Epoch::from_gregorian_utc(2026, 11, 6, 12, 34, 56, 789);
    let irnss = epoch.to_time_scale(TimeScale::IRNSST);
    assert_eq!(irnss.time_scale, TimeScale::IRNSST);
    assert_eq!(irnss.to_tai_duration(), epoch.to_tai_duration());
    assert_eq!(irnss.to_irnss_duration(), irnss.duration);
    assert!(
        (irnss.to_irnss_seconds() - (irnss.to_tai_seconds() - 3_144_268_819.0)).abs() < 1e-6,
        "IRNSST must be a constant 19 second offset from TAI"
    );

    // The generic initializers must agree with the reference epoch conversions.
    assert_eq!(
        Epoch::from_duration(Duration::ZERO, TimeScale::IRNSST),
        irnss_epoch
    );

    // The accessors must agree with the duration of the epoch in its own time scale.
    assert!((irnss.to_irnss_days() - irnss.duration.to_unit(Unit::Day)).abs() < 1e-12);
    let nanos = irnss.to_irnss_nanoseconds().unwrap();
    assert_eq!(
        Epoch::from_duration(Duration::from_parts(0, nanos), TimeScale::IRNSST),
        irnss
    );

    // IRNSST and GST share the same reference epoch, so the MJD and JDE initializers
    // must describe the same instant in both time scales.
    assert_eq!(
        Epoch::from_mjd_in_time_scale(60_310.5, TimeScale::IRNSST),
        Epoch::from_mjd_gst(60_310.5)
    );
    assert_eq!(
        Epoch::from_jde_in_time_scale(60_310.5 + 2_400_000.5, TimeScale::IRNSST),
        Epoch::from_jde_gst(60_310.5 + 2_400_000.5)
    );

    // The u8 encoding must round trip, and this time scale never uses leap seconds.
    assert_eq!(u8::from(TimeScale::IRNSST), 13);
    assert_eq!(TimeScale::from(13_u8), TimeScale::IRNSST);
}

#[test]
fn test_time_of_week_before_reference_epoch() {
    // The week counter is unsigned, so these epochs saturate to the reference epoch
    // instead of wrapping around to a week four billion weeks in the future.
    for epoch in [
        Epoch::from_gregorian_tai_at_midnight(1899, 12, 1),
        Epoch::from_gregorian_utc_at_midnight(1979, 12, 1).to_time_scale(TimeScale::GPST),
        Epoch::from_gpst_nanoseconds(0) - 1.nanoseconds(),
    ] {
        assert_eq!(epoch.to_time_of_week(), (0, 0), "{epoch}");
    }
    assert_eq!(Epoch::from_gpst_nanoseconds(0).to_time_of_week(), (0, 0));
    assert_eq!(Epoch::from_gpst_nanoseconds(1).to_time_of_week(), (0, 1));
}

#[test]
fn test_parse_more_than_nine_subsecond_digits() {
    // https://github.com/nyx-space/hifitime/issues/541
    // Epochs have nanosecond resolution: digits after the ninth one are truncated.
    use core::str::FromStr;
    use hifitime::efmt::consts::ISO8601;

    let cases = [
        ("2023-01-01T00:00:00.123456789 UTC", 123_456_789),
        ("2023-01-01T00:00:00.1234567891 UTC", 123_456_789),
        ("2023-01-01T00:00:00.1234567899 UTC", 123_456_789),
        ("2023-01-01T00:00:00.5000000000 UTC", 500_000_000),
        ("2023-01-01T00:00:00.1250000000 UTC", 125_000_000),
        ("2023-01-01T00:00:00.99999999999999999999 UTC", 999_999_999),
        ("2023-01-01T00:00:00.00000000100000000000 UTC", 1),
    ];

    for (s, nanos) in cases {
        let expected = Epoch::from_gregorian_utc(2023, 1, 1, 0, 0, 0, nanos);
        assert_eq!(Epoch::from_str(s).unwrap(), expected, "from_str: {s}");
        assert_eq!(
            Epoch::from_gregorian_str(s).unwrap(),
            expected,
            "from_gregorian_str: {s}"
        );
        assert_eq!(ISO8601.parse(s).unwrap(), expected, "ISO8601.parse: {s}");
    }

    // Without a time scale and with a UTC offset.
    assert_eq!(
        Epoch::from_str("2023-01-01T00:00:00.5000000000").unwrap(),
        Epoch::from_gregorian_utc(2023, 1, 1, 0, 0, 0, 500_000_000)
    );
    assert_eq!(
        Epoch::from_str("2022-12-31T17:00:00.1234567891-07:00").unwrap(),
        Epoch::from_gregorian_utc(2023, 1, 1, 0, 0, 0, 123_456_789)
    );

    // Only ASCII digits may be discarded: a fullwidth digit after the ninth one is still an error.
    assert!(Epoch::from_str("2023-01-01T00:00:00.123456789\u{FF11} UTC").is_err());
    assert!(ISO8601
        .parse("2023-01-01T00:00:00.123456789\u{FF11} UTC")
        .is_err());
}

#[test]
fn regression_test_gh_565_non_finite_epoch() {
    use core::str::FromStr;

    for s in [
        "SEC NaN TAI",
        "SEC inf GPS",
        "SEC -inf UTC",
        "JD NaN TAI",
        "JD inf TDB",
        "MJD NaN GPS",
        "MJD 1e400 UTC",
    ] {
        assert!(
            matches!(
                Epoch::from_str(s),
                Err(HifitimeError::Parse {
                    source: ParsingError::ValueError,
                    ..
                })
            ),
            "{s}"
        );
    }
}

#[test]
fn regression_test_gh_576_numeric_epoch_time_scale_names() {
    use core::str::FromStr;

    for (name, ts) in [
        ("TAI", TimeScale::TAI),
        ("TT", TimeScale::TT),
        ("GPS", TimeScale::GPST),
        ("GPST", TimeScale::GPST),
        ("GAL", TimeScale::GST),
        ("GST", TimeScale::GST),
        ("BDS", TimeScale::BDT),
        ("BDT", TimeScale::BDT),
        ("QZSS", TimeScale::QZSST),
        ("QZSST", TimeScale::QZSST),
        ("IRN", TimeScale::IRNSST),
        ("IRNSS", TimeScale::IRNSST),
        ("IRNSST", TimeScale::IRNSST),
    ] {
        for (s, seconds) in [
            (format!("SEC 1234.5 {name}"), 1234.5),
            (format!("SEC 0{name}"), 0.0),
        ] {
            let epoch = Epoch::from_str(&s).unwrap();
            assert_eq!(epoch.time_scale, ts, "{s}");
            assert_eq!(epoch.duration, seconds.seconds(), "{s}");
        }

        if ts != TimeScale::TT {
            let s = format!("MJD 60310.25 {name}");
            let epoch = Epoch::from_str(&s).unwrap();
            assert_eq!(epoch.time_scale, ts, "{s}");
            assert_eq!(epoch, Epoch::from_mjd_in_time_scale(60310.25, ts), "{s}");
        }
    }
}

/// TT, TCG and TCB all read 1977-01-01T00:00:32.184 at T0 = 1977-01-01T00:00:00 TAI
/// (IAU 1991 Resolution A4, 2000 Resolution B1.9, 2006 Resolution B3).
#[test]
fn regression_test_gh_542_relativistic_calendar_at_t0() {
    use core::str::FromStr;

    let t0_tai = Epoch::from_gregorian_tai_at_midnight(1977, 1, 1);

    for ts in [TimeScale::TT, TimeScale::TCG] {
        let t0 = t0_tai.to_time_scale(ts);
        assert_eq!(
            format!("{t0}"),
            format!("1977-01-01T00:00:32.184000000 {ts}")
        );
        assert_eq!(t0.to_gregorian(ts), (1977, 1, 1, 0, 0, 32, 184_000_000));
        assert_eq!(
            Epoch::from_gregorian(1977, 1, 1, 0, 0, 32, 184_000_000, ts),
            t0,
            "{ts}"
        );
        assert_eq!(
            Epoch::from_str(&format!("1977-01-01T00:00:32.184 {ts}"))
                .unwrap()
                .to_time_scale(TimeScale::TAI),
            t0_tai,
            "{ts}"
        );
        // The modified Julian date initializer uses the same calendar (f64 days, hence 1 ns).
        let mjd = Epoch::from_mjd_in_time_scale(43_144.0, ts) + 32.184 * Unit::Second;
        assert!((mjd - t0).abs() <= Unit::Nanosecond, "{ts}: {mjd}");
    }

    // TCG - TT = LG / (1 - LG) * (TT - T0), with LG = 6.969290134e-10: at J2000 TT, TT - T0 is
    // 725803167.816 s, so TCG - TT = 0.50583328602 s. The rate is applied in f64, hence 1 ns.
    let j2000_tcg =
        Epoch::from_gregorian(2000, 1, 1, 12, 0, 0, 0, TimeScale::TT).to_time_scale(TimeScale::TCG);
    let expected = Epoch::from_gregorian(2000, 1, 1, 12, 0, 0, 505_833_286, TimeScale::TCG);
    assert!(
        (j2000_tcg - expected).abs() <= Unit::Nanosecond,
        "{j2000_tcg} != {expected}"
    );

    // TDB = TCB - LB * (TCB - T0) + TDB0, with TDB0 = -65.5 us: at T0, where TCB reads
    // 1977-01-01T00:00:32.184, TDB reads 1977-01-01T00:00:32.1839345. This holds regardless
    // of the TDB - TT model, unlike the TCB reading at T0 itself.
    let tdb = Epoch::from_gregorian(1977, 1, 1, 0, 0, 32, 183_934_500, TimeScale::TDB);
    assert_eq!(
        format!("{}", tdb.to_time_scale(TimeScale::TCB)),
        "1977-01-01T00:00:32.184000000 TCB"
    );
    assert_eq!(
        Epoch::from_gregorian(1977, 1, 1, 0, 0, 32, 184_000_000, TimeScale::TCB)
            .to_time_scale(TimeScale::TDB),
        tdb
    );
}

#[test]
fn test_time_of_day_in_every_time_scale() {
    for ts in [
        TimeScale::TAI,
        TimeScale::TT,
        TimeScale::ET,
        TimeScale::TDB,
        TimeScale::UTC,
        TimeScale::GPST,
        TimeScale::GST,
        TimeScale::BDT,
        TimeScale::QZSST,
    ] {
        // Before and after the reference epoch of each time scale.
        for year in [1850, 1995, 2022] {
            let epoch = Epoch::from_gregorian(year, 12, 1, 18, 11, 12, 13_014_015, ts);
            assert_eq!(epoch.hours(), 18, "{epoch}");
            assert_eq!(epoch.minutes(), 11, "{epoch}");
            assert_eq!(epoch.seconds(), 12, "{epoch}");
            assert_eq!(epoch.milliseconds(), 13, "{epoch}");
            assert_eq!(epoch.microseconds(), 14, "{epoch}");
            assert_eq!(epoch.nanoseconds(), 15, "{epoch}");
            assert_eq!(
                epoch.time_of_day(),
                18.hours() + 11.minutes() + 12.seconds() + 13_014_015.nanoseconds(),
                "{epoch}"
            );

            assert_eq!(
                epoch.with_hms(1, 2, 3),
                Epoch::from_gregorian(year, 12, 1, 1, 2, 3, 13_014_015, ts)
            );
            assert_eq!(
                epoch.with_hms_strict(1, 2, 3),
                Epoch::from_gregorian(year, 12, 1, 1, 2, 3, 0, ts)
            );
            let other = Epoch::from_gregorian(1960, 3, 4, 5, 6, 7, 8, ts);
            assert_eq!(
                epoch.with_hms_from(other),
                Epoch::from_gregorian(year, 12, 1, 5, 6, 7, 13_014_015, ts)
            );
            assert_eq!(
                epoch.with_hms_strict_from(other),
                Epoch::from_gregorian(year, 12, 1, 5, 6, 7, 0, ts)
            );
            assert_eq!(
                epoch.with_time_from(other),
                Epoch::from_gregorian(year, 12, 1, 5, 6, 7, 8, ts)
            );
        }

        // 01 December 2022 was a Thursday.
        let epoch = Epoch::from_gregorian(2022, 12, 1, 18, 11, 12, 0, ts);
        assert_eq!(
            epoch.next_weekday_at_midnight(Weekday::Monday),
            Epoch::from_gregorian_at_midnight(2022, 12, 5, ts)
        );
        assert_eq!(
            epoch.previous_weekday_at_noon(Weekday::Monday),
            Epoch::from_gregorian_at_noon(2022, 11, 28, ts)
        );
    }
}

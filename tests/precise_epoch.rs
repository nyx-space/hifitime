use hifitime::prelude::*;

#[cfg(feature = "std")]
use core::str::FromStr;

/// Time scales for which the conversion to and from TAI only involves integer offsets (and leap seconds).
const EXACT_TS: [TimeScale; 9] = [
    TimeScale::TAI,
    TimeScale::TT,
    TimeScale::UTC,
    TimeScale::GPST,
    TimeScale::GST,
    TimeScale::BDT,
    TimeScale::QZSST,
    TimeScale::IRNSST,
    TimeScale::ET,
];

/// Time scales whose conversion involves a relativistic rate (applied with 128 bit integer arithmetic).
const RATE_TS: [TimeScale; 3] = [TimeScale::TCG, TimeScale::TCL, TimeScale::TL];

/// Time scales whose inverse conversion relies on the fixed-point iteration of the TDB model.
const TDB_TS: [TimeScale; 2] = [TimeScale::TDB, TimeScale::TCB];

fn zs(value: i128) -> PreciseDuration {
    PreciseDuration::from_total_zeptoseconds(value)
}

fn test_epochs() -> Vec<PreciseEpoch> {
    [
        Epoch::from_gregorian_utc(1972, 1, 1, 0, 0, 0, 0),
        Epoch::from_gregorian_utc(1999, 12, 31, 23, 59, 59, 999_999_999),
        Epoch::from_gregorian_utc(2026, 10, 11, 12, 34, 56, 123_456_789),
        Epoch::from_gregorian_tai(2050, 6, 15, 6, 0, 0, 1),
    ]
    .into_iter()
    .map(|e| PreciseEpoch::from(e) + zs(987_654_321_098))
    .collect()
}

#[test]
fn exact_roundtrips() {
    for p in test_epochs() {
        for ts in EXACT_TS {
            let rt = p.to_time_scale(ts).to_time_scale(TimeScale::TAI);
            assert_eq!(
                (rt - p).total_zeptoseconds(),
                0,
                "{ts} round trip of {p} is not exact"
            );
        }
    }
}

#[test]
fn relativistic_rate_roundtrips() {
    for p in test_epochs() {
        for ts in RATE_TS {
            let err = (p.to_time_scale(ts).to_time_scale(TimeScale::TAI) - p).total_zeptoseconds();
            // Below one femtosecond (1e6 zs): only limited by the binary representation of the rates.
            assert!(err.abs() < 1_000_000, "{ts} round trip error of {err} zs");
        }
        for ts in TDB_TS {
            let err = (p.to_time_scale(ts).to_time_scale(TimeScale::TAI) - p).total_zeptoseconds();
            // Limited by the TDB model inversion, cf. the inner_g iteration in `to_time_scale`.
            assert!(
                err.abs() < 10_000_000_000,
                "{ts} round trip error of {err} zs"
            );
        }
    }
}

#[test]
fn agrees_with_epoch() {
    for p in test_epochs() {
        let e = p.to_epoch();
        for ts in EXACT_TS.iter().chain(RATE_TS.iter()).chain(TDB_TS.iter()) {
            let from_precise = p.to_time_scale(*ts).to_epoch();
            let from_epoch = e.to_time_scale(*ts);
            let delta = (from_precise - from_epoch).abs();
            assert!(
                delta <= 2.nanoseconds(),
                "{ts}: precise {from_precise} vs nanosecond {from_epoch}"
            );
        }
    }
}

#[test]
fn epoch_conversions() {
    let e = Epoch::from_gregorian_utc(2026, 10, 11, 12, 34, 56, 123_456_789);
    let p = PreciseEpoch::from(e);
    assert_eq!(p.time_scale, TimeScale::UTC);
    assert_eq!(p.subnanoseconds(), 0);
    assert_eq!(Epoch::from(p), e);

    let p = p + zs(999_999_999_999);
    assert_eq!(p.subnanoseconds(), 999_999_999_999);
    // Floor vs. rounding to the nanosecond
    assert_eq!(p.to_epoch(), e);
    assert_eq!(p.to_epoch_rounded(), e + 1.nanoseconds());
    // Generic precision change
    let back: PreciseEpoch = p.to_epoch().to_precision();
    assert_eq!(back, PreciseEpoch::from(e));
    assert_eq!(p.to_precision::<PreciseDuration>(), p);
}

#[test]
fn subnanosecond_arithmetic() {
    let p = PreciseEpoch::from_gregorian_tai_at_midnight(2026, 10, 11);
    let q = p + zs(1);
    assert_ne!(p, q);
    assert!(q > p);
    assert_eq!(q - p, zs(1));
    // Mixed precision: a Duration is losslessly promoted
    assert_eq!((q + 1.seconds()) - q, PreciseDuration::from(1.seconds()));
    let mut r = q;
    r -= 1.nanoseconds();
    r += zs(1_000_000_000_000);
    assert_eq!(r, q);
    // Floating point seconds are exact with respect to the binary value of the f64
    let half_as = p + 0.5e-18;
    assert_eq!((half_as - p).total_zeptoseconds(), 500);
}

#[test]
fn equality_across_time_scales() {
    for p in test_epochs() {
        for ts in EXACT_TS {
            let other = p.to_time_scale(ts);
            assert_eq!(p, other, "{ts}");
            assert_eq!(p.cmp(&other), core::cmp::Ordering::Equal);
            // One zeptosecond is enough to break equality
            assert_ne!(p, other + zs(1), "{ts}");
            assert!(p < other + zs(1), "{ts}");
        }
    }
}

#[cfg(feature = "std")]
#[test]
fn hash_consistent_with_eq() {
    use std::collections::HashSet;
    let p = test_epochs()[2];
    let mut set = HashSet::new();
    set.insert(p);
    assert!(set.contains(&p.to_time_scale(TimeScale::GPST)));
    assert!(!set.contains(&(p + zs(1))));
}

#[test]
fn initializers() {
    // Gregorian initializers match the nanosecond ones
    assert_eq!(
        PreciseEpoch::from_gregorian_utc(2026, 10, 11, 12, 34, 56, 789),
        PreciseEpoch::from(Epoch::from_gregorian_utc(2026, 10, 11, 12, 34, 56, 789))
    );
    // Floating point initializers are exact with respect to the f64
    let p = PreciseEpoch::from_tai_seconds(0.1);
    assert_eq!(p.duration.total_zeptoseconds(), 100_000_000_000_000_005_551);
    let p = PreciseEpoch::from_gpst_nanoseconds(1);
    assert_eq!(p.to_gpst_duration(), PreciseDuration::from(1.nanoseconds()));
    assert_eq!(
        PreciseEpoch::from_total_zeptoseconds(42, TimeScale::GST)
            .to_zeptoseconds_in_time_scale(TimeScale::GST),
        42
    );
    // MJD / JDE consistency
    let p = PreciseEpoch::from_mjd_tai(60_000.25);
    assert_eq!(p, PreciseEpoch::from(Epoch::from_mjd_tai(60_000.25)));
    // In every time scale (the Gregorian offset of the time scale is applied), the MJD initializers agree with Epoch.
    // An MJD stored in an f64 has a resolution of ~0.6 µs (one ulp of 6e4 days): PreciseEpoch uses the exact value of
    // that f64, whereas Epoch rounds the intermediate f64 product (a few ns), hence the 1 µs tolerance.
    let mjd = 60_000.123_456_789;
    for ts in [
        TimeScale::TAI,
        TimeScale::UTC,
        TimeScale::GPST,
        TimeScale::GST,
        TimeScale::BDT,
    ] {
        let p = PreciseEpoch::from_mjd_in_time_scale(mjd, ts);
        let e = Epoch::from_mjd_in_time_scale(mjd, ts);
        assert_eq!(p.time_scale, ts);
        assert!(
            (p - e).abs() < PreciseDuration::from(1.microseconds()),
            "{ts}: {p} vs {e}"
        );
        assert_ne!(p.subnanoseconds(), 0, "{ts}");
    }
}

/// Same tests as 1nanosecond epoch, applied to the zeptosecond epoch
#[test]
fn test_precise_to_epoch_formatter() {
    use core::str::FromStr;
    use hifitime::efmt::consts::*;

    let bday = PreciseEpoch::from_gregorian_utc(2000, 2, 29, 14, 57, 29, 37).to_epoch();

    let fmt_iso_ord = Formatter::new(bday, ISO8601_ORDINAL);
    assert_eq!(format!("{fmt_iso_ord}"), "2000-060");

    let fmt_iso_ord = Formatter::new(bday, Format::from_str("%j").unwrap());
    assert_eq!(format!("{fmt_iso_ord}"), "060");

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
fn display_and_parsing() {
    let e = Epoch::from_gregorian_utc(2026, 10, 11, 12, 34, 56, 123_456_789);
    let p = PreciseEpoch::from(e);
    // Without sub-nanoseconds, the display is identical to Epoch
    assert_eq!(format!("{p}"), format!("{e}"));
    assert_eq!(format!("{p:?}"), format!("{e:?}"));

    let p = p + zs(987_654_321_000);
    assert_eq!(format!("{p}"), "2026-10-11T12:34:56.123456789987654321 UTC");
    assert_eq!(
        p.to_gregorian_str(TimeScale::UTC),
        "2026-10-11T12:34:56.123456789987654321 UTC"
    );
    assert_eq!(PreciseEpoch::from_str(&format!("{p}")).unwrap(), p);
    assert_eq!(
        PreciseEpoch::from_gregorian_str("2026-10-11T12:34:56.123456789987654321 UTC").unwrap(),
        p
    );
    // Up to 21 digits
    let q = PreciseEpoch::from_str("2026-10-11T12:34:56.000000000000000000001 TAI").unwrap();
    assert_eq!(q.subnanoseconds(), 1);
    assert!(PreciseEpoch::from_str("2026-10-11T12:34:56.0000000000000000000001 TAI").is_err());
    // Time zone offsets still work
    assert_eq!(
        PreciseEpoch::from_str("2026-10-11T14:34:56.123456789987654321+02:00").unwrap(),
        p
    );
    // The Epoch parser truncates the digits beyond the nanosecond (#541), which is the same as flooring the PreciseEpoch
    assert_eq!(
        Epoch::from_str("2026-10-11T12:34:56.123456789987654321 UTC").unwrap(),
        p.to_epoch()
    );
}

#[cfg(feature = "serde")]
#[test]
fn serde_roundtrip() {
    let p = test_epochs()[2];
    let s = serde_json::to_string(&p).unwrap();
    let back: PreciseEpoch = serde_json::from_str(&s).unwrap();
    assert_eq!(back, p);
}

#[test]
fn rounding_and_with_funcs() {
    let p = PreciseEpoch::from_gregorian_tai_hms(2022, 5, 20, 17, 57, 43) + zs(7);
    assert_eq!(
        p.floor(PreciseDuration::from(1.hours())),
        PreciseEpoch::from_gregorian_tai_hms(2022, 5, 20, 17, 0, 0)
    );
    assert_eq!(
        p.ceil(PreciseDuration::from(1.hours())),
        PreciseEpoch::from_gregorian_tai_hms(2022, 5, 20, 18, 0, 0)
    );
    // with_hms keeps the sub-second part, including the zeptoseconds
    assert_eq!(p.with_hms(1, 2, 3).subnanoseconds(), 7);
    assert_eq!(p.with_hms_strict(1, 2, 3).subnanoseconds(), 0);
    assert_eq!(p.hours(), 17);
    assert_eq!(p.weekday(), Weekday::Friday);
}

#[test]
fn reference_epochs_keep_the_precision() {
    // The time scale reference epochs are nanosecond Epochs: applying them to a PreciseEpoch keeps its zeptoseconds.
    let p = PreciseEpoch::from_gregorian_utc(2026, 12, 2, 10, 0, 0, 1) + zs(123_456_789_012);
    for ts in [
        TimeScale::GPST,
        TimeScale::GST,
        TimeScale::BDT,
        TimeScale::QZSST,
        TimeScale::IRNSST,
    ] {
        let reference = ts.reference_epoch_tai();
        // PreciseEpoch - Epoch is a PreciseDuration (computed in the time scale of the left hand side, hence TAI here)
        let expected: PreciseDuration = p.to_time_scale(TimeScale::TAI) - reference;
        let duration = match ts {
            TimeScale::GPST => p.to_gpst_duration(),
            TimeScale::GST => p.to_gst_duration(),
            TimeScale::BDT => p.to_bdt_duration(),
            TimeScale::QZSST => p.to_qzsst_duration(),
            _ => p.to_irnss_duration(),
        };
        assert_eq!(duration, expected, "{ts}");
        assert_eq!(duration.subnanoseconds(), expected.subnanoseconds(), "{ts}");
        assert_eq!(
            p.to_time_scale(ts).subnanoseconds(),
            p.subnanoseconds(),
            "{ts}"
        );
        // And back: Epoch + PreciseDuration is a PreciseEpoch
        let back: PreciseEpoch = reference + duration;
        assert_eq!(back, p, "{ts}");
    }
}

#[test]
fn mixed_precision_arithmetic() {
    let d = 1.seconds();
    let p = PreciseDuration::from(d) + zs(1);
    // Duration op PreciseDuration -> PreciseDuration
    let sum: PreciseDuration = d + p;
    assert_eq!(sum.total_zeptoseconds(), 2_000_000_000_000_000_000_001);
    let diff: PreciseDuration = d - p;
    assert_eq!(diff, zs(-1));
    // PreciseDuration op Duration -> PreciseDuration
    assert_eq!(p - d, zs(1));
    assert!(d < p && p > d && d != p);
    assert_eq!(d, PreciseDuration::from(d));

    let e = Epoch::from_gregorian_tai_at_midnight(2026, 12, 2);
    let pe = PreciseEpoch::from(e) + zs(1);
    assert_eq!(pe - e, zs(1));
    assert_eq!(e - pe, zs(-1));
    assert!(e < pe && pe > e && e != pe);
    assert_eq!(PreciseEpoch::from(e), e);
    assert_eq!(e.to_time_scale(TimeScale::GPST), PreciseEpoch::from(e));
    let shifted: PreciseEpoch = e + zs(5);
    assert_eq!(shifted.subnanoseconds(), 5);
}

#[test]
fn time_of_week_and_weekday() {
    let gpst = PreciseEpoch::from_gregorian(2026, 12, 2, 12, 0, 0, 7, TimeScale::GPST) + zs(999);
    let e = gpst.to_epoch();
    assert_eq!(gpst.to_time_of_week(), e.to_time_of_week());
    assert_eq!(gpst.weekday(), e.weekday());
    assert_eq!(
        gpst.duration.total_nanoseconds(),
        e.duration.total_nanoseconds()
    );
    assert_eq!(
        gpst.duration.whole_days(),
        (e.duration.total_nanoseconds() / 86_400_000_000_000) as i64
    );
    // Before the reference epoch, the time of week saturates
    let before = PreciseEpoch::from_total_zeptoseconds(-1, TimeScale::GPST);
    assert_eq!(before.to_time_of_week(), (0, 0));
    assert_eq!(before.duration.total_nanoseconds(), -1);
    assert_eq!(before.duration.whole_days(), -1);
}

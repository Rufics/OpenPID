//! The pack of a round: reproducible, readable, and true to its manifest.
#![allow(clippy::unwrap_used, reason = "tests may panic on unexpected data")]

use openpid_core::{Axis, BatteryField, ChannelId, GyroStage, LogFormat, OpenOptions};
use openpid_fmt_blackbox::BlackboxFormat;
use openpid_probe::pack::{self, ChannelTruth, PackError, Spectrum};
use openpid_probe::{Pack, Plant, catalogue};
use std::sync::OnceLock;

/// Round 1, built once for every test.
fn round_1() -> &'static Pack {
    static PACK: OnceLock<Pack> = OnceLock::new();
    PACK.get_or_init(|| pack::build(1, "test").unwrap())
}

fn temp(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("openpid-probe-{}-{name}", std::process::id()))
}

#[test]
fn the_same_round_is_the_same_bytes() {
    let again = pack::build(1, "test").unwrap();
    let (a, b) = (round_1().files(), again.files());
    assert_eq!(a.len(), b.len());
    for ((name_a, bytes_a), (name_b, bytes_b)) in a.iter().zip(&b) {
        assert_eq!(name_a, name_b);
        assert!(bytes_a == bytes_b, "{name_a} differs between two builds");
    }
}

#[test]
fn every_log_reads_back_as_the_rounded_flight() {
    let pack = round_1();
    let probes = catalogue::round(1).unwrap();
    assert_eq!(pack.logs.len(), probes.len());
    for (probe, (name, bytes)) in probes.iter().zip(&pack.logs) {
        assert_eq!(name, &format!("{}.bbl", probe.id));
        let log = BlackboxFormat::new()
            .open(bytes, &OpenOptions::default())
            .unwrap();
        let session = &log.sessions[0];
        assert_eq!(session.len(), probe.flight.len(), "{name}");
        assert_eq!(session.diagnostics.corrupt_frames, 0, "{name}");
        assert_eq!(session.settings.craft_name.as_deref(), Some(probe.id));
        assert_eq!(session.settings.loop_rates.log_hz, Some(probe.flight.fs));
        // armed half a minute after power-up
        assert_eq!(session.timebase.time_us[0], 30_000_000, "{name}");
        for axis in Axis::ALL {
            let exact = probe.flight.samples(axis);
            for (stage, want) in [
                (GyroStage::Raw, &exact.unfiltered),
                (GyroStage::Filtered, &exact.filtered),
            ] {
                let id = ChannelId::Gyro { axis, stage };
                let got = session.channel(&id).unwrap().data.values();
                let equal = got.iter().zip(want).all(|(g, w)| *g == w.round_ties_even());
                assert!(equal, "{name} {id:?}: not the rounded samples");
            }
            let setpoint = session.channel(&ChannelId::Setpoint { axis }).unwrap();
            assert!(setpoint.data.values().iter().all(|v| *v == 0.0), "{name}");
        }
        let throttle = session.channel(&ChannelId::Throttle).unwrap();
        assert!(throttle.data.values().iter().all(|v| *v == 50.0), "{name}");
    }
}

fn channels(pack: &Pack) -> impl Iterator<Item = (String, f64, &ChannelTruth)> {
    pack.manifest.probes.iter().flat_map(|p| {
        p.axes.iter().flat_map(move |a| {
            [("unfiltered", &a.unfiltered), ("filtered", &a.filtered)]
                .map(|(name, c)| (format!("{} {} {name}", p.id, a.axis), p.fs, c))
        })
    })
}

#[test]
fn the_manifest_is_true_of_the_logs() {
    let pack = round_1();
    let m = &pack.manifest;
    assert_eq!((m.format, m.round, m.built_from.as_str()), (1, 1, "test"));
    let mut tones = 0;
    for (name, fs, truth) in channels(pack) {
        // a log keeps whole deg/s
        assert!(truth.rounding <= 0.5, "{name}: {}", truth.rounding);
        assert!(truth.rounding > 0.4, "{name}: nothing was rounded?");
        for tone in &truth.tones {
            tones += 1;
            // measured in the written log, a second way: the projection
            // on the tone's frequency
            // (the noise of the channel limits how well: its RMS · sqrt(2 / N))
            assert!(
                (tone.logged_amplitude - tone.amplitude).abs() < 0.06 + 0.03 * truth.noise_rms,
                "{name}: {} Hz asked {} logged {}",
                tone.hz,
                tone.amplitude,
                tone.logged_amplitude
            );
            assert!((tone.amplitude_db - 20.0 * tone.amplitude.log10()).abs() < 1e-6);
            assert!((tone.power_db - (tone.amplitude_db - 3.010_300)).abs() < 1e-5);
        }
        // the density of white noise: its power over 0 … fs/2
        assert!(
            (truth.noise_density - truth.noise_rms.powi(2) / (fs / 2.0)).abs() < 1e-6,
            "{name}"
        );
        // noise alone: the logged RMS is the noise plus the rounding (1/12)
        for band in &truth.bands {
            // measured in the written log, a second way: the power of its
            // spectrum between the edges
            assert!(
                (band.logged_rms / band.rms - 1.0).abs() < 0.01,
                "{name}: band {} … {} Hz asked {} logged {}",
                band.from_hz,
                band.to_hz,
                band.rms,
                band.logged_rms
            );
            let density = band.rms.powi(2) / (band.to_hz - band.from_hz);
            assert!((band.density - density).abs() < 1e-5, "{name}");
            assert!(
                (band.density_db - 10.0 * density.log10()).abs() < 1e-5,
                "{name}"
            );
        }
        if truth.tones.is_empty() && truth.bands.is_empty() && truth.logged_mean.abs() < 1.0 {
            let want = (truth.noise_rms.powi(2) + 1.0 / 12.0).sqrt();
            assert!(
                (truth.logged_rms / want - 1.0).abs() < 0.01,
                "{name}: logged {} for {want}",
                truth.logged_rms
            );
        }
    }
    assert!(tones >= 40, "only {tones} tones checked");

    let probe = |id: &str| m.probes.iter().find(|p| p.id == id).unwrap();
    // the offset and the drift are in the logged samples
    let low = probe("s7-low-2k");
    assert!((low.axes[0].unfiltered.logged_mean - 30.0).abs() < 0.01);
    // -50 … 50 deg/s of drift under a tone of 10 deg/s
    assert_eq!(low.axes[1].unfiltered.logged_range, (-61.0, 61.0));
    // the two channels of the last probe carry different tones
    let channels = probe("s8-channels-2k");
    assert_eq!(channels.axes[0].unfiltered.tones[0].hz, 100.0);
    assert_eq!(channels.axes[0].filtered.tones[0].hz, 248.0);
    assert_eq!(channels.axes[2].filtered.tones[0].amplitude, 10.0);
    // the bands of the last probe: one density, three widths
    let bands = &probe("s9-bands-2k").axes[1].unfiltered.bands;
    assert_eq!(bands.len(), 3);
    assert!(
        bands
            .iter()
            .all(|b| b.density == 1.0 && b.density_db == 0.0)
    );
    assert_eq!(
        bands
            .iter()
            .map(|b| b.to_hz - b.from_hz)
            .collect::<Vec<_>>(),
        [4.0, 20.0, 80.0]
    );
    // a burst is described by its span
    let burst = &probe("s6-averaging-2k").axes[2].unfiltered.tones[0];
    assert_eq!(burst.span_s, (10.0, 11.0));
    // the file is identified
    let first = &m.probes[0];
    assert_eq!(first.bytes, pack.logs[0].1.len());
    assert_eq!(first.fnv1a64.len(), 16);
    assert_eq!(
        (first.samples, first.fs, first.duration_s),
        (60_000, 2000.0, 30.0)
    );
    assert_eq!(first.flight, catalogue::round(1).unwrap()[0].flight);
}

fn spectrum<'a>(
    pack: &'a Pack,
    id: &str,
    axis: usize,
    channel: &str,
    segment_s: f64,
) -> &'a Spectrum {
    let probe = pack.ours.probes.iter().find(|p| p.id == id).unwrap();
    probe.axes[axis]
        .spectra
        .iter()
        .find(|s| s.channel == channel && s.segment_s == segment_s)
        .unwrap()
}

fn level_at(s: &Spectrum, hz: f64) -> f64 {
    let i = s.freq.iter().position(|f| (*f - hz).abs() < 1e-9).unwrap();
    s.power_db[i]
}

fn median(s: &Spectrum) -> f64 {
    let mut v = s.power_db.clone();
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

/// What `OpenPID` computes for the probes against what is true of them:
/// the first calibration of our own spectrum.
#[test]
fn our_spectrum_is_a_power_density() {
    let pack = round_1();
    assert_eq!(pack.ours.probes[0].epoch_s, (1.0, 29.0));
    // a tone of amplitude A through a Hann window reads A² / 2 over the
    // noise bandwidth of the window, 1.5 bins
    let tone =
        |amplitude: f64, bin_hz: f64| 10.0 * (amplitude * amplitude / 2.0 / (1.5 * bin_hz)).log10();
    for (id, fs) in [
        ("s1-levels-2k", 2000.0f64),
        ("s2-levels-1k", 1000.0),
        ("s3-levels-4k", 4000.0),
    ] {
        let roll = spectrum(pack, id, 0, "gyro", 0.25);
        assert_eq!((roll.bin_hz, roll.segments), (4.0, 223), "{id}");
        assert_eq!(roll.freq.len(), (fs / 8.0) as usize + 1, "{id}");
        assert!(
            (level_at(roll, 100.0) - tone(3.0, 4.0)).abs() < 0.03,
            "{id}"
        );
        // ten times the amplitude is 20 dB
        let pitch = spectrum(pack, id, 1, "gyro", 0.25);
        assert!(
            (level_at(pitch, 100.0) - level_at(roll, 100.0) - 20.0).abs() < 0.03,
            "{id}"
        );
        // the level does not depend on the frequency or on the log rate
        let yaw = spectrum(pack, id, 2, "gyro", 0.25);
        for hz in [48.0, 200.0, 400.0] {
            assert!(
                (level_at(yaw, hz) - tone(10.0, 4.0)).abs() < 0.03,
                "{id} {hz}"
            );
        }
        // one-second segments: bins of 1 Hz up to 100 Hz, the tone 6 dB higher
        let low = spectrum(pack, id, 0, "gyro", 1.0);
        assert_eq!((low.bin_hz, low.freq.len()), (1.0, 101), "{id}");
        assert!((level_at(low, 100.0) - tone(3.0, 1.0)).abs() < 0.03, "{id}");
        // the floor is the dither plus the rounding of the log, as a density
        let floor = 10.0 * ((0.25 + 1.0 / 12.0) / (fs / 2.0)).log10();
        assert!(
            (median(roll) - floor).abs() < 0.3,
            "{id}: {} vs {floor}",
            median(roll)
        );
    }
    // white noise of 10 and of 3 deg/s RMS over 0 … 1000 Hz
    for (axis, rms) in [(0, 10.0f64), (2, 3.0)] {
        let s = spectrum(pack, "s5-noise-2k", axis, "gyro", 0.25);
        let density = 10.0 * ((rms * rms + 1.0 / 12.0) / 1000.0).log10();
        assert!(
            (median(s) - density).abs() < 0.15,
            "{rms}: {} vs {density}",
            median(s)
        );
    }
    // a band of density 1 is a plateau at 0 dB, whatever its width; one of
    // density 0.1 at -10 dB; between two bands only the floor is left
    let plateau = spectrum(pack, "s9-bands-2k", 0, "gyro", 0.25);
    for hz in [120.0, 148.0, 180.0] {
        let level = level_at(plateau, hz);
        assert!(level.abs() < 0.4, "{hz}: {level}");
    }
    assert!(level_at(plateau, 300.0) < -30.0);
    let widths = spectrum(pack, "s9-bands-2k", 1, "gyro", 0.25);
    for hz in [208.0, 212.0, 420.0, 440.0, 460.0] {
        let level = level_at(widths, hz);
        assert!(level.abs() < 0.4, "{hz}: {level}");
    }
    // 4 Hz of band are one bin wide: it reads 3 dB low
    let narrow = level_at(widths, 100.0);
    assert!((narrow + 3.0).abs() < 0.6, "{narrow}");
    let gap = spectrum(pack, "s9-bands-2k", 2, "gyro", 0.25);
    for hz in [60.0, 100.0, 300.0, 600.0] {
        let level = level_at(gap, hz);
        assert!((level + 10.0).abs() < 0.4, "{hz}: {level}");
    }
    assert!(level_at(gap, 176.0) < -30.0);
    // a tone in half of the analysed span is 3 dB down: powers are averaged
    let whole = level_at(spectrum(pack, "s6-averaging-2k", 1, "gyro", 0.25), 100.0);
    let half = level_at(spectrum(pack, "s6-averaging-2k", 0, "gyro", 0.25), 100.0);
    assert!((whole - half - 3.01).abs() < 0.1, "{}", whole - half);
    let second = level_at(spectrum(pack, "s6-averaging-2k", 2, "gyro", 0.25), 100.0);
    assert!((whole - second - 14.47).abs() < 0.3, "{}", whole - second);
    // the mean is removed: no line at 0 Hz from a constant 30 deg/s
    let offset = spectrum(pack, "s7-low-2k", 0, "gyro", 1.0);
    assert!(level_at(offset, 0.0) < level_at(offset, 20.0) - 30.0);
    // 60 and 61 Hz are two peaks with one-second segments
    let pair = spectrum(pack, "s7-low-2k", 2, "gyro", 1.0);
    assert!((level_at(pair, 60.0) - level_at(pair, 61.0)).abs() < 0.2);
    assert!((level_at(pair, 5.0) - tone(10.0, 1.0)).abs() < 0.05);
    // 100 and 104 Hz are neighbouring 4 Hz bins: no dip between them
    let close = spectrum(pack, "s4-resolution-2k", 0, "gyro", 0.25);
    assert!((level_at(close, 100.0) - level_at(close, 104.0)).abs() < 0.5);
    // off the grid a tone reads lower: 302.3 Hz between the bins 300 and 304
    let grid = spectrum(pack, "s4-resolution-2k", 2, "gyro", 0.25);
    let on = level_at(grid, 100.0);
    let off = level_at(grid, 304.0).max(level_at(grid, 300.0));
    assert!(on - off > 1.0 && on - off < 1.6, "{}", on - off);
    // the two channels: 100 Hz before the filters, 248 Hz after
    let before = spectrum(pack, "s8-channels-2k", 0, "gyro_unfiltered", 0.25);
    let after = spectrum(pack, "s8-channels-2k", 0, "gyro", 0.25);
    assert!(level_at(before, 100.0) > level_at(before, 248.0) + 40.0);
    assert!(level_at(after, 248.0) > level_at(after, 100.0) + 40.0);
    let (b, a) = (
        spectrum(pack, "s8-channels-2k", 2, "gyro_unfiltered", 0.25),
        spectrum(pack, "s8-channels-2k", 2, "gyro", 0.25),
    );
    assert!((level_at(b, 100.0) - level_at(a, 100.0) - 6.02).abs() < 0.02);
}

#[test]
fn a_pack_is_written_as_files() {
    let dir = temp("pack");
    round_1().write_to(&dir).unwrap();
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    assert_eq!(
        names,
        [
            "README.txt",
            "capture.ps1",
            "manifest.json",
            "ours.json",
            "run.cmd",
            "s1-levels-2k.bbl",
            "s2-levels-1k.bbl",
            "s3-levels-4k.bbl",
            "s4-resolution-2k.bbl",
            "s5-noise-2k.bbl",
            "s6-averaging-2k.bbl",
            "s7-low-2k.bbl",
            "s8-channels-2k.bbl",
            "s9-bands-2k.bbl",
            "steps.json",
        ]
    );
    let manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(manifest["probes"][3]["id"], "s4-resolution-2k");
    assert_eq!(manifest["probes"][3]["axes"][1]["axis"], "pitch");
    assert_eq!(
        manifest["probes"][0]["flight"]["roll"]["waves"][0]["kind"],
        "tone"
    );
    let ours: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir.join("ours.json")).unwrap()).unwrap();
    assert_eq!(
        ours["probes"][0]["axes"][0]["spectra"][0]["channel"],
        "gyro"
    );
    let steps: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir.join("steps.json")).unwrap()).unwrap();
    assert_eq!(steps["steps"][1]["paths"][0], "s1-levels-2k.bbl");
    let note = std::fs::read_to_string(dir.join("README.txt")).unwrap();
    assert!(note.contains("saves 47 pictures"), "{note}");
    assert_eq!(
        std::fs::read(dir.join("s1-levels-2k.bbl")).unwrap(),
        round_1().logs[0].1
    );
    std::fs::remove_dir_all(&dir).unwrap();

    // a path that cannot be a directory
    let file = temp("file");
    std::fs::write(&file, b"x").unwrap();
    let error = round_1().write_to(&file.join("sub")).unwrap_err();
    assert!(matches!(error, PackError::Io { .. }), "{error}");
    assert!(error.to_string().starts_with("cannot write "));
    std::fs::remove_file(&file).unwrap();
}

#[test]
fn an_unknown_round_is_refused() {
    let error = pack::build(99, "x").unwrap_err();
    assert!(matches!(error, PackError::UnknownRound(99)));
    assert_eq!(
        error.to_string(),
        format!(
            "there is no round 99; the rounds are {:?}",
            catalogue::ROUNDS
        )
    );
    assert_eq!(
        catalogue::ROUNDS,
        [
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20
        ]
    );
}

#[test]
fn the_command_line() {
    let run = |args: &[&str]| {
        let args: Vec<String> = args.iter().map(ToString::to_string).collect();
        let mut out = Vec::new();
        let result = openpid_probe::cli::run(&args, &mut out);
        (result, String::from_utf8(out).unwrap())
    };
    let (result, out) = run(&["list"]);
    assert!(result.is_ok());
    assert!(out.starts_with("round 1: 9 logs\n  s1-levels-2k.bbl  2000 Hz, 30 s  Tones of known"));
    assert!(out.contains("      pitch the same tone ten times larger"));

    let dir = temp("cli");
    let (result, out) = run(&[
        "pack",
        "1",
        "--out",
        dir.to_str().unwrap(),
        "--built-from",
        "abc",
    ]);
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(out.lines().count(), 15);
    assert!(out.contains("manifest.json"));
    let manifest = std::fs::read_to_string(dir.join("manifest.json")).unwrap();
    assert!(manifest.contains("\"built_from\": \"abc\""));
    std::fs::remove_dir_all(&dir).unwrap();

    let (result, out) = run(&["--help"]);
    assert!(result.is_ok() && out.contains("USAGE:"));
    for (args, message) in [
        (&[][..], "USAGE:"),
        (&["fly"][..], "unknown command fly"),
        (&["pack"][..], "pack needs a round"),
        (&["pack", "1"][..], "pack needs --out <dir>"),
        (
            &["pack", "one", "--out", "x"][..],
            "the round must be a number, not one",
        ),
        (&["pack", "99", "--out", "x"][..], "there is no round 99"),
        (&["pack", "1", "--out"][..], "--out needs a directory"),
        (
            &["pack", "1", "--built-from"][..],
            "--built-from needs a commit",
        ),
        (&["pack", "1", "--fast"][..], "unknown option --fast"),
    ] {
        let (result, _) = run(args);
        let error = result.unwrap_err();
        assert!(error.contains(message), "{args:?}: {error}");
    }
}

/// Round 2, built once for every test.
fn round_2() -> &'static Pack {
    static PACK: OnceLock<Pack> = OnceLock::new();
    PACK.get_or_init(|| pack::build(2, "test").unwrap())
}

#[test]
fn round_2_carries_the_model_s_predictions() {
    let pack = round_2();
    let names: Vec<String> = pack.files().into_iter().map(|(name, _)| name).collect();
    assert_eq!(
        names,
        [
            "c1-mixed-2k.bbl",
            "c2-mixed-1k.bbl",
            "c3-mixed-4k.bbl",
            "c4-short-2k.bbl",
            "c5-long-2k.bbl",
            "c6-short-8k.bbl",
            "manifest.json",
            "ours.json",
            "predictions.json",
            "steps.json",
            "capture.ps1",
            "run.cmd",
            "README.txt",
        ]
    );
    // round 1 was run without predictions and stays as it was
    assert!(round_1().predictions.is_none());
    assert!(
        round_1()
            .files()
            .iter()
            .all(|(n, _)| n != "predictions.json")
    );

    let predictions = pack.predictions.as_ref().unwrap();
    assert_eq!(predictions.round, 2);
    assert_eq!(predictions.assumes.len(), 3);
    let spans: Vec<(&str, usize, usize)> = predictions
        .probes
        .iter()
        .map(|p| (p.id, p.first_sample, p.samples))
        .collect();
    assert_eq!(
        spans,
        [
            ("c1-mixed-2k", 2002, 55_999),
            ("c2-mixed-1k", 1002, 27_999),
            ("c3-mixed-4k", 4002, 111_999),
            ("c4-short-2k", 2002, 19_999),
            ("c5-long-2k", 2002, 89_999),
            ("c6-short-8k", 8002, 79_999),
        ]
    );
    let c1 = &predictions.probes[0];
    let windows: Vec<usize> = c1.levels.iter().map(|l| l.window).collect();
    assert_eq!(windows, [5, 35, 121, 285, 555]);
    let short: Vec<usize> = predictions.probes[3]
        .levels
        .iter()
        .map(|l| l.window)
        .collect();
    assert_eq!(short, [5, 33, 109, 257, 501]);
    let medium = &c1.levels[2];
    assert_eq!(medium.smoothing, "medium");
    let level = |axis: usize, hz: f64| {
        medium.axes[axis]
            .points
            .iter()
            .find(|p| (p.hz - hz).abs() < 0.02)
            .unwrap()
            .db
    };
    // yaw: white noise of 4 deg/s RMS has a density of 16 / 1000 (deg/s)²/Hz
    // (the rounding of the log adds 1/12 to the 16) and reads 6.8 dB lower
    let density = 10.0 * ((16.0 + 1.0 / 12.0) / 1000.0f64).log10();
    for hz in [200.0, 400.0] {
        let got = level(2, hz);
        assert!((got - (density - 6.77)).abs() < 0.6, "{hz} Hz: {got}");
    }
    // ... and the offset of 20 deg/s lifts the curve at 0 Hz
    let rise = level(2, 0.0) - level(2, 200.0);
    assert!(rise > 1.0 && rise < 12.0, "{rise}");
    // pitch: the band of density 0.3 stands some 30 dB over the floor
    assert!(level(1, 40.0) > level(1, 200.0) + 25.0);
    // roll: the tone of 32 deg/s is a bump of a few decibels at "medium"
    let bump = level(0, 110.0) - level(0, 200.0);
    assert!(bump > 3.0 && bump < 9.0, "{bump}");
    // every frequency of the list is below half of the lowest log rate
    for probe in &predictions.probes {
        for level in &probe.levels {
            for axis in &level.axes {
                assert!(axis.points.len() >= 17, "{} {}", probe.id, level.smoothing);
                assert!(axis.points.iter().all(|p| p.db.is_finite()));
            }
        }
    }
}

#[test]
fn round_5_carries_the_step_model_s_predictions() {
    let pack = pack::build(5, "test").unwrap();
    let names: Vec<String> = pack.files().into_iter().map(|(name, _)| name).collect();
    assert_eq!(
        names,
        [
            "u1-plants-2k.bbl",
            "u2-rates-1k.bbl",
            "u3-rates-4k.bbl",
            "u4-slow-2k.bbl",
            "u5-stick-2k.bbl",
            "u6-short-2k.bbl",
            "u7-mid-2k.bbl",
            "manifest.json",
            "ours.json",
            "predictions.json",
            "steps.json",
            "capture.ps1",
            "run.cmd",
            "README.txt",
        ]
    );
    let predictions = pack.predictions.as_ref().unwrap();
    assert_eq!((predictions.round, predictions.assumes.len()), (5, 3));
    // a step-response round predicts that window and nothing of the spectrum
    assert!(predictions.probes.is_empty());
    let text = String::from_utf8(pack.files()[9].1.clone()).unwrap();
    assert!(text.contains("\"step\"") && !text.contains("\"probes\""));
    let grids: Vec<(&str, usize, usize)> = predictions
        .step
        .iter()
        .map(|p| (p.id, p.first_sample, p.windows_in_log))
        .collect();
    assert_eq!(
        grids,
        [
            ("u1-plants-2k", 2002, 439),
            ("u2-rates-1k", 1002, 519),
            ("u3-rates-4k", 4002, 519),
            ("u4-slow-2k", 2002, 519),
            ("u5-stick-2k", 2002, 519),
            ("u6-short-2k", 2002, 159),
            ("u7-mid-2k", 2002, 279),
        ]
    );
    let probe = |id: &str| predictions.step.iter().find(|p| p.id == id).unwrap();
    // the smoothing levels where the script captures them, "off" elsewhere
    for p in &predictions.step {
        let levels = if p.id.contains("rates") { 4 } else { 1 };
        assert_eq!(p.axes.len(), 3);
        assert!(p.axes.iter().all(|a| a.levels.len() == levels), "{}", p.id);
        assert!(p.axes.iter().all(|a| a.levels[0].smoothing == "off"));
    }

    // the three plants: the truth to a few thousandths
    let plants = probe("u1-plants-2k");
    let off = |axis: usize| &plants.axes[axis].levels[0];
    assert!((off(0).peak.unwrap() - 1.0).abs() < 0.005);
    assert_eq!(off(0).latency_ms, Some(9.5));
    assert_eq!(plants.axes[0].sp_gyro_ms, Some(10.0));
    assert!((off(2).peak.unwrap() - 1.2538).abs() < 0.005);
    assert_eq!(off(2).curve.len(), pack::PREDICTED_MS.len());
    assert!(off(2).curve[0].value.abs() < 0.01 && off(2).curve[0].ms == 0.0);

    // the stick always 19, 21 and 20 deg/s from its centre: none, all, all
    let stick = probe("u5-stick-2k");
    let windows: Vec<usize> = stick.axes.iter().map(|a| a.levels[0].windows).collect();
    assert_eq!(windows[0], 0);
    assert!(windows[1] > 500 && windows[2] > 500, "{windows:?}");
    let none = &stick.axes[0].levels[0];
    assert!(none.peak.is_none() && none.curve.is_empty() && none.latency_ms.is_none());

    // the creeping plant has no peak before its end: the peak is what the
    // curve has reached just before 150 ms, 1 - exp(-1.445) in truth
    let slow = &probe("u4-slow-2k").axes[0].levels[0];
    let (peak, curve) = (slow.peak.unwrap(), &slow.curve);
    let at = |ms: f64| curve.iter().find(|p| p.ms == ms).unwrap().value;
    assert!((peak - 0.764).abs() < 0.03, "{peak}");
    assert!(peak <= at(150.0) && peak > at(100.0), "{peak}");
    assert!(peak + 0.15 < at(500.0), "{peak}");
    // ... and a plant that overshoots late is still rising there: 2.5 Hz
    // tops at 236 ms
    let late = &probe("u4-slow-2k").axes[1].levels[0];
    let top = late.curve.iter().map(|p| p.value).fold(f64::MIN, f64::max);
    assert!(late.peak.unwrap() + 0.1 < top, "{:?} {top}", late.peak);

    // "from 150 ms on" is a time: at 4 kHz the creeping plant, still below
    // 0.5 at sample 300 (75 ms), keeps nearly all of its windows
    let creeping_4k = &probe("u3-rates-4k").axes[1].levels[0];
    assert!(creeping_4k.windows > 460, "{}", creeping_4k.windows);
    // smoothing brings windows of the noisy axis back
    let noisy: Vec<usize> = probe("u2-rates-1k").axes[2]
        .levels
        .iter()
        .map(|l| l.windows)
        .collect();
    assert!(
        noisy.windows(2).all(|w| w[0] <= w[1]) && noisy[0] + 60 < noisy[3],
        "{noisy:?}"
    );
}

/// Round 6, built once for every test.
fn round_6() -> &'static Pack {
    static PACK: OnceLock<Pack> = OnceLock::new();
    PACK.get_or_init(|| pack::build(6, "test").unwrap())
}

/// The time a plant's response to a step takes to come half way, ms.
fn half_way_ms(plant: Plant) -> f64 {
    (0..100_000)
        .map(|k| f64::from(k) * 0.01)
        .find(|ms| plant.step_response(ms / 1000.0) >= 0.5)
        .unwrap()
}

#[test]
fn round_6_carries_predictions_for_every_axis() {
    let pack = round_6();
    let names: Vec<String> = pack.files().into_iter().map(|(name, _)| name).collect();
    assert_eq!(
        names[..7],
        [
            "w1-flight-2k.bbl",
            "w2-flight-1k.bbl",
            "w3-flight-4k.bbl",
            "w4-flight-8k.bbl",
            "w5-mixed-2k.bbl",
            "manifest.json",
            "ours.json",
        ]
    );
    assert_eq!(names[7], "predictions.json");
    let predictions = pack.predictions.as_ref().unwrap();
    assert_eq!((predictions.round, predictions.assumes.len()), (6, 3));
    assert!(predictions.assumes[0].contains("0.05 s"));
    assert!(predictions.probes.is_empty());
    let grids: Vec<(&str, usize, (usize, usize), usize)> = predictions
        .step
        .iter()
        .map(|p| (p.id, p.first_sample, p.window, p.windows_in_log))
        .collect();
    assert_eq!(
        grids,
        [
            ("w1-flight-2k", 2002, (4000, 100), 599),
            ("w2-flight-1k", 1002, (2000, 50), 359),
            ("w3-flight-4k", 4002, (8000, 200), 239),
            ("w4-flight-8k", 8002, (16_000, 400), 199),
            ("w5-mixed-2k", 2002, (4000, 100), 739),
        ]
    );
    let probes = catalogue::round(6).unwrap();
    for (probe, predicted) in probes.iter().zip(&predictions.step) {
        // the smoothing levels for the one log the script captures them of
        let levels = if probe.id == "w5-mixed-2k" { 4 } else { 1 };
        for (axis, a) in Axis::ALL.into_iter().zip(&predicted.axes) {
            let at = format!("{} {}", probe.id, a.axis);
            assert_eq!(a.levels.len(), levels, "{at}");
            for level in &a.levels {
                // on every axis most windows count, and every plot is there
                let most = predicted.windows_in_log * 4 / 5;
                assert!(level.windows > most, "{at}: {}", level.windows);
                assert!(level.windows <= predicted.windows_in_log, "{at}");
                assert_eq!(level.curve.len(), pack::PREDICTED_MS.len(), "{at}");
                assert!(level.peak_bar.is_some() && level.latency_bar_ms.is_some());
            }
            // against the truth of the plant: a second-order one overshoots
            // by what its damping says, a first-order one has the peak it
            // has reached one sample before 150 ms
            let plant = probe.flight.axis(axis).plant;
            let truth = match plant {
                Plant::FirstOrder { .. } => plant.step_response(0.15 - 1.0 / probe.flight.fs),
                _ => 1.0 + plant.overshoot(),
            };
            let off = &a.levels[0];
            let peak = off.peak.unwrap();
            assert!((peak - truth).abs() < 0.02, "{at}: {peak} for {truth}");
            // the latency is the time of the first sample above one half,
            // counted from one and less a millisecond
            let half = half_way_ms(plant);
            let (latency, counted) = (off.latency_ms.unwrap(), 1000.0 / probe.flight.fs - 1.0);
            assert!(
                (latency - half - counted).abs() < 1.5,
                "{at}: {latency} for {half}"
            );
            // the delay is read in steps of 0.125 ms, and the two signals
            // agree best near the time the plant takes to come half way
            let delay = a.sp_gyro_ms.unwrap();
            assert_eq!((delay * 8.0).fract(), 0.0, "{at}: {delay}");
            assert!((delay - half).abs() < 3.0, "{at}: {delay} for {half}");
        }
    }
    // the windows of the first log, as version 0.94 of the tool counted
    // them in the one picture of it
    let first: Vec<usize> = predictions.step[0]
        .axes
        .iter()
        .map(|a| a.levels[0].windows)
        .collect();
    assert_eq!(first, [595, 593, 586]);
    // smoothing takes no window away
    let mixed = &predictions.step[4];
    for a in &mixed.axes {
        let windows: Vec<usize> = a.levels.iter().map(|l| l.windows).collect();
        assert!(windows.windows(2).all(|w| w[0] <= w[1]), "{windows:?}");
    }
    // the script: 24 pictures and 177 copies, in about 21 minutes
    let note = String::from_utf8(pack.files().pop().unwrap().1).unwrap();
    assert!(note.contains("Calibration round 6"), "{note}");
    assert!(
        note.contains("177 plots") && note.contains("21 minutes"),
        "{note}"
    );
}

/// Round 7, built once for every test.
fn round_7() -> &'static Pack {
    static PACK: OnceLock<Pack> = OnceLock::new();
    PACK.get_or_init(|| pack::build(7, "test").unwrap())
}

#[test]
fn round_7_predicts_the_step_response_at_every_setting_it_captures() {
    let pack = round_7();
    let predictions = pack.predictions.as_ref().unwrap();
    assert_eq!((predictions.round, predictions.assumes.len()), (7, 3));
    assert!(predictions.assumes[0].contains("a fortieth of their length"));
    let logs: Vec<(&str, usize)> = predictions
        .step
        .iter()
        .map(|p| (p.id, p.first_sample))
        .collect();
    assert_eq!(
        logs,
        [
            ("y1-delays-2k", 2002),
            ("y2-first-2k", 2002),
            ("y3-gain-2k", 2002),
            ("y4-damping-2k", 2002),
            ("y5-rate-1k", 1002),
            ("y6-rate-4k", 4002),
            ("y7-rate-8k", 8002),
            ("y8-noise-2k", 2002),
        ]
    );
    for p in &predictions.step {
        // thirty seconds at any rate: 519 windows, and enough of them
        // count on every axis, the noisiest included
        assert_eq!(p.windows_in_log, 519, "{}", p.id);
        let settings = if p.id == "y4-damping-2k" { 4 } else { 1 };
        for a in &p.axes {
            assert_eq!(a.levels.len(), settings, "{} {}", p.id, a.axis);
            let asked = &a.levels[0];
            assert_eq!((asked.smoothing, asked.window_s), ("off", 2.0));
            assert!(
                asked.windows > 400,
                "{} {}: {}",
                p.id,
                a.axis,
                asked.windows
            );
            assert!(asked.peak.is_some() && !asked.curve.is_empty());
        }
    }
    let probe = |id: &str| predictions.step.iter().find(|p| p.id == id).unwrap();
    // a pure delay: a step at the delay, half a millisecond counted off
    let delays = probe("y1-delays-2k");
    for (a, delay_ms) in delays.axes.iter().zip([10.0, 20.0, 5.0]) {
        let asked = &a.levels[0];
        assert_eq!(asked.latency_ms, Some(delay_ms - 0.5), "{}", a.axis);
        assert!((asked.peak.unwrap() - 1.0).abs() < 0.005, "{}", a.axis);
    }
    // the plant at three gains: the peak follows the gain
    let peaks: Vec<f64> = probe("y3-gain-2k")
        .axes
        .iter()
        .map(|a| a.levels[0].peak.unwrap())
        .collect();
    for (peak, gain) in peaks.iter().zip([0.8, 1.0, 1.2]) {
        assert!((peak / gain - 1.163).abs() < 0.01, "{peaks:?}");
    }
    // the probe that is captured at other settings: windows of one second
    // are twice as many and more, of three seconds fewer, and neither the
    // length of the window nor the smoothing moves the peak by much
    for a in &probe("y4-damping-2k").axes {
        let settings: Vec<(&str, f64)> =
            a.levels.iter().map(|l| (l.smoothing, l.window_s)).collect();
        assert_eq!(
            settings,
            [("off", 2.0), ("off", 1.0), ("off", 3.0), ("high", 2.0)]
        );
        let n: Vec<usize> = a.levels.iter().map(|l| l.windows).collect();
        assert!(n[1] > 2 * n[0] && n[2] < n[0] && n[2] > 300, "{n:?}");
        let peak = a.levels[0].peak.unwrap();
        for level in &a.levels[1..] {
            assert!((level.peak.unwrap() - peak).abs() < 0.02, "{}", a.axis);
        }
    }
    // the same plants at four log rates read the same
    let at_2k = probe("y4-damping-2k");
    for id in ["y5-rate-1k", "y6-rate-4k", "y7-rate-8k"] {
        for (a, base) in probe(id).axes.iter().zip(&at_2k.axes) {
            let (here, there) = (a.levels[0].peak.unwrap(), base.levels[0].peak.unwrap());
            assert!(
                (here - there).abs() < 0.005,
                "{id} {}: {here} {there}",
                a.axis
            );
        }
    }
    // the script: 46 pictures and 297 copies, in about 35 minutes
    let note = String::from_utf8(pack.files().pop().unwrap().1).unwrap();
    assert!(
        note.contains("Calibration round 7, for version 0.94"),
        "{note}"
    );
    assert!(note.contains("saves 46 pictures"), "{note}");
    assert!(
        note.contains("297 plots") && note.contains("35 minutes"),
        "{note}"
    );
}

#[test]
fn the_manifest_of_round_7_says_what_is_true_about_the_plants() {
    let manifest = &round_7().manifest;
    let truth = |probe: usize, axis: usize| {
        let entry = &manifest.probes[probe].axes[axis];
        entry.response.as_ref().unwrap()
    };
    let near = |got: Option<f64>, want: f64| got.is_some_and(|v| (v - want).abs() < 1.0e-4);
    // the pure delays of 10, 20 and 5 ms, in closed form
    for (axis, delay_s) in [0.010, 0.020, 0.005].into_iter().enumerate() {
        let t = truth(0, axis);
        assert_eq!((t.gain, t.bandwidth_hz), (1.0, None));
        assert!(near(t.sensitivity_peak_db, 6.0206), "{t:?}");
        assert!(near(t.sensitivity_peak_hz, 1.0 / (2.0 * delay_s)), "{t:?}");
        assert!(near(t.crossover_hz, 1.0 / (6.0 * delay_s)), "{t:?}");
        assert!(near(t.phase_margin_deg, 60.0), "{t:?}");
    }
    // the first-order plants: a bandwidth of 1 / (2·pi·tau)
    for (axis, tau_s) in [0.010, 0.030, 0.080].into_iter().enumerate() {
        let t = truth(1, axis);
        assert!(
            near(t.bandwidth_hz, 1.0 / (std::f64::consts::TAU * tau_s)),
            "{t:?}"
        );
        assert_eq!(t.sensitivity_peak_db, None);
    }
    // one plant at three gains: the same bandwidth, counted from the gain
    // at 0 Hz, and another crossover for each
    let gains: Vec<f64> = (0..3).map(|axis| truth(2, axis).gain).collect();
    assert_eq!(gains, [0.8, 1.0, 1.2]);
    assert_eq!(truth(2, 0).bandwidth_hz, truth(2, 1).bandwidth_hz);
    assert_eq!(truth(2, 1).bandwidth_hz, truth(2, 2).bandwidth_hz);
    assert!(truth(2, 0).crossover_hz < truth(2, 1).crossover_hz);
    assert!(truth(2, 1).crossover_hz < truth(2, 2).crossover_hz);
    // less damping: a higher sensitivity peak and a smaller phase margin
    let peaks: Vec<f64> = (0..3)
        .map(|axis| truth(3, axis).sensitivity_peak_db.unwrap())
        .collect();
    assert!(peaks[0] > peaks[1] && peaks[1] > peaks[2] && peaks[2] > 0.0);
    assert!(truth(3, 0).phase_margin_deg < truth(3, 2).phase_margin_deg);
    // the truth of a plant does not depend on the log rate or on the noise
    for probe in 4..7 {
        for axis in 0..3 {
            assert_eq!(truth(probe, axis), truth(3, axis));
        }
    }
    for axis in 0..3 {
        assert_eq!(truth(7, axis), truth(3, 1));
    }
    // it is written into the manifest of this round, and into none of the
    // rounds that were run without it
    let text = String::from_utf8(round_7().files()[8].1.clone()).unwrap();
    assert!(text.contains("\"response\"") && text.contains("\"phase_margin_deg\": 60.0"));
    let earlier = serde_json::to_string(&round_6().manifest).unwrap();
    assert!(!earlier.contains("\"response\""));
    assert!(round_6().manifest.probes[0].axes[0].response.is_none());
    // the logs are those of the catalogue, the largest at 8 kHz
    let samples: Vec<usize> = manifest.probes.iter().map(|p| p.samples).collect();
    assert_eq!(
        samples,
        [
            60_000, 60_000, 60_000, 60_000, 30_000, 120_000, 240_000, 60_000
        ]
    );
}

#[test]
fn a_round_6_log_is_a_betaflight_2025_12_log_at_its_rate() {
    // the reference tool reads nothing newer than 2025.12; 8 kHz is the
    // rate no step-response round had
    let pack = round_6();
    let probes = catalogue::round(6).unwrap();
    for (probe, (name, bytes)) in probes.iter().zip(&pack.logs) {
        let log = BlackboxFormat::new()
            .open(bytes, &OpenOptions::default())
            .unwrap();
        let session = &log.sessions[0];
        let version = session.firmware.version.unwrap();
        assert_eq!((version.major, version.minor), (2025, 12), "{name}");
        assert_eq!(Some(version), Some(pack::TARGET.version()), "{name}");
        assert!(session.firmware.revision.starts_with("Betaflight 2025.12."));
        assert_eq!(session.settings.craft_name.as_deref(), Some(probe.id));
        assert_eq!(session.settings.loop_rates.log_hz, Some(probe.flight.fs));
        assert_eq!(session.len(), probe.flight.len(), "{name}");
        assert_eq!(session.diagnostics.corrupt_frames, 0, "{name}");
    }
    let rates: Vec<f64> = pack.manifest.probes.iter().map(|p| p.fs).collect();
    assert_eq!(rates, [2000.0, 1000.0, 4000.0, 8000.0, 2000.0]);
    // the stick and the gyro of the log are the rounded flight
    let flight = &probes[3].flight;
    let log = BlackboxFormat::new()
        .open(&pack.logs[3].1, &OpenOptions::default())
        .unwrap();
    for axis in Axis::ALL {
        let exact = flight.samples(axis);
        for (id, want) in [
            (ChannelId::Setpoint { axis }, &exact.setpoint),
            (
                ChannelId::Gyro {
                    axis,
                    stage: GyroStage::Filtered,
                },
                &exact.filtered,
            ),
        ] {
            let got = log.sessions[0].channel(&id).unwrap().data.values();
            let equal = got.iter().zip(want).all(|(g, w)| *g == w.round_ties_even());
            assert!(equal && got.len() == want.len(), "{id:?}");
        }
    }
}

#[test]
fn a_probe_log_has_the_columns_the_reference_tool_has_read() {
    // every log the reference tool has opened from this crate (rounds 0 to
    // 5) was a Betaflight 2025.12 log with exactly these fields, the last
    // nine of them a craft at rest on its sensors. The writer logs what a
    // session has, so the probe flights carry those sensors; a round built
    // tomorrow must not surprise the tool with other columns.
    let (name, bytes) = &round_1().logs[0];
    let text = String::from_utf8_lossy(&bytes[..bytes.len().min(40_000)]).into_owned();
    let line = |key: &str| {
        text.lines()
            .find_map(|l| l.strip_prefix(key))
            .unwrap_or_else(|| panic!("{name}: no {key}"))
            .to_string()
    };
    assert_eq!(
        line("H Firmware revision:"),
        "Betaflight 2025.12.2 (79065c96b) STM32F7X2"
    );
    assert_eq!(
        line("H Field I name:"),
        "loopIteration,time,axisP[0],axisP[1],axisP[2],axisI[0],axisI[1],axisI[2],axisD[0],\
         axisD[1],axisF[0],axisF[1],axisF[2],rcCommand[0],rcCommand[1],rcCommand[2],\
         rcCommand[3],setpoint[0],setpoint[1],setpoint[2],setpoint[3],vbatLatest,\
         amperageLatest,rssi,gyroADC[0],gyroADC[1],gyroADC[2],gyroUnfilt[0],gyroUnfilt[1],\
         gyroUnfilt[2],accSmooth[0],accSmooth[1],accSmooth[2],imuQuaternion[0],\
         imuQuaternion[1],imuQuaternion[2],motor[0],motor[1],motor[2],motor[3]"
    );
    assert_eq!(
        line("H Field S name:"),
        "flightModeFlags,stateFlags,failsafePhase,rxSignalReceived,rxFlightChannelsValid"
    );
    // ... and the header block: the 212 lines of those logs, with every
    // line of the probes' craft at its value
    assert_eq!(text.lines().filter(|l| l.starts_with("H ")).count(), 212);
    let craft = pack::craft_headers(name.trim_end_matches(".bbl"));
    assert_eq!(craft.len(), 169);
    for (key, value) in &craft {
        assert_eq!(&line(&format!("H {key}:")), value, "{key}");
    }
    assert_eq!(line("H vbatref:"), "1680");
    // ... and the values of the resting sensors: 16 V, no current, a strong
    // link, one g straight down, no rotation
    let log = BlackboxFormat::new()
        .open(bytes, &OpenOptions::default())
        .unwrap();
    let session = &log.sessions[0];
    let first = |id: ChannelId| session.channel(&id).unwrap().data.values()[100];
    assert_eq!(first(ChannelId::Battery(BatteryField::Voltage)), 16.0);
    assert_eq!(first(ChannelId::Battery(BatteryField::Current)), 0.0);
    assert_eq!(first(ChannelId::Rssi), 1000.0);
    assert_eq!(first(ChannelId::Acc { axis: Axis::Yaw }), 1.0);
    assert_eq!(first(ChannelId::Acc { axis: Axis::Roll }), 0.0);
    assert_eq!(first(ChannelId::Custom("imuQuaternion[2]".into())), 0.0);
}

#[test]
fn the_pack_of_round_15_is_one_log_for_the_main_window() {
    let pack = pack::build(15, "test").unwrap();
    let files = pack.files();
    let names: Vec<&str> = files.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        names,
        [
            "q1-values-2k.bbl",
            "manifest.json",
            "ours.json",
            "steps.json",
            "capture.ps1",
            "run.cmd",
            "README.txt"
        ]
    );
    let file = |name: &str| &files.iter().find(|(n, _)| n == name).unwrap().1;
    let json = |name: &str| serde_json::from_slice::<serde_json::Value>(file(name)).unwrap();
    // the manifest says what the log holds beyond the gyro
    let manifest = json("manifest.json");
    let probe = &manifest["probes"][0];
    assert_eq!(probe["area"], "log_viewer");
    assert_eq!(
        (probe["samples"].as_u64(), probe["fs"].as_f64()),
        (Some(40_000), Some(2000.0))
    );
    let flight = &probe["flight"];
    assert_eq!(
        flight["motor_levels"],
        serde_json::json!([0.0, 25.0, 50.0, 100.0])
    );
    assert_eq!(
        flight["pid_terms"]["d"],
        serde_json::json!([-30.0, 15.0, 0.0])
    );
    assert_eq!(flight["motor_rpm"][3], 24_000.0);
    assert_eq!(
        flight["debug"]["values"],
        serde_json::json!([123.0, -45.0, 6.0, 0.0])
    );
    assert_eq!(flight["modes"]["armed_from_s"], 2.0);
    assert_eq!(flight["modes"]["angle_s"], serde_json::json!([5.0, 9.0]));
    let roll = &probe["axes"][0];
    assert_eq!(
        roll["filtered"]["logged_range"],
        serde_json::json!([100.0, 1000.0])
    );
    assert_eq!(
        roll["unfiltered"]["logged_range"],
        serde_json::json!([120.0, 120.0])
    );
    assert_eq!(roll["filtered"]["rounding"], 0.0);
    // what OpenPID computes is there for every axis, in numbers
    let ours = json("ours.json");
    assert_eq!(ours["probes"][0]["id"], "q1-values-2k");
    assert_eq!(ours["probes"][0]["axes"].as_array().map(Vec::len), Some(3));
    // the steps of the script, and the note that goes with them
    let steps = json("steps.json");
    assert_eq!(steps["give_up"], true);
    let count = |action: &str| {
        let all = steps["steps"].as_array().unwrap();
        all.iter().filter(|s| s["action"] == action).count()
    };
    assert_eq!((count("shot"), count("clip_save")), (8, 8));
    assert_eq!(steps["steps"].as_array().map(Vec::len), Some(173));
    let note = String::from_utf8(file("README.txt").clone()).unwrap();
    assert!(note.contains("Calibration round 15, for version 0.94 of the reference tool"));
    assert!(note.contains("saves 8 pictures"), "{note}");
    assert!(note.contains("8 plots copied as vector graphics"), "{note}");
    // the same bytes when it is built again
    let again = pack::build(15, "test").unwrap().files();
    assert!(files == again, "round 15 differs between two builds");
}

/// Round 16, built once for every test.
fn round_16() -> &'static Pack {
    static PACK: OnceLock<Pack> = OnceLock::new();
    PACK.get_or_init(|| pack::build(16, "test").unwrap())
}

#[test]
fn the_pack_of_round_16_is_fourteen_logs_for_every_window() {
    let pack = round_16();
    let files = pack.files();
    let names: Vec<&str> = files.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        names,
        [
            "a2-len16-2k.bbl",
            "f4-short-2k.bbl",
            "g7-flight-2k.bbl",
            "v1-deriv-2k.bbl",
            "v2-out-2k.bbl",
            "v3-samp-1k.bbl",
            "w1-len21-2k.bbl",
            "w2-len22-2k.bbl",
            "w3-len22h-2k.bbl",
            "w4-len61-2k.bbl",
            "w5-len62-2k.bbl",
            "w6-len63-2k.bbl",
            "w7-len10-2k.bbl",
            "w8-len14-2k.bbl",
            "manifest.json",
            "ours.json",
            "steps.json",
            "capture.ps1",
            "run.cmd",
            "README.txt"
        ]
    );
    assert!(pack.predictions.is_none());
    let file = |name: &str| &files.iter().find(|(n, _)| n == name).unwrap().1;
    let json = |name: &str| serde_json::from_slice::<serde_json::Value>(file(name)).unwrap();
    // the manifest says what each log holds
    let manifest = json("manifest.json");
    assert_eq!(manifest["round"], 16);
    let probe = |id: &str| {
        let all = manifest["probes"].as_array().unwrap();
        all.iter().find(|p| p["id"] == id).unwrap().clone()
    };
    let areas: Vec<&str> = manifest["probes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["area"].as_str().unwrap())
        .collect();
    assert_eq!(
        areas[..6],
        [
            "throttle",
            "time",
            "time",
            "log_viewer",
            "log_viewer",
            "log_viewer"
        ]
    );
    assert!(areas[6..].iter().all(|a| *a == "throttle") && areas.len() == 14);
    let v1 = probe("v1-deriv-2k");
    assert_eq!(
        (
            v1["samples"].as_u64(),
            v1["fs"].as_f64(),
            v1["duration_s"].as_f64()
        ),
        (Some(40_000), Some(2000.0), Some(20.0))
    );
    let flight = &v1["flight"];
    assert_eq!(flight["stick_throttle"], 50.0);
    assert_eq!(
        flight["throttle"],
        serde_json::json!({"kind": "constant", "percent": 30.0})
    );
    assert_eq!(
        flight["roll"]["waves"][0],
        serde_json::json!({"kind": "triangle", "from": -300.0, "to": 300.0, "period_s": 1.2})
    );
    assert_eq!(
        flight["roll"]["filtered"]["waves"][0],
        serde_json::json!({"kind": "triangle", "from": -200.0, "to": 200.0, "period_s": 2.0})
    );
    assert_eq!(
        flight["pid_terms"]["d"],
        serde_json::json!([40.0, 40.0, 0.0])
    );
    assert_eq!(
        flight["motor_rpm"],
        serde_json::json!([12_000.0, 18_000.0, 24_000.0, 30_000.0])
    );
    assert_eq!(
        flight["motor_levels"],
        serde_json::json!([10.0, 20.0, 60.0, 70.0])
    );
    let roll = &v1["axes"][0];
    assert_eq!(
        roll["filtered"]["logged_range"],
        serde_json::json!([-200.0, 200.0])
    );
    assert_eq!(
        roll["unfiltered"]["logged_range"],
        serde_json::json!([-300.0, 300.0])
    );
    // half a deg/s a sample: every other sample is a tie
    assert_eq!(roll["unfiltered"]["rounding"], 0.5);
    let tone = &v1["axes"][1]["filtered"]["tones"][0];
    assert_eq!(
        (tone["hz"].as_f64(), tone["amplitude"].as_f64()),
        (Some(5.0), Some(100.0))
    );
    // whole deg/s without noise under the tone: the rounding follows the
    // tone, and the logged samples hold it a little larger
    assert!((tone["logged_amplitude"].as_f64().unwrap() - 100.0).abs() < 0.06);
    let tone = &v1["axes"][2]["unfiltered"]["tones"][0];
    assert_eq!(
        (tone["hz"].as_f64(), tone["amplitude"].as_f64()),
        (Some(150.0), Some(10.0))
    );
    let v2 = probe("v2-out-2k");
    assert_eq!(
        v2["flight"]["motor_output"],
        serde_json::json!({"low": 1070, "high": 2000, "protocol": 1})
    );
    assert_eq!(v2["flight"]["motor_levels"][2], 50.0);
    assert!(
        v2["title"]
            .as_str()
            .unwrap()
            .contains("motorOutput:1070,2000")
    );
    let v3 = probe("v3-samp-1k");
    assert_eq!(
        (v3["samples"].as_u64(), v3["fs"].as_f64()),
        (Some(7000), Some(1000.0))
    );
    let pitch = &v3["axes"][1]["filtered"];
    assert_eq!(pitch["logged_range"], serde_json::json!([0.0, 6999.0]));
    assert_eq!(pitch["rounding"], 0.0);
    assert_eq!(
        v3["axes"][0]["filtered"]["logged_range"],
        serde_json::json!([0.0, 500.0])
    );
    let yaw = &v3["flight"]["yaw"]["filtered"]["waves"];
    assert_eq!(
        yaw[0],
        serde_json::json!({"kind": "noise", "rms": 20.0, "seed": 1601})
    );
    assert_eq!(
        yaw[1],
        serde_json::json!({"kind": "pulse", "at_s": 3.5, "samples": 3500, "value": 200.0})
    );
    assert_eq!(v3["axes"][2]["filtered"]["noise_rms"], 20.0);
    assert_eq!(
        v3["flight"]["roll"]["filtered"]["waves"][2],
        serde_json::json!({"kind": "pulse", "at_s": 5.0, "samples": 50, "value": 500.0})
    );
    let lengths: Vec<f64> = manifest["probes"].as_array().unwrap()[6..]
        .iter()
        .map(|p| p["duration_s"].as_f64().unwrap())
        .collect();
    assert_eq!(lengths, [21.5, 22.0, 22.5, 61.0, 62.0, 63.0, 10.0, 14.0]);
    // what OpenPID computes is there for every log
    let ours = json("ours.json");
    assert_eq!(ours["probes"].as_array().map(Vec::len), Some(14));
    assert_eq!(ours["probes"][5]["id"], "v3-samp-1k");
    assert_eq!(ours["probes"][5]["epoch_s"], serde_json::json!([1.0, 6.0]));
    // the steps of the script, and the note that goes with them
    let steps = json("steps.json");
    assert_eq!(steps["give_up"], true);
    let all = steps["steps"].as_array().unwrap();
    let count = |action: &str| all.iter().filter(|s| s["action"] == action).count();
    assert_eq!(
        (count("shot"), count("clip_save"), count("tables")),
        (38, 35, 1)
    );
    assert_eq!(all.len(), 874);
    assert_eq!(
        steps["steps"][1]["paths"].as_array().map(Vec::len),
        Some(14)
    );
    assert_eq!(steps["steps"][1]["paths"][3], "v1-deriv-2k.bbl");
    assert_eq!(all[all.len() - 2], serde_json::json!({"action": "tables"}));
    // every action is one the script of the pack knows, and every click
    // lies inside the picture it is measured in
    let script = String::from_utf8(file("capture.ps1").clone()).unwrap();
    assert!(script.is_ascii() && script.contains("function Write-Tables"));
    let mut clicks = 0;
    for step in all {
        let action = step["action"].as_str().unwrap();
        assert!(
            script.contains(&format!("$action -eq \"{action}\"")),
            "{action}"
        );
        let Some(at) = step["at"].as_array() else {
            continue;
        };
        let frame = &steps["refs"][step["ref"].as_str().unwrap()];
        let inside = |k: usize, from: &str, size: &str| {
            let (at, from) = (at[k].as_u64().unwrap(), frame[from].as_u64().unwrap());
            at >= from && at < from + frame[size].as_u64().unwrap()
        };
        assert!(
            inside(0, "left", "width") && inside(1, "top", "height"),
            "{step}"
        );
        clicks += 1;
    }
    assert!(clicks > 400, "{clicks}");
    let note = String::from_utf8(file("README.txt").clone()).unwrap();
    assert!(note.contains("Calibration round 16, for version 0.94 of the reference tool"));
    assert!(note.contains("saves 38 pictures"), "{note}");
    assert!(
        note.contains("35 plots copied as vector graphics"),
        "{note}"
    );
    assert!(note.contains("12 minutes"), "{note}");
    assert!(
        note.contains("summary of the tables") && note.contains("tables.txt"),
        "{note}"
    );
    // the same bytes when it is built again
    let again = pack::build(16, "test").unwrap().files();
    assert!(files == again, "round 16 differs between two builds");
}

/// FNV-1a, 64 bit, a second time.
fn fnv1a64(data: &[u8]) -> u64 {
    data.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

#[test]
fn the_logs_of_round_16_read_back_as_the_manifest_says() {
    let pack = round_16();
    let probes = catalogue::round(16).unwrap();
    assert_eq!((pack.logs.len(), pack.manifest.probes.len()), (14, 14));
    for ((probe, entry), (name, bytes)) in probes.iter().zip(&pack.manifest.probes).zip(&pack.logs)
    {
        assert_eq!((name, &entry.file), (&format!("{}.bbl", probe.id), name));
        assert_eq!(entry.bytes, bytes.len(), "{name}");
        assert_eq!(entry.fnv1a64, format!("{:016x}", fnv1a64(bytes)), "{name}");
        assert_eq!(entry.flight, probe.flight, "{name}");
        let log = BlackboxFormat::new()
            .open(bytes, &OpenOptions::default())
            .unwrap();
        assert_eq!(log.sessions.len(), 1, "{name}");
        let session = &log.sessions[0];
        // a Betaflight 2025.12 log of the length and at the rate the
        // manifest states, named after its probe
        let version = session.firmware.version.unwrap();
        assert_eq!((version.major, version.minor), (2025, 12), "{name}");
        assert_eq!(session.len(), entry.samples, "{name}");
        assert_eq!(
            entry.samples,
            (entry.fs * entry.duration_s) as usize,
            "{name}"
        );
        assert_eq!(session.diagnostics.corrupt_frames, 0, "{name}");
        assert_eq!(session.settings.craft_name.as_deref(), Some(probe.id));
        assert_eq!(session.settings.loop_rates.log_hz, Some(entry.fs), "{name}");
        let time = &session.timebase.time_us;
        assert_eq!(time[0], 30_000_000, "{name}");
        let step_us = (1.0e6 / entry.fs) as i64;
        assert!(time.windows(2).all(|w| w[1] - w[0] == step_us), "{name}");
        // the gyro, the setpoint and the throttle are the flight's, in the
        // whole units a log keeps, and the manifest says what they span
        let values = |id: ChannelId| {
            let channel = session.channel(&id).unwrap();
            assert!(channel.data.all_valid(), "{name} {id:?}");
            channel.data.values().to_vec()
        };
        for (axis, truth) in Axis::ALL.into_iter().zip(&entry.axes) {
            let exact = probe.flight.samples(axis);
            for (stage, want, said) in [
                (GyroStage::Raw, &exact.unfiltered, &truth.unfiltered),
                (GyroStage::Filtered, &exact.filtered, &truth.filtered),
            ] {
                let got = values(ChannelId::Gyro { axis, stage });
                let equal = got.iter().zip(want).all(|(g, w)| *g == w.round_ties_even());
                assert!(
                    equal && got.len() == want.len(),
                    "{name} {axis:?} {stage:?}"
                );
                let low = got.iter().copied().fold(f64::INFINITY, f64::min);
                let high = got.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                assert_eq!(said.logged_range, (low, high), "{name} {axis:?} {stage:?}");
                assert!(said.rounding <= 0.5, "{name} {axis:?} {stage:?}");
            }
            let setpoint = values(ChannelId::Setpoint { axis });
            assert_eq!(setpoint, exact.setpoint, "{name} {axis:?}");
        }
        let throttle = values(ChannelId::Throttle);
        assert_eq!(throttle, probe.flight.throttle_samples(), "{name}");
    }
}

#[test]
fn round_16_carries_three_logs_of_earlier_rounds_byte_for_byte() {
    let pack = round_16();
    for (round, id) in [
        (9, "a2-len16-2k"),
        (10, "f4-short-2k"),
        (11, "g7-flight-2k"),
    ] {
        // the probe as its own round has it, and the log that round writes
        let probes = catalogue::round(round).unwrap();
        let probe = probes.iter().find(|p| p.id == id).unwrap();
        let own = pack::log_of(probe).unwrap();
        let name = format!("{id}.bbl");
        let (_, carried) = pack.logs.iter().find(|(n, _)| *n == name).unwrap();
        assert!(*carried == own, "{name} is not the log of round {round}");
        let entry = pack.manifest.probes.iter().find(|p| p.id == id).unwrap();
        assert_eq!((entry.area, entry.title), (probe.area, probe.title));
        assert_eq!(entry.flight, probe.flight);
        assert_eq!(entry.fnv1a64, format!("{:016x}", fnv1a64(&own)));
    }
    // ... which is the log of that round's pack: round 11 as a whole
    let eleven = pack::build(11, "test").unwrap();
    let (name, flight) = &eleven.logs[6];
    assert_eq!(name, "g7-flight-2k.bbl");
    assert!(
        *flight == pack.logs[2].1,
        "g7-flight-2k differs from round 11's"
    );
    assert_eq!(
        eleven.manifest.probes[6].fnv1a64,
        pack.manifest.probes[2].fnv1a64
    );
}

/// Round 17, built once for every test.
fn round_17() -> &'static Pack {
    static PACK: OnceLock<Pack> = OnceLock::new();
    PACK.get_or_init(|| pack::build(17, "test").unwrap())
}

#[test]
fn the_pack_of_round_17_says_what_every_channel_and_every_input_holds() {
    let pack = round_17();
    let files = pack.files();
    let file = |name: &str| &files.iter().find(|(n, _)| n == name).unwrap().1;
    let json = |name: &str| serde_json::from_slice::<serde_json::Value>(file(name)).unwrap();
    let manifest = json("manifest.json");
    assert_eq!(manifest["round"], 17);
    assert_eq!(manifest["probes"].as_array().unwrap().len(), 13);
    let probe = |id: &str| {
        let all = manifest["probes"].as_array().unwrap();
        all.iter().find(|p| p["id"] == id).unwrap().clone()
    };
    // the filters typed into the filter simulator, exactly
    let filters = &manifest["filters"];
    assert_eq!(filters["loop_rate_hz"], 4000);
    assert_eq!(
        filters["lowpass_1"],
        serde_json::json!({"kind": "pt2", "hz": 210})
    );
    assert_eq!(
        filters["lowpass_2"],
        serde_json::json!({"kind": "biquad-butter", "hz": 420})
    );
    assert_eq!(filters["notch"], serde_json::json!({"hz": 330, "q": 2.5}));
    // every channel of the list with its tone, and its level
    let channels = probe("i1-chan-2k")["channels"].as_array().unwrap().clone();
    let entry = |field: &str| {
        channels
            .iter()
            .find(|c| c["field"] == field)
            .unwrap()
            .clone()
    };
    let tone = |field: &str, k: usize| entry(field)["truth"]["tones"][k].clone();
    for (field, listed, hz, size) in [
        ("axisP[0]", "Pterm", 120.0, 4.0),
        ("axisD[0]", "Dterm", 180.0, 3.0),
        ("axisF[0]", "Fterm", 60.0, 5.0),
        ("setpoint[0]", "Set point", 30.0, 6.0),
        ("motor[0]", "Motors", 85.0, 1.5),
        ("debug[0]", "debug", 330.0, 8.0),
        ("pidError[0]", "PID error", 30.0, 6.0),
        ("pidSum[0]", "PIDsum", 120.0, 4.0),
    ] {
        assert_eq!(entry(field)["listed_as"], listed, "{field}");
        let t = tone(field, 0);
        assert_eq!(
            (t["hz"].as_f64(), t["amplitude"].as_f64()),
            (Some(hz), Some(size))
        );
        let logged = t["logged_amplitude"].as_f64().unwrap();
        assert!((logged - size).abs() < 0.02 * size, "{field}: {logged}");
        let power = 10.0 * (size * size / 2.0f64).log10();
        assert!((t["power_db"].as_f64().unwrap() - power).abs() < 1e-5);
    }
    assert_eq!(tone("pidError[0]", 1)["hz"], 240.0);
    assert!(channels.iter().all(|c| c["field"] != "axisD[2]"));
    let motor = entry("motor[0]");
    assert_eq!(motor["logged_per_unit"], 18.89);
    assert_eq!(motor["reference_per_unit"], 0.9445);
    assert_eq!(motor["unit"], "percent of the motor outputs' range");
    // OpenPID's spectra of those channels, the motors under roll
    let ours = json("ours.json");
    let ours_probe = |id: &str| {
        let all = ours["probes"].as_array().unwrap();
        all.iter().find(|p| p["id"] == id).unwrap().clone()
    };
    let names = |id: &str, axis: usize| -> Vec<String> {
        let spectra = ours_probe(id)["axes"][axis]["spectra"]
            .as_array()
            .unwrap()
            .clone();
        let mut names: Vec<String> = spectra
            .iter()
            .map(|s| s["channel"].as_str().unwrap().to_string())
            .collect();
        names.dedup();
        names
    };
    assert_eq!(
        names("i1-chan-2k", 0),
        [
            "gyro",
            "gyro_unfiltered",
            "dterm",
            "pterm",
            "fterm",
            "setpoint",
            "piderror",
            "pidsum",
            "debug",
            "motor1",
            "motor2",
            "motor3",
            "motor4"
        ]
    );
    assert!(!names("i1-chan-2k", 2).contains(&"dterm".to_string()));
    assert!(!names("i1-chan-2k", 2).contains(&"motor1".to_string()));
    assert_eq!(names("e1-spec-1k", 0), ["gyro", "gyro_unfiltered"]);
    // a probe of another window carries no spectra: they are curves of
    // every bin, as the Spectrum tab draws them by default
    assert!(names("e3-step-2k", 0).is_empty());
    assert!(names("e5-maps-2k", 1).is_empty());
    // a P term of a tone of 4 at 120 Hz stands out of its floor
    let pterm = &ours_probe("i1-chan-2k")["axes"][0]["spectra"][7];
    assert_eq!(
        (pterm["channel"].as_str(), pterm["segment_s"].as_f64()),
        (Some("pterm"), Some(1.0))
    );
    // the three answers of the stick's path
    let path = probe("j1-path-2k");
    let inputs = |axis: usize| path["axes"][axis]["inputs"].clone();
    let at = |axis: usize, curve: &str, ms: usize| inputs(axis)[curve][ms].as_f64().unwrap();
    assert_eq!(inputs(0)["time_ms"].as_array().unwrap().len(), 501);
    // roll: the RC command asks for half the setpoint 40 ms later
    assert!((at(0, "rc_command", 0) - 2.0 * at(0, "setpoint", 40)).abs() < 2e-6);
    assert!((at(0, "rc_command", 300) - 2.0).abs() < 1e-3);
    // a kick of the size of the move for 10 ms halves the first 10 ms
    assert!((at(0, "setpoint_and_feedforward", 8) - 0.5 * at(0, "setpoint", 8)).abs() < 1e-6);
    assert!((at(0, "setpoint_and_feedforward", 300) - 1.0).abs() < 1e-3);
    // pitch: no echo; yaw: no feedforward
    assert_eq!(inputs(1)["rc_command"], inputs(1)["setpoint"]);
    assert_eq!(inputs(2)["setpoint_and_feedforward"], inputs(2)["setpoint"]);
    assert!(probe("e3-step-2k")["axes"][0].get("inputs").is_none());
    assert!(probe("e3-step-2k").get("channels").is_none());
    // predictions of both windows; OpenPID's step response of that window
    let predictions = json("predictions.json");
    assert_eq!(predictions["probes"].as_array().unwrap().len(), 3);
    assert_eq!(predictions["step"].as_array().unwrap().len(), 3);
    assert_eq!(predictions["assumes"].as_array().unwrap().len(), 6);
    assert_eq!(
        ours_probe("j1-path-2k")["step"].as_array().unwrap().len(),
        3
    );
    // the logs read back whole, as the manifest says
    for (name, bytes) in &pack.logs {
        let id = name.trim_end_matches(".bbl");
        assert_eq!(
            probe(id)["bytes"].as_u64(),
            Some(bytes.len() as u64),
            "{name}"
        );
    }
}

#[test]
fn the_pack_of_round_18_says_what_its_logs_do_and_predicts_every_window_length() {
    let pack = pack::build(18, "test").unwrap();
    let files = pack.files();
    let file = |name: &str| &files.iter().find(|(n, _)| n == name).unwrap().1;
    let json = |name: &str| serde_json::from_slice::<serde_json::Value>(file(name)).unwrap();
    for name in ["manifest.json", "ours.json", "predictions.json"] {
        let text = String::from_utf8_lossy(file(name)).into_owned();
        assert!(!text.contains("NaN"), "{name}");
    }
    let manifest = json("manifest.json");
    assert_eq!(manifest["round"], 18);
    let probes = manifest["probes"].as_array().unwrap();
    assert_eq!(probes.len(), 16);
    let probe = |id: &str| probes.iter().find(|p| p["id"] == id).unwrap().clone();
    // what a log does beyond the craft's logs, and only there
    assert_eq!(probe("b2-clk-2k")["flight"]["quirks"]["clock"], 1.02);
    assert_eq!(
        probe("b4-gap-2k")["flight"]["quirks"]["pauses"]["share"],
        0.05
    );
    let headers = &probe("d3-win-2k")["flight"]["quirks"]["headers"];
    assert_eq!(headers[0][0], "d_min");
    assert!(probe("a9-flight-2k")["flight"].get("quirks").is_none());
    // a log that pauses holds fewer samples than its flight, and its truth
    // is taken over the samples it holds
    let gaps = probe("b4-gap-2k");
    let tone = &gaps["axes"][0]["unfiltered"]["tones"][0];
    let amplitude = tone["logged_amplitude"].as_f64().unwrap();
    assert!((amplitude - 10.0).abs() < 0.05, "{amplitude}");
    // OpenPID's step response and the model's from windows of 4 and 5 s
    let ours = json("ours.json");
    let ours_probe = |id: &str| {
        let all = ours["probes"].as_array().unwrap();
        all.iter().find(|p| p["id"] == id).unwrap().clone()
    };
    let windows: Vec<f64> = ours_probe("d3-win-2k")["step"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["window_s"].as_f64().unwrap())
        .collect();
    assert_eq!(windows, [2.0, 4.0, 5.0, 2.0, 4.0, 5.0, 2.0, 4.0, 5.0]);
    assert_eq!(ours_probe("d1-stp-1k")["step"].as_array().unwrap().len(), 3);
    let predictions = json("predictions.json");
    let step = predictions["step"].as_array().unwrap();
    assert_eq!(step.len(), 3);
    let d3 = step.iter().find(|p| p["id"] == "d3-win-2k").unwrap();
    let levels = d3["axes"][0]["levels"].as_array().unwrap();
    let seconds: Vec<f64> = levels
        .iter()
        .map(|l| l["window_s"].as_f64().unwrap())
        .collect();
    assert_eq!(seconds, [2.0, 4.0, 5.0]);
    assert_eq!(predictions["probes"].as_array().unwrap().len(), 4);
    // the logs read back whole, as the manifest says
    for (name, bytes) in &pack.logs {
        let id = name.trim_end_matches(".bbl");
        assert_eq!(
            probe(id)["bytes"].as_u64(),
            Some(bytes.len() as u64),
            "{name}"
        );
    }
}

#[test]
fn the_pack_of_round_19_is_logs_and_a_manifest_that_says_what_they_hold() {
    let pack = pack::build(19, "test").unwrap();
    assert!(pack.plan.is_none());
    let files = pack.files();
    let names: Vec<&str> = files.iter().map(|(n, _)| n.as_str()).collect();
    // no capture plan, script or note: the round is run by hand
    assert_eq!(
        names,
        [
            "f1-fdelay-2k.bbl",
            "k1-dterm-2k.bbl",
            "m1-mnoise-2k.bbl",
            "n1-len104-2k.bbl",
            "r1-mstart-2k.bbl",
            "t3-thr61-1k.bbl",
            "t4-thr61-8k.bbl",
            "manifest.json",
            "ours.json",
            "predictions.json",
        ]
    );
    let file = |name: &str| &files.iter().find(|(n, _)| n == name).unwrap().1;
    let text = String::from_utf8_lossy(file("manifest.json")).into_owned();
    assert!(!text.contains("NaN"));
    let manifest: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(manifest["round"], 19);
    let probes = manifest["probes"].as_array().unwrap();
    let probe = |id: &str| probes.iter().find(|p| p["id"] == id).unwrap().clone();
    let number = |v: &serde_json::Value| v.as_f64().unwrap();
    // every log as the manifest says, the largest under 25 MB
    for (name, bytes) in &pack.logs {
        let id = name.trim_end_matches(".bbl");
        assert_eq!(probe(id)["bytes"].as_u64(), Some(bytes.len() as u64));
        assert!(bytes.len() < 25_000_000, "{name}: {}", bytes.len());
    }
    assert_eq!(probe("n1-len104-2k")["samples"], 20_800);
    assert_eq!(probe("t4-thr61-8k")["samples"], 504_000);
    // the motors: their speeds as the logged eRPM says them
    let motors = probe("m1-mnoise-2k")["motors"].as_array().unwrap().clone();
    let speeds: Vec<f64> = motors.iter().map(|m| number(&m["logged_hz"])).collect();
    assert_eq!(speeds, catalogue::MOTOR_HZ);
    assert_eq!(
        motors[2]["harmonics_hz"],
        serde_json::json!([230.0, 460.0, 690.0])
    );
    // the gyro of the motor noise: its floor and its tone
    let roll = &probe("m1-mnoise-2k")["axes"][0]["filtered"];
    assert_eq!(number(&roll["noise_density"]), 0.004);
    let tone = &roll["tones"][0];
    assert_eq!(
        (number(&tone["hz"]), number(&tone["amplitude"])),
        (237.0, 20.0)
    );
    assert!((number(&tone["logged_amplitude"]) - 20.0).abs() < 0.06);
    // the filters, measured a second way on the written log
    let filter = |axis: usize| probe("f1-fdelay-2k")["axes"][axis]["filter"].clone();
    assert_eq!(filter(0)["delay_samples"], 5.0);
    assert_eq!(filter(0)["delay_ms"], 2.5);
    assert_eq!(filter(0)["logged_lag_samples"], 5);
    assert_eq!(filter(1)["gain"], 0.239_057);
    assert!((number(&filter(1)["logged_gain"]) - 0.239_057).abs() < 0.001);
    assert_eq!(filter(2)["delay_samples"], 0.0);
    assert_eq!(filter(2)["logged_lag_samples"], 0);
    // the D terms that follow the gyro: the factor and the delay asked
    // for, and as the written log has them
    for (id, field, gain, delay) in [
        ("f1-fdelay-2k", "axisD[0]", 20.0, 4),
        ("f1-fdelay-2k", "axisD[1]", 20.0, 4),
        ("k1-dterm-2k", "axisD[0]", 10.0, 0),
        ("k1-dterm-2k", "axisD[1]", 25.0, 0),
    ] {
        let channels = probe(id)["channels"].as_array().unwrap().clone();
        let entry = channels.iter().find(|c| c["field"] == field).unwrap();
        let follows = &entry["follows_gyro"];
        assert_eq!(number(&follows["gain"]), gain, "{id} {field}");
        assert_eq!(follows["delay_samples"], delay, "{id} {field}");
        assert_eq!(number(&follows["logged_gain"]), gain, "{id} {field}");
        assert_eq!(follows["logged_delay_samples"], delay, "{id} {field}");
    }
    // the response of each plant at the start of a move
    let starts: Vec<f64> = probe("r1-mstart-2k")["axes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| number(&a["response_at_start"]))
        .collect();
    assert_eq!(starts, [0.139_292, 0.0, 0.5]);
    // what the manifests of the rounds before say is as it was
    let earlier = round_1().files();
    let (_, then) = earlier.iter().find(|(n, _)| n == "manifest.json").unwrap();
    let then = String::from_utf8_lossy(then).into_owned();
    for new in [
        "\"filter\":",
        "\"follows_gyro\"",
        "\"motors\"",
        "\"response_at_start\"",
    ] {
        assert!(!then.contains(new), "{new}");
        assert!(text.contains(new), "{new}");
    }
}

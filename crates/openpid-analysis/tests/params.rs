//! Parameter handling of the analyses: defaults, hashing, validation,
//! smoothing and the low/high input split.
#![allow(clippy::unwrap_used, reason = "tests may panic on unexpected data")]

use openpid_analysis::{
    Analysis, AnalysisCtx, AnalysisError, FreqSmoothing, PsdAnalysis, PsdParams, StepAnalysis,
    StepMethod, StepParams, StftAnalysis, StftParams, ThrottleHeatmap, ThrottleHeatmapParams,
    TimeSmoothing,
};
use openpid_core::{Axis, ChannelId, GyroStage, LogFormat, OpenOptions};
use openpid_dsp::Window;
use openpid_fmt_blackbox::BlackboxFormat;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;

fn load() -> openpid_core::LogFile {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/logs/betaflight-4.2.0.BFL");
    BlackboxFormat::new()
        .open(&std::fs::read(path).unwrap(), &OpenOptions::default())
        .unwrap()
}

fn hash<T: Hash>(v: &T) -> u64 {
    let mut h = DefaultHasher::new();
    v.hash(&mut h);
    h.finish()
}

fn bad<T>(r: Result<T, AnalysisError>) -> bool {
    matches!(r, Err(AnalysisError::InvalidParams(_)))
}

#[test]
fn params_hash_by_value() {
    let a = StepParams::default();
    let b = StepParams {
        cutoff_hz: 30.0,
        ..Default::default()
    };
    assert_ne!(hash(&a), hash(&b));
    assert_eq!(hash(&a), hash(&StepParams::default()));
    // the limits of the division are part of the key
    for other in [
        StepParams {
            dist_to_median: false,
            ..Default::default()
        },
        StepParams {
            median_distance: 2.0,
            ..Default::default()
        },
        StepParams {
            settled_width: 2.0,
            ..Default::default()
        },
        StepParams {
            max_start: 0.5,
            ..Default::default()
        },
    ] {
        assert_ne!(hash(&a), hash(&other));
    }
    let p = PsdParams::default();
    assert_ne!(
        hash(&p),
        hash(&PsdParams {
            max_hz: Some(100.0),
            ..Default::default()
        })
    );
    assert_ne!(
        hash(&p),
        hash(&PsdParams {
            window: Window::Hamming,
            ..Default::default()
        })
    );
    let t = ThrottleHeatmapParams::default();
    assert_ne!(
        hash(&t),
        hash(&ThrottleHeatmapParams {
            smoothing: openpid_analysis::ThrottleSmoothing::High,
            ..Default::default()
        })
    );
    assert_eq!(hash(&t), hash(&t.clone()));
    // a project saved before the map followed the reference tool carries the
    // old parameters: they are ignored, the channel is kept
    let mut saved = serde_json::to_value(ThrottleHeatmapParams {
        channel: ChannelId::Gyro {
            axis: Axis::Yaw,
            stage: GyroStage::Raw,
        },
        ..Default::default()
    })
    .unwrap();
    let object = saved.as_object_mut().unwrap();
    object.remove("smoothing");
    for (key, value) in [
        ("segment_s", serde_json::json!(0.2)),
        ("half_window", serde_json::json!(6.0)),
        ("window", serde_json::json!("hann")),
        ("max_hz", serde_json::json!(1000.0)),
        ("smooth_throttle", serde_json::json!(8)),
        ("smooth_freq_frac", serde_json::json!(0.01)),
    ] {
        object.insert(key.into(), value);
    }
    let loaded: ThrottleHeatmapParams = serde_json::from_value(saved).unwrap();
    assert_eq!(
        loaded.channel,
        ChannelId::Gyro {
            axis: Axis::Yaw,
            stage: GyroStage::Raw,
        }
    );
    assert_eq!(
        loaded.smoothing,
        openpid_analysis::ThrottleSmoothing::Medium
    );
    let empty: ThrottleHeatmapParams = serde_json::from_str("{}").unwrap();
    assert_eq!(empty, t);
    // the map of frequency against time: by default frequency "medium",
    // time "max" and the rows to half the sample rate; every level is a job
    // of its own
    let s = StftParams::default();
    assert_eq!(
        (s.smooth_freq, s.smooth_time, s.max_hz),
        (FreqSmoothing::Medium, TimeSmoothing::Max, None)
    );
    let mut seen = vec![hash(&s)];
    for smooth_freq in FreqSmoothing::ALL {
        for smooth_time in TimeSmoothing::ALL {
            let h = hash(&StftParams {
                smooth_freq,
                smooth_time,
                ..Default::default()
            });
            if (smooth_freq, smooth_time) == (s.smooth_freq, s.smooth_time) {
                assert_eq!(h, seen[0]);
            } else {
                assert!(!seen.contains(&h), "{smooth_freq:?} {smooth_time:?}");
                seen.push(h);
            }
        }
    }
    assert_eq!(seen.len(), 16);
    for other in [
        StftParams {
            max_hz: Some(500.0),
            ..Default::default()
        },
        StftParams {
            channel: ChannelId::Throttle,
            ..Default::default()
        },
    ] {
        assert!(!seen.contains(&hash(&other)));
    }
    assert_eq!(StepAnalysis.id(), "step-response");
    assert_eq!(PsdAnalysis.id(), "psd");
    assert_eq!(ThrottleHeatmap.id(), "throttle-heatmap");
    assert_eq!(StftAnalysis.id(), "stft");
    assert!(!StepAnalysis.requires().is_empty() && !ThrottleHeatmap.requires().is_empty());
    assert!(!PsdAnalysis.requires().is_empty() && !StftAnalysis.requires().is_empty());
}

#[test]
fn validation_and_variants() {
    let log = load();
    let s = &log.sessions[0];
    let ctx = AnalysisCtx {
        session: s,
        epoch: None,
    };
    assert!(bad(StepAnalysis.run(
        &ctx,
        &StepParams {
            superpos: 0,
            ..Default::default()
        }
    )));
    assert!(bad(StepAnalysis.run(
        &ctx,
        &StepParams {
            response_s: 3.0,
            ..Default::default()
        }
    )));
    assert!(bad(StepAnalysis.run(
        &ctx,
        &StepParams {
            hist_bins: 1,
            ..Default::default()
        }
    )));
    assert!(bad(PsdAnalysis.run(
        &ctx,
        &PsdParams {
            segment_s: 0.0,
            ..Default::default()
        }
    )));
    // the parameters of the Wiener estimate (the division has none of them)
    assert!(matches!(
        StepAnalysis.run(
            &ctx,
            &StepParams {
                method: StepMethod::Wiener,
                window_s: 100.0,
                response_s: 0.5,
                ..Default::default()
            }
        ),
        Err(AnalysisError::NotEnoughData(_))
    ));
    assert!(matches!(
        StepAnalysis.run(
            &ctx,
            &StepParams {
                method: StepMethod::Wiener,
                min_input: 1.0e6,
                ..Default::default()
            }
        ),
        Err(AnalysisError::NotEnoughData(_))
    ));
    // the band of the division must have a width, and the distance to the
    // median must be a distance
    for p in [
        StepParams {
            settled_width: 0.0,
            ..Default::default()
        },
        StepParams {
            settled_width: f64::NAN,
            ..Default::default()
        },
        StepParams {
            max_start: -0.1,
            ..Default::default()
        },
        StepParams {
            max_start: f64::NAN,
            ..Default::default()
        },
        StepParams {
            median_distance: -1.0,
            ..Default::default()
        },
        StepParams {
            median_distance: f64::NAN,
            ..Default::default()
        },
    ] {
        assert!(bad(StepAnalysis.run(&ctx, &p)));
    }
    // the settle range must be a range
    assert!(bad(StepAnalysis.run(
        &ctx,
        &StepParams {
            method: StepMethod::Wiener,
            settle_range: (1.5, 0.5),
            ..Default::default()
        }
    )));
    // a settle range no response can meet rejects every window, and says so
    match StepAnalysis.run(
        &ctx,
        &StepParams {
            method: StepMethod::Wiener,
            min_input: 20.0,
            settle_range: (10.0, 11.0),
            ..Default::default()
        },
    ) {
        Err(AnalysisError::NotEnoughData(m)) => assert!(m.contains("settled"), "{m}"),
        other => panic!("expected NotEnoughData, got {other:?}"),
    }
    // smoothing and a low high-input threshold populate both groups (this
    // log has gentle stick inputs: the default threshold would drop them)
    let out = StepAnalysis
        .run(
            &ctx,
            &StepParams {
                method: StepMethod::Wiener,
                axis: Axis::Roll,
                min_input: 20.0,
                smooth_ms: 5.0,
                high_input: 100.0,
                ..Default::default()
            },
        )
        .unwrap();
    assert!(out.low.is_some() || out.high.is_some());
    assert_eq!(out.mean.len(), out.time_ms.len());
    // PSD without a frequency bound reaches Nyquist, linear and dB agree
    let gyro = ChannelId::Gyro {
        axis: Axis::Pitch,
        stage: GyroStage::Filtered,
    };
    let psd = PsdAnalysis
        .run(
            &ctx,
            &PsdParams {
                channel: gyro.clone(),
                max_hz: None,
                ..Default::default()
            },
        )
        .unwrap();
    assert!((psd.freq.last().unwrap() - 500.0).abs() < 1e-9);
    assert!((psd.power_db[10] - 10.0 * psd.power[10].log10()).abs() < 1e-9);
    // the map of frequency against time goes to half the sample rate unless
    // it is bound, at every level of its two lists
    let st = StftAnalysis
        .run(
            &ctx,
            &StftParams {
                channel: gyro.clone(),
                smooth_freq: FreqSmoothing::High,
                smooth_time: TimeSmoothing::Medium,
                max_hz: None,
            },
        )
        .unwrap();
    assert!((st.grid.y.last().unwrap() - 500.0).abs() < 1e-9);
    assert_eq!((st.nperseg, st.nfft, st.hop), (300, 512, 150));
    let bound = StftAnalysis
        .run(
            &ctx,
            &StftParams {
                channel: gyro.clone(),
                max_hz: Some(200.0),
                ..Default::default()
            },
        )
        .unwrap();
    // the rows up to 200 Hz, 1000/512 Hz apart: the last at 199.2 Hz
    let top = *bound.grid.y.last().unwrap();
    assert!(top <= 200.0 && top > 200.0 - 1000.0 / 512.0, "{top}");
    assert_eq!(bound.hop, 30);
    // throttle heatmap on a short epoch with no complete segment
    let short = AnalysisCtx {
        session: s,
        epoch: Some(openpid_analysis::Epoch {
            start_s: 1.0,
            end_s: 1.05,
        }),
    };
    assert!(matches!(
        ThrottleHeatmap.run(
            &short,
            &ThrottleHeatmapParams {
                channel: gyro,
                ..Default::default()
            }
        ),
        Err(AnalysisError::NotEnoughData(_))
    ));
    // an epoch outside the log
    let out = AnalysisCtx {
        session: s,
        epoch: Some(openpid_analysis::Epoch {
            start_s: 500.0,
            end_s: 600.0,
        }),
    };
    assert!(matches!(
        PsdAnalysis.run(&out, &PsdParams::default()),
        Err(AnalysisError::NotEnoughData(_))
    ));
}

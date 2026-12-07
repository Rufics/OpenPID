//! Analyses over a [`openpid_core::FlightSession`]: step response, power
//! spectra, frequency heatmaps and the filter simulation. Each analysis is a pure function of the
//! session, an optional epoch and typed parameters, and returns plain data
//! that any front-end can render.

pub mod epoch;
pub mod filter_sim;
pub mod fitness;
pub mod motor_noise;
pub mod prepare;
pub mod project;
pub mod psd;
pub mod recommend;
pub mod render;
pub mod rpm;
pub mod step;
pub mod step_performance;
pub mod step_windows;
pub mod stft;
pub mod targets;
pub mod throttle;

pub use filter_sim::{
    ChainResponse, DEFAULT_DELAY_AT_HZ, FilterFit, FilterOverrides, FilterSimAnalysis,
    FilterSimOutput, FilterSimParams, HarmonicDelay, PartRate, PartResponse, PrintedDelay,
    RateSource, chain_response, curve_rate,
};
pub use fitness::{Check, Fitness, Level as FitnessLevel, check_session};
pub use motor_noise::{
    HarmonicNoise, MotorNoise, MotorNoiseAnalysis, MotorNoiseOutput, MotorNoiseParams,
};
pub use openpid_core::analysis::{
    Analysis, AnalysisCtx, AnalysisError, Epoch, Grid2D, Requirement,
};
pub use prepare::{Prepared, prepare};
pub use project::{Project, ProjectSlot};
pub use psd::{
    CURVE_LEVELS, PsdAnalysis, PsdMethod, PsdOutput, PsdParams, curve_db, curve_level_db,
    curve_transform_len, curve_window,
};
pub use recommend::{Finding, FindingStatus, Recommend, RecommendOutput, RecommendParams};
pub use rpm::{RpmEstimateOutput, RpmEstimateParams, RpmEstimator};
pub use step::{StepAnalysis, StepMethod, StepMetrics, StepOutput, StepParams, StepSpread};
pub use step_performance::StepPerformance;
pub use stft::{FreqSmoothing, StftAnalysis, StftOutput, StftParams, TimeSmoothing};
pub use targets::{StepTargets, TargetPreset, Verdict, VerdictLevel, verdicts};
pub use throttle::{
    RpmOverlay, Smoothing as ThrottleSmoothing, ThrottleHeatmap, ThrottleHeatmapOutput,
    ThrottleHeatmapParams,
};

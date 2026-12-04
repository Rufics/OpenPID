//! Frequency × throttle map: the spectrum of a channel as a function of the
//! throttle position, computed as the web edition 1.0 of the reference tool
//! computes its own (decisions D-005 and D-015; `docs/DESIGN.md` §6.4 states
//! the rule and what it was held to).
//!
//! The epoch is cut into overlapping segments of 0.3 s, the last one that
//! fits included. Every segment gets the spectrum of its Hann-windowed
//! samples, zero-padded to the next power of two, `|X| / L` with no
//! compensation for the window, and the mean of its throttle. Column `j` of
//! 100 (drawn at `j + 0.5` %) holds the segments with
//! `j − 1 ≤ throttle < j + 2` and is their plain mean; the matrix is then
//! smoothed with a Gaussian kernel whose size follows the [`Smoothing`]
//! level. A second matrix holds the same in decibels of a power density.
//! [`ThrottleHeatmapOutput::mean`] and [`ThrottleHeatmapOutput::peak`] are
//! the two numbers printed on a map: over the rows of [`BAND_FROM_HZ`] and
//! up, or between two frequency limits in the view below 100 Hz
//! ([`ThrottleHeatmapOutput::mean_peak_between`]).
//!
//! A cell is therefore **not** the amplitude of a tone: a tone of amplitude
//! `A` on a bin reads `A / 4` before the smoothing and about `0.067 · A`
//! after the default one.
//!
//! When the log carries motor rpm, the output also holds an [`RpmOverlay`]:
//! the median rpm of every motor per column (the same segments), so a
//! front-end can draw the motor harmonics `k · rpm / 60` over the map,
//! together with the static notches and the dynamic-notch band from the
//! settings.

use crate::prepare::Prepared;
use crate::prepare::prepare;
use openpid_core::analysis::{Analysis, AnalysisCtx, AnalysisError, Grid2D, Requirement};
use openpid_core::{ChannelId, Unit};
use openpid_dsp::Fft;
use serde::{Deserialize, Serialize};

/// Length of a segment, seconds.
pub const SEGMENT_S: f64 = 0.3;
/// Distance between the starts of two segments on a stretch that spans
/// [`HOP_MEDIUM_FROM_S`] or less, seconds.
pub const HOP_SHORT_S: f64 = 0.06;
/// Distance between segments on a stretch that spans more than
/// [`HOP_MEDIUM_FROM_S`] and at most [`HOP_LONG_FROM_S`], seconds.
pub const HOP_MEDIUM_S: f64 = 0.1;
/// Distance between segments on a stretch that spans more than
/// [`HOP_LONG_FROM_S`], seconds.
pub const HOP_LONG_S: f64 = 0.3;
/// The span of a stretch (from its first to its last sample) above which
/// the segments are [`HOP_MEDIUM_S`] apart, seconds. The reference tool was
/// seen with 0.06 s up to a stretch of 20 s, that one included, and with
/// 0.1 s from 20.5 s on (round 16).
pub const HOP_MEDIUM_FROM_S: f64 = 20.0;
/// The span of a stretch above which the segments are [`HOP_LONG_S`] apart,
/// seconds. The reference tool was seen with 0.1 s up to a stretch of 60 s,
/// that one included, and with 0.3 s from 61 s on (round 16).
pub const HOP_LONG_FROM_S: f64 = 60.0;
/// Percent of a segment's samples that must be valid for it to be used.
pub const MIN_VALID_PERCENT: usize = 90;
/// Number of throttle columns; column `j` (0-based) is drawn from `j` to
/// `j + 1` percent.
pub const COLUMNS: usize = 100;
/// The printed mean and peak count the rows of this frequency and up, Hz,
/// at every log rate. The web edition of the reference tool counts from a
/// tenth of the Nyquist frequency up, which is 100 Hz at 2 kHz only (50 Hz
/// at 1 kHz, 400 Hz at 8 kHz; round W3). The band is kept in hertz here,
/// so that logs of different rates compare (decision D-017 = B).
pub const BAND_FROM_HZ: f64 = 100.0;
/// The top of the frequency axis in the view below 100 Hz, Hz.
pub const LOW_VIEW_TOP_HZ: f64 = 100.0;
/// The two frequency limits of the view below 100 Hz by default, Hz: the
/// printed mean and peak of that view count the rows between them.
pub const FREQ_LIMS: (f64, f64) = (20.0, 60.0);
/// Standard deviation of the smoothing kernel, in cells along either axis.
pub const KERNEL_SIGMA: f64 = 4.0;
/// Value of the decibel matrix where there is nothing: a column without
/// segments, and everything outside the matrix for the smoothing.
pub const DB_FLOOR: f64 = -40.0;
/// Colour scale of the linear matrix, as the reference tool draws it.
pub const LINEAR_SCALE: (f64, f64) = (0.0, 0.5);
/// Colour scale of the decibel matrix, as the reference tool draws it.
pub const DB_SCALE: (f64, f64) = (DB_FLOOR, 10.0);
/// Smallest argument of the logarithm of a decibel (a bin that is exactly 0).
const LOG_FLOOR: f64 = 1e-300;

/// How strongly the matrix is smoothed: level `n` of 1 to 5 convolves it with
/// a Gaussian kernel of `5·n` taps along the throttle and `n` taps along the
/// frequency.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Smoothing {
    /// Level 1: 5 × 1 taps.
    Low,
    /// Level 2: 10 × 2 taps.
    LowMed,
    /// Level 3: 15 × 3 taps (the default).
    #[default]
    Medium,
    /// Level 4: 20 × 4 taps.
    MedHigh,
    /// Level 5: 25 × 5 taps.
    High,
}

impl Smoothing {
    /// Every level, weakest first.
    pub const ALL: [Smoothing; 5] = [
        Smoothing::Low,
        Smoothing::LowMed,
        Smoothing::Medium,
        Smoothing::MedHigh,
        Smoothing::High,
    ];

    /// The level as a number, 1 to 5.
    pub fn level(self) -> usize {
        match self {
            Smoothing::Low => 1,
            Smoothing::LowMed => 2,
            Smoothing::Medium => 3,
            Smoothing::MedHigh => 4,
            Smoothing::High => 5,
        }
    }

    /// The level of a number 1 to 5.
    pub fn from_level(level: usize) -> Option<Smoothing> {
        Smoothing::ALL.get(level.checked_sub(1)?).copied()
    }

    /// The name of the level: `low`, `low-med`, `medium`, `med-high`, `high`.
    pub fn name(self) -> &'static str {
        match self {
            Smoothing::Low => "low",
            Smoothing::LowMed => "low-med",
            Smoothing::Medium => "medium",
            Smoothing::MedHigh => "med-high",
            Smoothing::High => "high",
        }
    }

    /// A level by its name or its number.
    pub fn parse(text: &str) -> Option<Smoothing> {
        Smoothing::ALL
            .into_iter()
            .find(|s| s.name() == text)
            .or_else(|| Smoothing::from_level(text.parse().ok()?))
    }

    /// Taps of the kernel along the throttle and along the frequency.
    pub fn kernel_size(self) -> (usize, usize) {
        (5 * self.level(), self.level())
    }
}

/// Parameters of [`ThrottleHeatmap`]. A project saved before the map followed
/// the reference tool carries other fields here (segment length, throttle
/// window, box smoothing, frequency limit); they are ignored on loading.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default)]
pub struct ThrottleHeatmapParams {
    /// Channel to analyse.
    pub channel: ChannelId,
    /// Smoothing level of the matrices.
    pub smoothing: Smoothing,
}

impl Default for ThrottleHeatmapParams {
    fn default() -> Self {
        ThrottleHeatmapParams {
            channel: ChannelId::Gyro {
                axis: openpid_core::Axis::Roll,
                stage: openpid_core::GyroStage::Filtered,
            },
            smoothing: Smoothing::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
/// Motor speed per throttle column and the notch configuration, for drawing
/// over the map.
pub struct RpmOverlay {
    /// Per motor (index order), the median over the segments of every
    /// throttle column of their mean rpm; `None` where no segment fell in
    /// the column.
    pub motors: Vec<Vec<Option<f64>>>,
    /// Harmonics the firmware's RPM filter removes (3 when it has none configured).
    pub harmonics: u32,
    /// Lowest frequency the RPM filter acts on, Hz.
    pub rpm_min_hz: Option<f64>,
    /// Static gyro notches as (centre, cutoff), Hz.
    pub notches: Vec<(f64, f64)>,
    /// Dynamic notch band (min, max), Hz.
    pub dyn_notch_hz: Option<(f64, f64)>,
}

impl RpmOverlay {
    /// Frequency of harmonic `k` (1-based) of motor `motor` in throttle
    /// column `bin` (0-based), Hz.
    pub fn harmonic_hz(&self, motor: usize, k: u32, bin: usize) -> Option<f64> {
        let rpm = (*self.motors.get(motor)?.get(bin)?)?;
        Some(rpm / 60.0 * f64::from(k))
    }
}

/// The matrices before the smoothing: per throttle column the mean of the
/// spectra of its segments. Row-major, `z[row · COLUMNS + column]`.
#[derive(Debug, Clone, PartialEq)]
pub struct ColumnMeans {
    /// Unit symbol of the channel.
    pub unit: String,
    /// Sample rate used, Hz.
    pub fs: f64,
    /// Segment length in samples.
    pub nperseg: usize,
    /// Length of the transform: `nperseg` zero-padded to the next power of
    /// two.
    pub nfft: usize,
    /// Distance between the starts of two segments, samples.
    pub hop: usize,
    /// Number of segment positions in the epoch (used or not):
    /// `floor((n − nperseg) / hop) + 1`.
    pub positions: usize,
    /// Number of segments used (enough valid samples).
    pub segments: usize,
    /// Number of frequency rows: bins `0 … nfft / 2`, 0 Hz to half the rate.
    pub rows: usize,
    /// Number of segments in every column.
    pub counts: Vec<usize>,
    /// Mean of `|X| / L`; 0 in a column without segments.
    pub linear: Vec<f64>,
    /// Mean of `10·log10(2·|X|² / (L·fs))`, the power of 0 Hz and of half
    /// the rate halved; [`DB_FLOOR`] in a column without segments.
    pub db: Vec<f64>,
    /// Per motor and column, the median of the segments' mean rpm.
    pub motors: Vec<Vec<Option<f64>>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
/// Result of [`ThrottleHeatmap`].
pub struct ThrottleHeatmapOutput {
    /// Analysed channel.
    pub channel: ChannelId,
    /// Unit symbol of the channel.
    pub unit: String,
    /// Sample rate used.
    pub fs: f64,
    /// Segment length in samples.
    pub nperseg: usize,
    /// Length of the transform (`nperseg` zero-padded to a power of two).
    pub nfft: usize,
    /// Distance between the starts of two segments, samples.
    pub hop: usize,
    /// Number of segments used.
    pub segments: usize,
    /// Smoothing level of both grids.
    pub smoothing: Smoothing,
    /// Mean of `grid` over every column and the rows of [`BAND_FROM_HZ`] and
    /// up (the lowest frequencies are left out).
    pub mean: f64,
    /// Maximum of `grid` over the same cells.
    pub peak: f64,
    /// Mean of `grid_db` over the same cells.
    pub mean_db: f64,
    /// Maximum of `grid_db` over the same cells.
    pub peak_db: f64,
    /// Number of segments in every throttle column.
    pub counts: Vec<usize>,
    /// x = throttle (%, the middle of each column), y = frequency (Hz),
    /// z = the smoothed mean of `|X| / L`.
    pub grid: Grid2D,
    /// The same in decibels: the smoothed mean of `10·log10(2·|X|² / (L·fs))`.
    pub grid_db: Grid2D,
    /// Motor speeds per throttle column, when the log has motor rpm.
    pub overlay: Option<RpmOverlay>,
}

impl ThrottleHeatmapOutput {
    /// The grid of a view: the decibel one or the linear one.
    pub fn view(&self, db: bool) -> &Grid2D {
        if db { &self.grid_db } else { &self.grid }
    }

    /// `(mean, peak)` of a view, over the rows of [`BAND_FROM_HZ`] and up.
    pub fn mean_peak(&self, db: bool) -> (f64, f64) {
        if db {
            (self.mean_db, self.peak_db)
        } else {
            (self.mean, self.peak)
        }
    }

    /// `(mean, peak)` of a view over every column and the rows from `lo_hz`
    /// to `hi_hz`, both included: the printed numbers of the view below
    /// 100 Hz, between its two frequency limits.
    pub fn mean_peak_between(&self, db: bool, lo_hz: f64, hi_hz: f64) -> (f64, f64) {
        let grid = self.view(db);
        mean_peak(&grid.z, grid.x.len(), band_rows(&grid.y, lo_hz, hi_hz))
    }
}

/// Distance between the starts of two segments for a stretch that spans
/// `span_s` seconds from its first to its last sample, in seconds.
pub fn hop_seconds(span_s: f64) -> f64 {
    if span_s <= HOP_MEDIUM_FROM_S {
        HOP_SHORT_S
    } else if span_s <= HOP_LONG_FROM_S {
        HOP_MEDIUM_S
    } else {
        HOP_LONG_S
    }
}

/// Whether a segment of mean throttle `throttle` belongs to column `column`
/// (0-based, drawn at `column + 0.5` %): `column − 1 ≤ throttle < column + 2`,
/// three percent centred on the column.
pub fn in_column(throttle: f64, column: usize) -> bool {
    let j = column as f64;
    j - 1.0 <= throttle && throttle < j + 2.0
}

/// The columns (0-based) that hold a segment of mean throttle `throttle`:
/// at most three.
fn columns_of(throttle: f64) -> impl Iterator<Item = usize> {
    // j − 1 ≤ T < j + 2 holds for j in (T − 2, T + 1]
    let first = (throttle.floor() - 2.0).clamp(0.0, COLUMNS as f64) as usize;
    (first..(first + 4).min(COLUMNS)).filter(move |j| in_column(throttle, *j))
}

/// Symmetric Hann window of `n` samples: `0.5 − 0.5·cos(2π·i / (n − 1))`.
fn hann_symmetric(n: usize) -> Vec<f64> {
    let last = (n.max(2) - 1) as f64;
    (0..n)
        .map(|i| 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / last).cos())
        .collect()
}

/// The middle value of `v` (the upper one of an even number).
fn median(mut v: Vec<f64>) -> Option<f64> {
    if v.is_empty() {
        return None;
    }
    v.sort_by(f64::total_cmp);
    Some(v[v.len() / 2])
}

/// The spectrum of one segment: `|X| / L` and `10·log10(2·|X|² / (L·fs))`
/// per row, the power of the first and the last row (0 Hz and half the
/// rate) halved.
struct SegmentSpectrum {
    window: Vec<f64>,
    fft: Fft,
    fs: f64,
    buf: Vec<f64>,
    amp: Vec<f64>,
    dens: Vec<f64>,
}

impl SegmentSpectrum {
    fn new(nperseg: usize, nfft: usize, fs: f64) -> Self {
        let rows = nfft / 2 + 1;
        SegmentSpectrum {
            window: hann_symmetric(nperseg),
            fft: Fft::new(),
            fs,
            buf: vec![0.0; nfft],
            amp: vec![0.0; rows],
            dens: vec![0.0; rows],
        }
    }

    /// Fills `amp` and `dens` from the samples of one segment.
    fn compute(&mut self, x: &[f64]) {
        let len = self.window.len() as f64;
        // the samples through the window, zeros after them
        for (b, (v, w)) in self.buf.iter_mut().zip(x.iter().zip(&self.window)) {
            *b = v * w;
        }
        let spec = self.fft.rfft(&self.buf);
        let last = self.amp.len() - 1;
        for (b, c) in spec.iter().enumerate().take(self.amp.len()) {
            let power = c.norm_sqr();
            let half = if b == 0 || b == last { 0.5 } else { 1.0 };
            self.amp[b] = power.sqrt() / len;
            self.dens[b] = 10.0
                * (half * 2.0 * power / (len * self.fs))
                    .max(LOG_FLOOR)
                    .log10();
        }
    }
}

/// The running sums of the columns while the segments come in.
struct Accumulator {
    rows: usize,
    linear: Vec<f64>,
    db: Vec<f64>,
    counts: Vec<usize>,
}

impl Accumulator {
    fn new(rows: usize) -> Self {
        Accumulator {
            rows,
            linear: vec![0.0; COLUMNS * rows],
            db: vec![0.0; COLUMNS * rows],
            counts: vec![0; COLUMNS],
        }
    }

    /// Adds one segment's spectrum to every column of its throttle.
    fn add(&mut self, throttle: f64, spectrum: &SegmentSpectrum) {
        for ix in columns_of(throttle) {
            self.counts[ix] += 1;
            for b in 0..self.rows {
                self.linear[b * COLUMNS + ix] += spectrum.amp[b];
                self.db[b * COLUMNS + ix] += spectrum.dens[b];
            }
        }
    }

    /// The sums divided by the counts; [`DB_FLOOR`] in an empty column.
    fn finish(mut self) -> (Vec<f64>, Vec<f64>, Vec<usize>) {
        for (ix, count) in self.counts.iter().enumerate() {
            for b in 0..self.rows {
                let at = b * COLUMNS + ix;
                if *count > 0 {
                    self.linear[at] /= *count as f64;
                    self.db[at] /= *count as f64;
                } else {
                    self.db[at] = DB_FLOOR;
                }
            }
        }
        (self.linear, self.db, self.counts)
    }
}

/// The mean rpm of `motor` over `start..end`, when at least half of those
/// samples are valid.
fn mean_rpm(motor: &Prepared, start: usize, end: usize) -> Option<f64> {
    let (sum, count) = (start..end.min(motor.len()))
        .filter(|&i| motor.data.valid[i])
        .fold((0.0, 0usize), |(s, c), i| (s + motor.data.values[i], c + 1));
    (count * 2 >= end - start).then(|| sum / count as f64)
}

/// Per motor and column (0-based), the median of the mean rpm of the
/// segments in the column.
fn column_medians(rpms: &[Vec<Option<f64>>], throttles: &[f64]) -> Vec<Vec<Option<f64>>> {
    rpms.iter()
        .map(|per_segment| {
            (0..COLUMNS)
                .map(|column| {
                    median(
                        per_segment
                            .iter()
                            .zip(throttles)
                            .filter(|(_, th)| in_column(**th, column))
                            .filter_map(|(r, _)| *r)
                            .collect(),
                    )
                })
                .collect()
        })
        .collect()
}

/// The matrices of `channel` over the context's epoch before the smoothing.
pub fn column_means(
    ctx: &AnalysisCtx<'_>,
    channel: &ChannelId,
) -> Result<ColumnMeans, AnalysisError> {
    let sig = prepare(ctx, channel, None)?;
    let thr = prepare(ctx, &ChannelId::Throttle, Some(&Unit::Percent))?;
    let motors: Vec<Prepared> = (0..16u8)
        .map_while(|idx| prepare(ctx, &ChannelId::MotorRpm { idx }, None).ok())
        .collect();
    let fs = sig.fs;
    let nperseg = ((SEGMENT_S * fs).round() as usize).max(4);
    let nfft = nperseg.next_power_of_two();
    let rows = nfft / 2 + 1;
    let x = sig.filled();
    let t = thr.filled();
    let n = x.len().min(t.len());
    if n < nperseg {
        return Err(AnalysisError::NotEnoughData(format!(
            "{n} samples, a segment needs {nperseg}"
        )));
    }
    // an epoch holds the samples at both of its ends: 1 … 21 s at 2 kHz are
    // 40 001 samples, a span of 20 s
    let hop = ((hop_seconds((n - 1) as f64 / fs) * fs).round() as usize).max(1);
    // the last segment that fits is taken
    let positions = (n - nperseg) / hop + 1;
    let mut spectrum = SegmentSpectrum::new(nperseg, nfft, fs);
    let mut sums = Accumulator::new(rows);
    // per used segment: its mean throttle and the mean rpm of every motor
    let mut throttles: Vec<f64> = Vec::new();
    let mut rpms: Vec<Vec<Option<f64>>> = vec![Vec::new(); motors.len()];
    for k in 0..positions {
        let (start, end) = (k * hop, k * hop + nperseg);
        let valid = sig.data.valid[start..end].iter().filter(|v| **v).count();
        if valid * 100 < nperseg * MIN_VALID_PERCENT {
            continue;
        }
        spectrum.compute(&x[start..end]);
        let throttle = t[start..end].iter().sum::<f64>() / nperseg as f64;
        sums.add(throttle, &spectrum);
        throttles.push(throttle);
        for (m, motor) in motors.iter().enumerate() {
            rpms[m].push(mean_rpm(motor, start, end));
        }
    }
    if throttles.is_empty() {
        return Err(AnalysisError::NotEnoughData(
            "no complete segment in the epoch".into(),
        ));
    }
    let (linear, db, counts) = sums.finish();
    Ok(ColumnMeans {
        unit: sig.unit.to_string(),
        fs,
        nperseg,
        nfft,
        hop,
        positions,
        segments: throttles.len(),
        rows,
        counts,
        linear,
        db,
        motors: column_medians(&rpms, &throttles),
    })
}

/// The taps of the smoothing kernel along one axis: a Gaussian of
/// [`KERNEL_SIGMA`] centred on `(size − 1) / 2`, summing to 1. The kernel of
/// the matrix is the product of the taps of its two axes.
pub fn kernel_taps(size: usize) -> Vec<f64> {
    let centre = (size as f64 - 1.0) / 2.0;
    let raw: Vec<f64> = (0..size)
        .map(|i| (-(i as f64 - centre).powi(2) / (2.0 * KERNEL_SIGMA * KERNEL_SIGMA)).exp())
        .collect();
    let sum: f64 = raw.iter().sum();
    raw.into_iter().map(|v| v / sum).collect()
}

/// `z` (row-major, `nx` columns × `ny` rows) convolved with `taps` along the
/// columns (`along_x`) or along the rows, zeros outside:
/// `out[p] = Σ taps[t] · z[p + o − t]`, where `o` is `(size − 1) / 2`, and
/// one more for an even number of taps.
fn convolve_axis(z: &[f64], nx: usize, ny: usize, taps: &[f64], along_x: bool) -> Vec<f64> {
    let size = taps.len();
    let offset = (size - 1) / 2 + usize::from(size.is_multiple_of(2));
    let (len, stride, lines, line_stride) = if along_x {
        (nx, 1, ny, nx)
    } else {
        (ny, nx, nx, 1)
    };
    let mut out = vec![0.0; z.len()];
    for line in 0..lines {
        let base = line * line_stride;
        for p in 0..len {
            // q = p + offset − t inside 0..len
            let first = (p + offset + 1).saturating_sub(len);
            let last = (p + offset).min(size - 1);
            let mut sum = 0.0;
            for (t, tap) in taps.iter().enumerate().take(last + 1).skip(first) {
                sum += tap * z[base + (p + offset - t) * stride];
            }
            out[base + p * stride] = sum;
        }
    }
    out
}

/// `z` (row-major, `nx` throttle columns × `ny` frequency rows) smoothed at
/// `level`, with `outside` as the value beyond the edges of the matrix.
///
/// # Panics
/// Panics if `z.len() != nx * ny`.
pub fn smooth(z: &[f64], nx: usize, ny: usize, level: Smoothing, outside: f64) -> Vec<f64> {
    assert_eq!(z.len(), nx * ny, "matrix size");
    let (along_throttle, along_frequency) = level.kernel_size();
    let shifted: Vec<f64> = z.iter().map(|v| v - outside).collect();
    let once = convolve_axis(&shifted, nx, ny, &kernel_taps(along_throttle), true);
    convolve_axis(&once, nx, ny, &kernel_taps(along_frequency), false)
        .into_iter()
        .map(|v| v + outside)
        .collect()
}

/// The rows of a frequency axis `y` (ascending, Hz) from `lo_hz` to `hi_hz`,
/// both included.
pub fn band_rows(y: &[f64], lo_hz: f64, hi_hz: f64) -> std::ops::Range<usize> {
    let first = y.partition_point(|f| *f < lo_hz);
    let end = y.partition_point(|f| *f <= hi_hz);
    first..end.max(first)
}

/// `(mean, peak)` of a matrix (row-major, `nx` columns) over every column
/// and the rows `rows`; `(0, 0)` when that holds no cell.
pub fn mean_peak(z: &[f64], nx: usize, rows: std::ops::Range<usize>) -> (f64, f64) {
    let cells = z
        .get(rows.start * nx..(rows.end * nx).min(z.len()))
        .unwrap_or_default();
    if cells.is_empty() {
        return (0.0, 0.0);
    }
    (
        cells.iter().sum::<f64>() / cells.len() as f64,
        cells.iter().copied().fold(f64::NEG_INFINITY, f64::max),
    )
}

#[derive(Debug, Default, Clone, Copy)]
/// Frequency × throttle map of one channel.
pub struct ThrottleHeatmap;

impl Analysis for ThrottleHeatmap {
    type Params = ThrottleHeatmapParams;
    type Output = ThrottleHeatmapOutput;

    fn id(&self) -> &'static str {
        "throttle-heatmap"
    }

    fn requires(&self) -> Vec<Requirement> {
        vec![Requirement::Channel(ChannelId::Throttle)]
    }

    fn run(
        &self,
        ctx: &AnalysisCtx<'_>,
        p: &ThrottleHeatmapParams,
    ) -> Result<ThrottleHeatmapOutput, AnalysisError> {
        let columns = column_means(ctx, &p.channel)?;
        let rows = columns.rows;
        let linear = smooth(&columns.linear, COLUMNS, rows, p.smoothing, 0.0);
        let db = smooth(&columns.db, COLUMNS, rows, p.smoothing, DB_FLOOR);
        let x: Vec<f64> = (0..COLUMNS).map(|c| c as f64 + 0.5).collect();
        let y: Vec<f64> = (0..rows)
            .map(|b| b as f64 * columns.fs / columns.nfft as f64)
            .collect();
        let band = band_rows(&y, BAND_FROM_HZ, f64::INFINITY);
        let (mean, peak) = mean_peak(&linear, COLUMNS, band.clone());
        let (mean_db, peak_db) = mean_peak(&db, COLUMNS, band);
        let grid = |z: Vec<f64>, z_label: String| Grid2D {
            x: x.clone(),
            y: y.clone(),
            z,
            x_label: "throttle (%)".into(),
            y_label: "frequency (Hz)".into(),
            z_label,
        };
        let overlay = (!columns.motors.is_empty()).then(|| {
            let chain = &ctx.session.settings.gyro_filters;
            RpmOverlay {
                motors: columns.motors.clone(),
                harmonics: chain.rpm_notch.as_ref().map_or(3, |r| r.harmonics.max(1)),
                rpm_min_hz: chain.rpm_notch.as_ref().map(|r| r.min_hz),
                notches: chain
                    .notches
                    .iter()
                    .filter(|n| n.center_hz > 0.0)
                    .map(|n| (n.center_hz, n.cutoff_hz))
                    .collect(),
                dyn_notch_hz: chain
                    .dyn_notch
                    .filter(|d| d.max_hz > d.min_hz)
                    .map(|d| (d.min_hz, d.max_hz)),
            }
        });
        Ok(ThrottleHeatmapOutput {
            channel: p.channel.clone(),
            fs: columns.fs,
            nperseg: columns.nperseg,
            nfft: columns.nfft,
            hop: columns.hop,
            segments: columns.segments,
            smoothing: p.smoothing,
            mean,
            peak,
            mean_db,
            peak_db,
            counts: columns.counts,
            grid: grid(linear, format!("|X| / L ({})", columns.unit)),
            grid_db: grid(db, "10·log10(2·|X|² / (L·fs)) (dB)".into()),
            unit: columns.unit,
            overlay,
        })
    }
}

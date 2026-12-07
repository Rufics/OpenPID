//! Smoothing helpers used for display-oriented post-processing.

/// Centred moving average of odd width `w` (like MATLAB `smooth(x, w)`):
/// near the edges the window shrinks symmetrically.
pub fn moving_average(x: &[f64], w: usize) -> Vec<f64> {
    let n = x.len();
    if n == 0 || w <= 1 {
        return x.to_vec();
    }
    let half = (w - 1) / 2;
    (0..n)
        .map(|i| {
            let r = half.min(i).min(n - 1 - i);
            let s: f64 = x[i - r..=i + r].iter().sum();
            s / (2 * r + 1) as f64
        })
        .collect()
}

/// A centred moving average cut at the ends of the series, the line
/// smoothing of the Log viewer (D-011, as the reference tool's web edition
/// 1.0 smooths its main window, D-015).
///
/// Sample `i` becomes the mean of the samples from `i − half` to
/// `i + half` that exist and are valid: near an end of the series the
/// window is cut there, lopsided and shorter (unlike [`moving_average`],
/// which shrinks it symmetrically). On a ramp `0, 1, 2, …` of `n` samples a
/// width of 21 gives 5 for the first sample (the mean of samples 0 … 10) and
/// `n − 6` for the last. A sample that is not valid (or not finite) takes
/// no part in any mean and keeps its value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CutMovingAverage {
    half: usize,
}

impl CutMovingAverage {
    /// A moving average over `width` samples: `half = width / 2` on each
    /// side, so an even width counts as the next odd one, and a width below
    /// two smooths nothing.
    pub const fn new(width: usize) -> Self {
        CutMovingAverage { half: width / 2 }
    }

    /// The width of a window away from the ends, `2·half + 1` samples (1: none).
    pub const fn width(self) -> usize {
        2 * self.half + 1
    }

    /// Samples on each side of a window away from the ends.
    pub const fn half(self) -> usize {
        self.half
    }

    /// The smoothed values of the samples `from..to` of `y` (clamped to the
    /// series), using the samples around that range as far as the windows
    /// reach. `valid(i)` says whether sample `i` is valid; an invalid sample
    /// keeps its value and stays invalid for the caller.
    pub fn smooth_range(
        self,
        y: &[f64],
        valid: impl Fn(usize) -> bool,
        from: usize,
        to: usize,
    ) -> Vec<f64> {
        let n = y.len();
        let to = to.min(n);
        let from = from.min(to);
        let h = self.half;
        if h == 0 {
            return y[from..to].to_vec();
        }
        let takes = |j: usize, v: f64| v.is_finite() && valid(j);
        // running sums of the samples that take part, and their count, from
        // `base`: the mean over `lo..hi` is a difference of two of each
        let base = from.saturating_sub(h);
        let top = (to + h).min(n);
        let mut sum = Vec::with_capacity(top - base + 1);
        let mut count = Vec::with_capacity(top - base + 1);
        let (mut s, mut c) = (0.0f64, 0usize);
        sum.push(s);
        count.push(c);
        for (j, &v) in y.iter().enumerate().take(top).skip(base) {
            if takes(j, v) {
                s += v;
                c += 1;
            }
            sum.push(s);
            count.push(c);
        }
        (from..to)
            .map(|i| {
                if !takes(i, y[i]) {
                    return y[i];
                }
                let lo = i.saturating_sub(h) - base;
                let hi = (i + h + 1).min(n) - base;
                (sum[hi] - sum[lo]) / (count[hi] - count[lo]) as f64
            })
            .collect()
    }

    /// The smoothed value of sample `i`, or `None` when it is not valid.
    pub fn at(self, y: &[f64], valid: impl Fn(usize) -> bool, i: usize) -> Option<f64> {
        if i >= y.len() || !valid(i) {
            return None;
        }
        self.smooth_range(y, valid, i, i + 1).first().copied()
    }
}

/// 2-D box filter of size `wy × wx` (odd sizes) with zero padding, row-major
/// `z[iy * nx + ix]`; equivalent to MATLAB `filter2(fspecial("average", [wy wx]), z)`.
///
/// # Panics
/// Panics if `z.len() != nx * ny`.
pub fn box_filter_2d(z: &[f64], nx: usize, ny: usize, wx: usize, wy: usize) -> Vec<f64> {
    assert_eq!(z.len(), nx * ny);
    let (wx, wy) = (wx.max(1) | 1, wy.max(1) | 1);
    let (hx, hy) = ((wx - 1) / 2, (wy - 1) / 2);
    let norm = 1.0 / (wx * wy) as f64;
    // separable: rows then columns, zeros outside
    let mut tmp = vec![0.0; nx * ny];
    for iy in 0..ny {
        for ix in 0..nx {
            let lo = ix.saturating_sub(hx);
            let hi = (ix + hx).min(nx - 1);
            tmp[iy * nx + ix] = z[iy * nx + lo..=iy * nx + hi].iter().sum();
        }
    }
    let mut out = vec![0.0; nx * ny];
    for ix in 0..nx {
        for iy in 0..ny {
            let lo = iy.saturating_sub(hy);
            let hi = (iy + hy).min(ny - 1);
            let s: f64 = (lo..=hi).map(|y| tmp[y * nx + ix]).sum();
            out[iy * nx + ix] = s * norm;
        }
    }
    out
}

/// The tricube weight at a distance of `d` window half-widths.
fn tricube(d: f64) -> f64 {
    let d = d.abs().min(1.0);
    (1.0 - d * d * d).powi(3)
}

/// `values` smoothed by a local regression over `window` points (LOWESS of
/// degree one on an even grid): at every point the value of the line fitted
/// to the `window` nearest points, the weights tricube and scaled so that
/// the farthest of those points weighs nothing. Away from the ends the
/// window is centred and the fit is a weighted mean; at an end the window
/// stays inside the data and the line carries the slope into the end.
///
/// An even `window` counts as the next odd one. A `window` below three, or
/// values shorter than the window, come back unchanged.
pub fn local_line(values: &[f64], window: usize) -> Vec<f64> {
    let n = values.len();
    let window = window | 1;
    if window < 3 || n < window {
        return values.to_vec();
    }
    let half = window / 2;
    let kernel: Vec<f64> = (0..window)
        .map(|j| tricube((j as f64 - half as f64) / half as f64))
        .collect();
    let total: f64 = kernel.iter().sum();
    let mut out = vec![0.0; n];
    for (i, value) in out.iter_mut().enumerate().take(n - half).skip(half) {
        let slice = &values[i - half..=i + half];
        *value = slice.iter().zip(&kernel).map(|(v, w)| v * w).sum::<f64>() / total;
    }
    let mut end = |i: usize| {
        let first = i.saturating_sub(half).min(n - window);
        let reach = (i - first).max(first + window - 1 - i) as f64;
        // weighted least squares of v = a + b·(j − i): `a` is the value at i
        let (mut sw, mut sx, mut sxx, mut sv, mut sxv) = (0.0, 0.0, 0.0, 0.0, 0.0);
        for (j, v) in values.iter().enumerate().skip(first).take(window) {
            let x = j as f64 - i as f64;
            let w = tricube(x / reach);
            sw += w;
            sx += w * x;
            sxx += w * x * x;
            sv += w * v;
            sxv += w * x * v;
        }
        let det = sw * sxx - sx * sx;
        out[i] = if det.abs() > f64::EPSILON * sw * sxx {
            (sxx * sv - sx * sxv) / det
        } else {
            sv / sw
        };
    };
    for i in (0..half).chain(n - half..n) {
        end(i);
    }
    out
}

/// Centred moving average over `w` points whose window is cut at the ends:
/// at every point the mean of the values from `w/2` before it to `w/2`
/// after it, over the points that exist, so near an end the window is
/// lopsided and holds fewer points (unlike [`moving_average`], which shrinks
/// it symmetrically). An even `w` counts as the next odd one; a `w` below
/// two leaves the values as they are.
pub fn moving_average_cut(x: &[f64], w: usize) -> Vec<f64> {
    let n = x.len();
    let half = w / 2;
    if n == 0 || half == 0 {
        return x.to_vec();
    }
    // running sums: the mean of x[lo..hi] is (sum[hi] − sum[lo]) / (hi − lo)
    let mut sum = Vec::with_capacity(n + 1);
    sum.push(0.0);
    let mut total = 0.0;
    for v in x {
        total += v;
        sum.push(total);
    }
    (0..n)
        .map(|i| {
            let lo = i.saturating_sub(half);
            let hi = (i + half + 1).min(n);
            (sum[hi] - sum[lo]) / (hi - lo) as f64
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn averages() {
        assert_eq!(
            moving_average(&[1.0, 2.0, 3.0, 4.0, 5.0], 3),
            vec![1.0, 2.0, 3.0, 4.0, 5.0]
        );
        assert_eq!(moving_average(&[0.0, 3.0, 0.0], 3), vec![0.0, 1.0, 0.0]);
        let z = [0.0, 0.0, 0.0, 0.0, 9.0, 0.0, 0.0, 0.0, 0.0];
        let f = box_filter_2d(&z, 3, 3, 3, 3);
        assert!(f.iter().all(|v| (v - 1.0).abs() < 1e-12));
    }

    fn all(_: usize) -> bool {
        true
    }

    /// The four levels of the reference tool's web edition, 2, 5, 10 and 20,
    /// and their widths, `2·floor(S/2) + 1` samples.
    const LEVELS: [(usize, usize); 4] = [(2, 3), (5, 5), (10, 11), (20, 21)];

    #[test]
    fn a_one_sample_pulse_spreads_over_the_width() {
        // 500 deg/s for one sample, as the web edition draws it: 166.667,
        // 100, 45.455 and 23.810 over 3, 5, 11 and 21 samples
        let want = [166.667, 100.0, 45.455, 23.810];
        for ((level, width), height) in LEVELS.into_iter().zip(want) {
            let s = CutMovingAverage::new(level);
            assert_eq!(s.width(), width);
            let mut y = vec![0.0; 200];
            y[100] = 500.0;
            let out = s.smooth_range(&y, all, 0, y.len());
            for (i, v) in out.iter().enumerate() {
                let inside = i.abs_diff(100) <= s.half();
                let w = if inside { 500.0 / width as f64 } else { 0.0 };
                assert!((v - w).abs() < 1e-12, "{level}, {i}: {v}");
            }
            assert!((out[100] - height).abs() < 5e-4, "{level}: {}", out[100]);
            // the area is kept
            let area: f64 = out.iter().sum();
            assert!((area - 500.0).abs() < 1e-9);
        }
    }

    #[test]
    fn the_window_is_cut_at_the_ends() {
        // a ramp of 7000 samples: at level 20 the web edition draws 5 first
        // (the mean of samples 0 … 10) and 6994 last (6989 … 6999)
        let y: Vec<f64> = (0..7000).map(f64::from).collect();
        let s = CutMovingAverage::new(20);
        let out = s.smooth_range(&y, all, 0, y.len());
        assert_eq!((out[0], out[6999]), (5.0, 6994.0));
        // a ramp passes unchanged where the window is whole
        for (i, v) in out.iter().enumerate().skip(10).take(6980) {
            assert!((v - i as f64).abs() < 1e-9, "{i}: {v}");
        }
        // every level: the first samples average 0 … i + half
        for (level, width) in LEVELS {
            let s = CutMovingAverage::new(level);
            let h = (width - 1) / 2;
            let out = s.smooth_range(&y, all, 0, y.len());
            for i in 0..h {
                let first = (i + h) as f64 / 2.0;
                let last = 6999.0 - first;
                assert!((out[i] - first).abs() < 1e-9, "{level}, {i}: {}", out[i]);
                assert!((out[6999 - i] - last).abs() < 1e-9, "{level}, {i}");
            }
        }
        // the same at the ends of a short series
        let s = CutMovingAverage::new(5);
        let x = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0];
        assert_eq!(
            s.smooth_range(&x, all, 0, 7),
            [2.0, 2.5, 3.0, 4.0, 5.0, 5.5, 6.0]
        );
        // a window wider than the series: every sample is the mean of all
        let wide = CutMovingAverage::new(101).smooth_range(&[0.0, 3.0, 9.0], all, 0, 3);
        assert!(wide.iter().all(|v| (v - 4.0).abs() < 1e-12), "{wide:?}");
    }

    #[test]
    fn a_part_of_the_series_gives_the_values_of_the_whole() {
        let y: Vec<f64> = (0..300)
            .map(|i| (f64::from(i) / 7.0).sin() * 40.0)
            .collect();
        for (level, _) in LEVELS {
            let s = CutMovingAverage::new(level);
            let whole = s.smooth_range(&y, all, 0, y.len());
            for (from, to) in [(0, 4), (3, 37), (150, 160), (290, 300), (295, 400)] {
                let part = s.smooth_range(&y, all, from, to);
                assert_eq!(part.len(), to.min(300) - from);
                for (k, v) in part.iter().enumerate() {
                    assert!((v - whole[from + k]).abs() < 1e-12);
                }
            }
            assert_eq!(s.at(&y, all, 0), Some(whole[0]));
            assert_eq!(s.at(&y, all, 299), Some(whole[299]));
            assert_eq!(s.at(&y, all, 300), None);
            // ranges beyond the series are clamped
            assert!(s.smooth_range(&y, all, 300, 310).is_empty());
            assert!(s.smooth_range(&y, all, 5, 3).is_empty());
        }
        assert_eq!(
            CutMovingAverage::new(10).smooth_range(&[5.0], all, 0, 1),
            [5.0]
        );
    }

    #[test]
    fn invalid_samples_take_no_part_and_stay() {
        let s = CutMovingAverage::new(10);
        // a line with a wild invalid sample and a NaN in the middle
        let mut y: Vec<f64> = (0..100).map(|i| 2.0 * f64::from(i)).collect();
        y[50] = 1.0e6;
        y[70] = f64::NAN;
        let valid = |i: usize| i != 50;
        let out = s.smooth_range(&y, valid, 0, y.len());
        assert_eq!(out[50], 1.0e6, "kept as it is");
        assert!(out[70].is_nan(), "kept as it is");
        // a window that holds one of them takes the mean of the others:
        // samples 40 … 49 for sample 45, 60 … 69 for sample 65
        assert!((out[45] - 89.0).abs() < 1e-9, "{}", out[45]);
        assert!((out[65] - 129.0).abs() < 1e-9, "{}", out[65]);
        // elsewhere a line passes unchanged
        for i in [5, 20, 30, 39, 61, 64, 76, 94] {
            assert!((out[i] - 2.0 * i as f64).abs() < 1e-9, "{i}: {}", out[i]);
        }
        assert_eq!(s.at(&y, valid, 50), None);
        // one valid sample in reach: its own value
        let y = [0.0, 4.0, 9.0, 6.0];
        let out = s.smooth_range(&y, |i| i == 2, 0, 4);
        assert_eq!(out, y);
        let out = s.smooth_range(&y, |i| i == 1 || i == 3, 0, 4);
        assert_eq!(out, [0.0, 5.0, 9.0, 5.0]);
    }

    #[test]
    fn off_returns_the_input() {
        let y = [1.0, -2.0, 7.5, 3.0];
        for width in [0, 1] {
            let s = CutMovingAverage::new(width);
            assert_eq!((s.width(), s.half()), (1, 0));
            assert_eq!(s.smooth_range(&y, all, 0, 4), y);
            assert_eq!(s.smooth_range(&y, all, 1, 3), [-2.0, 7.5]);
            assert_eq!(s.at(&y, all, 2), Some(7.5));
        }
        // an even width counts as the next odd one
        assert_eq!(CutMovingAverage::new(2).width(), 3);
        assert_eq!(CutMovingAverage::new(10), CutMovingAverage::new(11));
    }

    #[test]
    fn smoothing_takes_out_noise() {
        // white-ish noise around a slow tone: the residual shrinks with the width
        let mut seed = 1u64;
        let y: Vec<f64> = (0..4000)
            .map(|i| {
                seed = seed
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                let noise = (seed >> 11) as f64 / (1u64 << 53) as f64 - 0.5;
                (f64::from(i) / 500.0).sin() + noise
            })
            .collect();
        let mut last = f64::INFINITY;
        for (level, _) in LEVELS {
            let out = CutMovingAverage::new(level).smooth_range(&y, all, 0, y.len());
            let err: f64 = out
                .iter()
                .enumerate()
                .map(|(i, v)| (v - (i as f64 / 500.0).sin()).powi(2))
                .sum();
            assert!(err < last, "{level}: {err} vs {last}");
            last = err;
        }
    }

    #[test]
    fn local_line_leaves_a_line_as_it_is_ends_included() {
        let line: Vec<f64> = (0..400).map(|i| 3.0 - 0.25 * f64::from(i)).collect();
        for window in [5, 35, 121, 285] {
            for (got, want) in local_line(&line, window).iter().zip(&line) {
                assert!((got - want).abs() < 1.0e-9, "window {window}");
            }
        }
        // too short for the window, or no window: unchanged
        assert_eq!(local_line(&line[..100], 121), line[..100]);
        assert_eq!(local_line(&line, 1), line);
        // an even window is the next odd one
        assert_eq!(local_line(&line, 34), local_line(&line, 35));
    }

    #[test]
    fn local_line_spreads_a_point_as_the_tricube() {
        let mut x = vec![0.0; 301];
        x[150] = 1.0;
        let s = local_line(&x, 121);
        assert!((s.iter().sum::<f64>() - 1.0).abs() < 1.0e-12);
        // the weight is zero 60 points away and symmetric
        assert!(s[90].abs() < 1.0e-15 && s[210].abs() < 1.0e-15);
        assert!(s[91] > 0.0 && (s[91] - s[209]).abs() < 1.0e-15);
        let peak = s[150];
        assert!((s[180] / peak - tricube(0.5)).abs() < 1.0e-12);
        assert!((peak - 0.014_400).abs() < 1.0e-5, "{peak}");
    }

    #[test]
    fn local_line_follows_a_slope_into_the_end() {
        // a step far from the start: the first points are a line through
        // level values, so they stay level; a mean cut at the end would too,
        // but a ramp at the very start is kept where a cut mean would bend it
        let ramp: Vec<f64> = (0..200)
            .map(|i| if i < 60 { f64::from(i) } else { 60.0 })
            .collect();
        let s = local_line(&ramp, 41);
        assert!(
            s[0].abs() < 1.0e-9 && (s[10] - 10.0).abs() < 1.0e-9,
            "{} {}",
            s[0],
            s[10]
        );
    }

    #[test]
    fn moving_average_cut_is_the_mean_of_the_points_that_exist() {
        let x = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0];
        // inside: the centred mean of five points; at the ends fewer of them
        let s = moving_average_cut(&x, 5);
        let want = [2.0, 2.5, 3.0, 4.0, 5.0, 5.5, 6.0];
        for (got, want) in s.iter().zip(want) {
            assert!((got - want).abs() < 1.0e-12, "{s:?}");
        }
        // an even width is the next odd one; one or none leaves the values
        assert_eq!(moving_average_cut(&x, 4), s);
        assert_eq!(moving_average_cut(&x, 1), x);
        assert_eq!(moving_average_cut(&x, 0), x);
        assert!(moving_average_cut(&[], 5).is_empty());
        // a window wider than the values: every point is a mean of what exists
        let wide = moving_average_cut(&[0.0, 3.0, 9.0], 101);
        assert!(wide.iter().all(|v| (v - 4.0).abs() < 1.0e-12), "{wide:?}");
    }

    #[test]
    fn moving_average_cut_spreads_a_point_evenly_and_keeps_a_level() {
        let mut x = vec![0.0; 1001];
        x[500] = 151.0;
        let s = moving_average_cut(&x, 151);
        for (i, v) in s.iter().enumerate() {
            let want = if (425..=575).contains(&i) { 1.0 } else { 0.0 };
            assert!((v - want).abs() < 1.0e-12, "{i}: {v}");
        }
        // a level stays the level up to the very ends
        let level = vec![-37.5; 2000];
        assert!(
            moving_average_cut(&level, 601)
                .iter()
                .all(|v| (v + 37.5).abs() < 1.0e-9)
        );
        // the first point is the mean of itself and the half window after it
        let ramp: Vec<f64> = (0..400).map(f64::from).collect();
        let r = moving_average_cut(&ramp, 51);
        assert!((r[0] - 12.5).abs() < 1.0e-9 && (r[399] - 386.5).abs() < 1.0e-9);
        assert!((r[200] - 200.0).abs() < 1.0e-9);
    }
}

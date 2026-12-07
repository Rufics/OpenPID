# The web edition 1.0 of the reference tool

Part of #166. On 2026-11-27 the owner gave access to the web edition of the
reference tool (header "version 1.0"). From then on OpenPID is calibrated
against it (decision D-015 = A of [DECISIONS.md](DECISIONS.md)); the rules
found for version 0.94 in the other documents of this folder stay as
history.

The web edition runs in the browser: a log is decoded and analysed on the
page, nothing is sent to a server, and every plot is drawn by a plotting
library whose traces hold the numbers. A run reads those numbers directly,
to the precision of a 32-bit float, instead of vector copies and pictures.
The rules below were found from those numbers on probe logs only; no code
of the reference tool was read.

## Round W1 (2026-11-27): exploration

Four logs of round 17 (`e1-spec-1k`, `e3-step-2k`, `e5-maps-2k`,
`e6-view-2k`), loaded in the owner's browser by a local session; every
window at its defaults, every list, the four smoothing levels of the
spectrum and the five window lengths of the step response. 30 pictures and
110 plots as numbers. All seven windows are open on the owner's account.

### The stretch

Every analysis takes the samples from `fs` to `fs·(T − 1)`, both ends
included (`fs·(T − 2) + 1` samples of a log of `n = fs·T`): time 0 is the
first sample, and one second is left out at each end. Version 0.94 started
two samples later and took two samples fewer.

### What is the same as in version 0.94

| Window | The same |
|---|---|
| Spectrum | the level `10·log10(2·|X|²/(fs·n))` through a symmetric Hann window, 0 Hz and the Nyquist bin undoubled; nothing removed from the signal |
| Freq × time | segments of 600 samples (0.3 s at 2 kHz) through a Hann window, a power density in dB, −30 … 10 dB; which segment each of the first columns holds |
| Freq × throttle | segments of 600 samples every 0.1 s, amplitude `|X|/600`, the throttle of a segment the mean of `setpoint[3]`, the same Gaussian smoothing (15 × 3 cells, σ 4) |
| Filter simulator | every curve of the default set to 10⁻¹³: first-order low-pass, the notch at 8 kHz, magnitude, delay, phase, step |
| Step response | windows a fortieth of their length apart; Peak the highest value of the mean curve before 150 ms (D-003) |
| Main window | the motors as the logged number over 20 (D-008 kept OpenPID's percent); the throttle from `setpoint[3]` |

### What changed

| Window | Web edition 1.0 | Found to |
|---|---|---|
| Spectrum | the stretch above, zero-padded to the next power of two (32 768 points for 24 001 samples); smoothing a moving average of the dB values over 51, 151, 301 and 601 points ("Low", "Medium", "High", "Max"), over the points that exist at the ends; four levels where 0.94 had five | all 24 curves to 2.4·10⁻⁶ dB |
| Freq × time | segments zero-padded to 1 024 points (513 rows); 0.03 s between columns at the default "Max" of its time list (0.94: 0.15 s); "Medium" of its frequency list a moving average of 5 rows of dB, cut at both ends | every cell to the 0.0005 dB of the file |
| Freq × throttle | segments zero-padded to 1 024; the column of throttle `j` averages the segments within 1.5 % of `j + 0.5` (0.94: (T − 1, T + 1]); the last segment that fits is kept; mean and peak printed over rows 50 … 511 (52 … 512 fits as well) | six maps to 5·10⁻⁶ and the twelve printed numbers to their digits |
| Filter simulator | the delays printed at 25 Hz (0.94: at the lowest frequency, 1 Hz): 0.6339 ms for a first-order low-pass at 250 Hz where 0.94 printed 0.63662 | every printed number |
| Main window | time from the first sample; the smoothing list "Off, 2, 5, 10, 20" | — |
| Spectrum, a new column | "Motor Noise (dB)" at the first three motor harmonics, ±20 Hz, from 0.3 s segments every 0.15 s and an estimate of the motor speed | not identified |

### Not settled

- **Step response**: the web edition keeps other windows than 0.94 (469,
  462, 460 at 2 s against 476, 471, 465), at 1 s more of them; its mean
  curve differs by 0.003 … 0.006 at most and Peak by up to 0.0016. Which
  windows it keeps, and how a window's response is computed exactly, were
  not found from the mean curves alone.
- The motor noise column, the short-log rule, other log rates and the other
  smoothing levels of both maps were not asked yet.

### OpenPID against it

OpenPID as decided for 0.94 differs from the web edition by 0.23 … 0.35 dB
in the median of a spectrum (up to 1.6 dB below 100 Hz, 2 … 3 dB over the
full range), 0.27 dB on the map against time (tones 1.1 dB lower without the
padding), 1.5 … 2 % on the printed numbers of the throttle map, and in the
filter simulator's printed delays. Decision D-015 moves OpenPID to the web
edition's rules.

## Round W2 (2026-11-27): the rules

Sixteen logs of earlier rounds (spectrum at 1, 2, 4 and 8 kHz, logs of 10
and 11 s, the step response plants of round 4 and the windows of round 18,
both maps at every level of their lists, a log of 61 s, every channel of
`i1-chan-2k`, a log with motor speeds), the filter simulator at five
settings and the main window's smoothing on one-sample pulses. 114
pictures and 820 plots as numbers; the step response with every accepted
window's trace ("Raw"). Every rule below reproduces the web edition's
numbers to the precision of a 32-bit float unless it says otherwise.

### The stretch

The samples `i` with `In ≤ i/fs ≤ Out`, time counted from the first sample:
from `ceil(In·fs)` to `floor(Out·fs)`. By default `In` = 1 s and
`Out` = T − 1 s: samples `fs … fs·(T − 1)`. The same at 1, 2, 4 and 8 kHz
and on logs of 10 and 11 s: there is no rule that takes a short log whole.
Moving In and Out moves every analysis at once.

### Step response

- Windows of `W = window·fs` samples, `W/40` apart, from the stretch's
  first sample, while a window fits.
- Per window: setpoint and filtered gyro through a symmetric Hann window,
  200 zeros after them (`M = W + 200`), **zero-padded further to the next
  power of two**; both transforms over `M`; `H = Y·conj(X)/(|X|² + 0.0001)`;
  back to time, the running sum, 0 … 500 ms. Only the padding differs from
  0.94.
- A window counts when the mean of `|setpoint|` is at least 20 deg/s, its
  response stays within 1 ± (SS width)/2 from 150 ms to 500 ms, and
  ("Dist. to median", on by default) the mean of its response from 150 to
  500 ms lies within 3 scaled median absolute deviations (×1.4826) of the
  median over the windows that passed the first two tests. All 24 window
  counts of the round agree.
- The curve is the mean of those windows. Peak is its highest value before
  150 ms; the bar is the standard deviation of each window's highest value
  in its first **150 ms** (0.94: 150 samples). The latency is read per
  window at 0.5, as in 0.94.

### Spectrum

The transform length is the next power of two of the stretch's sample
count, at every rate and length; the moving average spans 51, 151, 301 or
601 **points** whatever the point spacing (a width in hertz is 4 … 12 dB
off on the 10 s log). The level as in W1.

### Freq × time

- "Time smoothing" 1, 2, 5, 10 (Low … Max): segments of 600 samples
  `600/F` samples apart (0.3, 0.15, 0.06, 0.03 s at 2 kHz). The first `F`
  columns hold the segment that starts at their time, the later ones the
  segment centred at it, at every level.
- "Freq smoothing" 2, 5, 10, 20: a centred moving average of the dB rows
  over 3, 5, 11, 21 rows, cut at the ends.
- Its channels: Gyro (filt) `gyroADC`, Gyro (unfilt) `gyroUnfilt`, D term
  `axisD`, P term, I term, Setpoint, RC cmd (the logged `rcCommand`), PID
  error (setpoint − filtered gyro), PID sum (P + I + D + F), and D term raw:
  minus the change of the filtered gyro from one sample to the next times a
  factor that was not found.

### Freq × throttle

- 600-sample segments zero-padded to 1 024, 0.06 s apart for a stretch of
  20 s or less and 0.1 s up to 60 s (above 60 s not asked), the last one
  that fits kept; the throttle of a segment the mean of `setpoint[3]`/10.
- **The column of throttle `j` (drawn at `j + 0.5` %) holds the segments
  with `j − 1 ≤ T < j + 2`**: three percent, half open.
- Smoothing level `n` (1 … 5, Low … High): a Gaussian of `n` rows by `5n`
  columns, σ 4, as in 0.94.
- "PSD": the mean of the segments' density in dB (0 Hz and Nyquist halved),
  −40 dB for an empty column.
- The printed mean and peak: over the rows of 100 Hz and up; with
  "< 100 Hz" on, over the rows between the two frequency limits.

### Filter simulator

As in 0.94, at the chosen loop rate, with the delays printed at the chosen
frequency (25 Hz by default, 1 Hz on request). The RPM notches fade:
weight `min(1, (H1 − min)/fade)` times the harmonic's weight, the notch
acting as `(1 − w) + w·H`; below the minimum frequency there are no RPM
notches at all. Every one of the 89 printed delays agrees.

### Main window

Smoothing 2, 5, 10, 20: a centred moving average over 3, 5, 11, 21
samples, cut at the log's ends. PID error = setpoint − filtered gyro (as
OpenPID shows it: the difference of D-009 is gone). Motors as the logged
number over 20 (D-008 keeps OpenPID's percent). Motor speeds from `eRPM`:
`eRPM·100/(poles/2)/60` Hz.

### Not settled after W2

- The motor noise column's level per segment (its segments, 0.3 s every
  0.15 s, and their counts are found), and the spectrum's "Filt. delay"
  column.
- The factor of "D term raw".
- "Max start" of the step response (never active on these logs) and the
  step response's smoothing levels.
- The throttle map above 60 s and at other log rates; a log whose length is
  not a whole number of seconds.

## Round W3 (2026-12-04): edition 1.4, and the open ends of W2

By then the web edition's header read "version 1.4" (1.0 on 2026-11-25, 1.4
on 2026-12-03). Its release notes for 1.1 to 1.4 list two new windows (a PID
simulator and flight statistics), two more log formats, flight-mode marks
and new signals in the main window, and two more delays in the spectrum
window; they name no change to an analysis.

### How it was run

A script pasted into the browser's developer tools walks a plan of states
(which log, which window, which settings), presses Run, waits until the
plots stop changing and saves every plot's numbers, the printed texts and
the values of the controls as one file. The owner chooses the logs once;
nothing else is done by hand. It reads only what the page shows (its
elements, its stored settings, the data of its plots), as every round did.
The script and its plans are kept outside the repository for now (#180).

Two runs: the four logs of W1 again (70 states, 5.5 min), and the seven
logs of round 19 (58 states, 7 min).

### Edition 1.4 against the rules of 1.0

Computed from the rules above on the same logs and held against the
numbers of 1.4:

| Window | Compared | Agrees to |
|---|---|---|
| Spectrum | 96 curves: four logs, the four smoothing levels, three axes, both gyro channels | 2.4·10⁻⁶ dB |
| Freq × time | the roll map of four logs at the defaults (1 and 2 kHz) | 3.3·10⁻⁶ dB |
| Step response | 60 mean curves: four logs, the five window lengths, three axes, with the rule of "Max start" below | 1.4·10⁻⁶, every window count |
| Freq × throttle | 28 amplitude maps of seven logs at 1, 2 and 8 kHz | 5·10⁻⁷ |

Nothing found for 1.0 has changed in 1.4. The filter simulator's printed
delay of the default low-pass (0.6339 ms) is the same; its other numbers
were saved and not compared again.

### Found in W3

- **"Max start"** (step response): a window is dropped when its response at
  0 ms is above the threshold in absolute value, `|r(0)| > 0.1` by default,
  before the test of the distance to the median. It explains the four
  curves of the W1 logs at a window of 1 s that the rule of W2 missed, and
  on `r1-mstart-2k` the window counts at thresholds of 0.05, 0.1, 0.2, 0.5
  and 1 (yaw, whose response starts near 0.4: none, 5, 12, 306, 306).
- **A log that is no whole number of seconds** (`n1-len104-2k`, 10.4 s):
  the stretch ends at `T − 1` with `T = n/fs`: samples 2000 … 18800. Out
  is not rounded to a second.
- **Segments at other log rates**: 0.3 s (300, 600, 2400 samples at 1, 2,
  8 kHz), zero-padded to the next power of two (512, 1024, 4096 points) in
  both maps.
- **Freq × throttle above 60 s**: the segments are 0.3 s apart, at 1 and at
  8 kHz (0.06 s up to 20 s and 0.1 s up to 60 s, as in W2). The Gaussian of
  the smoothing treats what lies beyond the map's edges as zero.
- **The printed mean and peak of the throttle map** cover the rows from a
  tenth of the Nyquist frequency up: 100 Hz at 2 kHz, as W2 found, but
  50 Hz at 1 kHz and 400 Hz at 8 kHz.
- **"D term raw"** (freq × time): on `k1-dterm-2k`, where the logged D term
  is exactly −10 (roll) and −25 (pitch) times the change of the filtered
  gyro, its map has the levels of the logged D term's map. The factor is
  the one that carries the gyro's change onto the logged D term; it is not
  a gain of the header (D 30 and 34, D max 40 and 46). How it is fitted on
  a log where the D term is filtered was not asked.
- **"Filt. delay"** (spectrum): on `f1-fdelay-2k` it shows 2.50 ms for a
  filtered gyro exactly 2.5 ms late, 1.13 ms for a first-order low-pass at
  100 Hz (1.59 ms at low frequencies), 2.00 ms for a D term 2 ms late, and
  nothing on the axis without a delay. The values lie on a grid of
  0.125 ms. The release notes call the method a cross-correlation; its
  details were not identified.

### Not settled after W3

- The level of the motor noise column: on `m1-mnoise-2k` (white noise of
  0.004 (deg/s)²/Hz) it reads −28.1 … −28.2 dB on the floor and −21.0 and
  −21.2 dB where a tone of 20 deg/s lies within ±20 Hz of a harmonic.
- The delay column's method, and its three other settings (they show
  nothing on logs without stick moves).
- The step response's smoothing levels (they change the window counts) and
  "Y-correction" (on `r1-mstart-2k` it lifts Peak from 0.887, 1.002 and
  0.772 to 1.018, 1.026 and 1.064 and keeps the counts).
- The smoothing of the throttle map as a density ("PSD"): its printed
  numbers follow the rule of W2 to their digits, the smoothed cells were
  not reproduced in this round.
- The main window: its lines are thinned to about 800 points for the
  screen, so they are not the log's samples.
- The two new windows.


## Round W4 (2026-12-04): the settings of every window, by script

The second step after W3: what W2 found by hand at the defaults, asked again
on edition 1.4 at every level and at the log rates W2 did not have. One run
of the script of W3: twelve probe logs of rounds 4 and 16 to 18 (`bf27516`;
1, 2, 4 and 8 kHz), 145 states, 11 min.

### Agreement with the rules

| Window | Compared | Agrees to |
|---|---|---|
| Spectrum | 4 and 8 kHz (four logs), the four smoothing levels, the view below 100 Hz | 2.4·10⁻⁶ dB |
| Spectrum, the choice of signal | gyro, unfiltered gyro, P, D and F term, setpoint and debug: each is the log's channel of that name | 2.4·10⁻⁶ dB |
| Freq × time | the three frequency levels besides the default (3, 11 and 21 rows; 5 at "Medium"), the four time levels (1, 2, 5 and 10 columns per segment), 4 kHz, eight signals | 6·10⁻⁶ dB |
| Freq × throttle, amplitude | the five smoothing levels on six maps each, 4 kHz (steps of 0.1 s), a log of 63 s (steps of 0.3 s) | 7·10⁻⁷ |
| Freq × throttle, density | the same five levels, 4 kHz and 63 s | 3·10⁻⁶ dB |
| Step response | 81 mean curves: 1, 2, 4 and 8 kHz, the five window lengths, the least input at 50 deg/s, the band's width at 0.5, its start at 100 ms, the median test off and at k = 1 | 2·10⁻⁶, every window count |
| Step response, "Raw" | every kept window of one log (2115 windows, drawn every 2 ms) | 6·10⁻⁸ |

### Found in W4

- **The throttle map's five smoothing levels**: level `n` of 1 to 5 is a
  Gaussian (σ = 4 cells) of `n` rows by `5·n` columns centred on
  `(size − 1) / 2`; an even kernel reaches one cell further up and to the
  right than down and to the left. This is the rule of 0.94 that OpenPID
  has.
- **The throttle map as a density** ("PSD"), not reproduced in W2 and W3: a
  cell is the mean over its segments of each segment's decibels (not the
  decibels of the mean power), with the first and the last row halved as in
  the spectrum; a column without segments and everything beyond the map's
  edges count as −40 dB. Again the rule OpenPID has.
- **The printed mean and peak in the view below 100 Hz** cover the rows
  between the two limit fields (20 and 60 Hz by default, both ends
  included), not the rows from a tenth of Nyquist up.
- **Freq × time**: the view below 100 Hz only cuts the rows; a signal that
  is zero throughout is drawn at −120 dB.
- **"SR Peak"** is the highest value of the mean response in its first
  150 ms, also with the steady state set to start at 100 ms. **"SR
  Latency"** is the mean over the kept windows of the time of the first
  sample at or above 0.5, counted from one and less a millisecond, at 1, 2,
  4 and 8 kHz. Both are the rules OpenPID has.
- **"Rise Time"** is the time between the mean response crossing 0.1 and
  0.9 (straight lines between samples); nothing is shown when it never
  reaches 0.9.
- **"±σ"** is the mean response plus and minus the population deviation of
  the kept windows at each sample.
- **"Y-correction"** divides the mean response by its own mean from 150 ms
  on, so that it settles at 1; the windows, their count and the "Raw"
  traces stay as they were.
- **"Smooth"** of the step response: the filtered gyro is averaged over
  5, 11 and 21 samples around each sample ("Low", "Medium", "High") before
  the windows are cut; with it every raw window of `d3-win-2k` (2 kHz)
  agrees to 10⁻⁷, as do the window counts. The sample counts are the ones
  OpenPID has; other log rates were not asked.
- **"SP-Gyro Delay"** (spectrum and step response): at 2 kHz, on nine axes
  of three logs, it is the lag of the highest cross-correlation of setpoint
  and filtered gyro over the stretch, both less their means and brought to
  8 kHz by straight lines between samples (a grid of 0.125 ms). At 8 kHz
  the same rule gives one of three axes; the other two are one step of
  0.125 ms off. "RC Smooth. Delay" reads 0 on these logs.
- **"D term raw"** on a log whose D term has nothing to do with the gyro
  (`i1-chan-2k`): the change of the filtered gyro times 4.00 (roll, exact
  to 10⁻⁵ dB) and about 1.83 (pitch, within 0.02 dB). With W3: the factor
  is fitted to the logged D term; how was not found.

### Found in the saved run afterwards (2026-12-05)

- **The filter simulator at fifteen settings** (the five loop rates, the
  five low-pass kinds on low-pass 1, the delay read at 1 Hz, the motor at
  120 and 90 Hz, the notch by cutoff, the impulse response, a set of its
  own): all 348 curves (magnitude, delay, phase to 2·10⁻¹⁰; step and
  impulse to 4·10⁻¹⁴) and all 132 printed delays are what OpenPID's
  filters give at that rate. The time axis of the step and impulse plots
  is in samples of the chosen rate. At 90 Hz, below the minimum, the RPM
  notches are not drawn and not counted. One kind OpenPID does not have:
  "biquad-bessel", the second-order low-pass with `Q = 1/√3` in place of
  the Butterworth `1/√2`.
- **The flight statistics window**: a distribution is the count of the
  samples of the stretch (one second off each end, as everywhere) in 100
  equal bins, as per cent of the samples, smoothed at "Smooth 1" along the
  bins with the weights ¼, ½, ¼. Rates over ±1000 deg/s ("± Max deg/s"),
  the rest over 0 … 100 or −100 … 100. Stick = `rcCommand / 5`; setpoint,
  gyro and PID error as logged. All twelve of these plots of `d3-win-2k`
  to 10⁻¹⁴. Throttle, motors and battery are constant in this log, so
  their plots say only where one value lands: the throttle of 50 per cent
  at 50 … 51, the motors (logged 1102) at 55 … 56, which is the logged
  number over 20, and 16 V on four cells at 77 … 78 per cent, as a cell
  between 3.3 and 4.2 V would. OpenPID has no such window.

### Not settled after W4

- "Bandwidth" and "Sensitivity Peak / Freq" of the step response: their
  frequencies lie on a grid of 0.977 Hz at 2 kHz (2048 points); computed
  from the mean response they come out near (sensitivity within 0.1 to
  0.6 dB) but not equal.
- "SP-Gyro Delay" at 8 kHz, and "Filt. delay" (empty on these logs).
- The factor of "D term raw".
- The motor noise column's level (W3).
- "D term (unfilt)" of the spectrum: a signal the page derives, as it does
  "D term raw"; no channel of the log gives its curve. ("I term" on
  `i1-chan-2k` is zero throughout and drawn at −120 dB.)
- The flight statistics window's table, its other smoothing levels and bin
  counts; the filter simulator's chirp.
- The main window and the PID simulator.

## Round W5 (2026-12-06): what W4 left open, by script

One run of the script of W3 on seven logs of rounds 17 to 19 (1, 2, 4 and
8 kHz): 165 states, 13 min. The header read "version 1.6" by then; what W4
measured on `t1-plants-2k` (the step response's twelve numbers) reads the
same to the last digit.

### Settled

- **Flight statistics, the distributions**: 600 plots of two logs (every
  line, "Smooth" 0, 1, 2, 3 and 5, 50, 100 and 200 bins, ±1000 and
  ±500 deg/s) to 2·10⁻¹⁴. A sample of the stretch falls into bin
  `floor((v − lo) / w)`, `w = (hi − lo) / bins`; a value equal to `hi`
  into the last bin; values beyond the range into none, though they stay
  in the count the per cent is taken of. "Smooth" k is k passes of the
  weights ¼, ½, ¼ with the end bins repeated beyond the ends. Stick =
  `rcCommand / 5`, throttle = `(rcCommand[3] − 1000) / 10`, motors = the
  logged number over 20, battery = `(cell − 3.3) / 0.9` with the cell
  voltage = the battery's over the cell count; setpoint, gyro, PID error,
  the PID terms and their sum as logged. The ranges: ±"Max deg/s" for the
  rates, ±100 for the sticks, 0 … 100, ±500 for the PID sum (±400 on yaw),
  3 … 4.3 V; for a PID term a whole number the page picks from the data.
- **Flight statistics, the table**: mean, median, standard deviation (over
  n), mean of |x|, the 5th, 25th, 75th and 95th percentiles (on the line
  between two samples), minimum and maximum of the same stretch: all 660
  numbers compared, to the digits printed. Its last column reads, for the
  PID error, the share of the time at or beyond 50 deg/s.
- **The filter simulator's chirp**: `sin(π·F·t²)`, one second at the loop
  rate, `F` the top of the frequency axis, drawn against `F·t`; the
  filtered trace is the chirp through the low-pass chain, and through the
  notches with every RPM notch once per motor (to 3·10⁻¹⁴). The noise
  levels add noise to the chirp before the filters.
- **"Filt. Delay"** of the spectrum window is two numbers an axis: the
  filtered gyro behind the unfiltered one and the D term behind the change
  of the filtered gyro. A shift of 5 samples reads 2.5 ms and the D term's
  4 samples 2.0 ms. A first-order low-pass at 100 Hz reads 1.125 ms, which
  is its phase delay near 100 Hz (1.12 ms) and neither the peak of the
  cross-correlation (0.25 ms) nor the delay at low frequencies (1.59 ms):
  one log does not say which rule that is.
- **"SP-Gyro Delay"** by the rule of W4 (cross-correlation, means removed,
  on the line between samples at 8 kHz): all six numbers at 1 and 2 kHz;
  at 4 kHz two of three and at 8 kHz one of three, the others 0.125 ms
  off. A cap on the length, the bias of the estimate and the grid of the
  resampling were tried and do not explain it.

### "Bandwidth" and "Sensitivity": what is known

- The list of metrics: SR Peak, SR Latency, SP-Gyro Delay, Rise Time,
  Bandwidth, Sensitivity Peak, Sensitivity Freq; four presets of two.
- The sensitivity frequency lies on a grid of 0.977 Hz at every log rate
  (1024 points at 1 kHz … 8192 at 8 kHz).
- Both follow the mean curve: they change with the window length and the
  smoothing, a little with "SS Start" and "Min", and not at all with
  "Y-Correction".
- OpenPID's numbers (D-004: the differences of the mean curve over its
  last value, transformed on that grid) are within 2.1 % on bandwidth and
  0.14 dB on the peak in the twelve default cases; the peak's frequency is
  the same grid point in five of twelve, one or two points higher in six
  and one lower in one. No
  variant tried (the gain taken from the steady state, a taper, a shift in
  time, the transform of the error) gives the page's numbers exactly.

### Saved, not compared

- The factor of "D term raw", the motor noise column's level and
  "D term (unfilt)" were not asked again: the logs at hand have said what
  they can.

### Found in the saved run afterwards (2026-12-07): the main window

The lines of the main window are thinned for the screen, but every point
drawn is a sample of the log at its own time. At "Off" and at the four
smoothing levels the 132 lines of two logs (gyro, setpoint, throttle and
the four motors, three axes) agree with the rule of W2 to 7·10⁻⁶ (the
page keeps single precision): a centred moving average over 3, 5, 11 and
21 samples, over the samples that exist at the ends; motors as the logged
number over 20.

On the pure delay of `t1-plants-2k` (roll: the gyro is the setpoint 10 ms
later) the page reads a sensitivity peak of 5.88 dB at 51.8 Hz; the ideal
step has 6.02 dB at 50 Hz, and the transform of the page's own mean curve
gives 5.95 to 6.02 dB in every form tried. An average of the spectrum over
neighbouring grid points does not explain the difference either.

### Found in the saved run afterwards (2026-12-06): the PID simulator

The simulator is a model of a craft and a controller, not a reading of a
log. Its "Step Response" plot (500 points, one per millisecond from
0.25 ms) and the four numbers printed beside it were saved at the
defaults, the six craft and fourteen single changes. One loop, written
from those curves alone, gives all twenty to 10⁻¹¹.

The loop runs in steps of 0.25 ms on a setpoint that is 1 from the first
step. In each step, in this order:

1. The gyro reading is the rate left by the previous step, passed through
   the gyro low-pass.
2. Error = setpoint − gyro. With M for "Master":
   P term = 0.032029 · P · M · error.
3. I term += 0.244381 · I · M · error · relax · dt. With "I-term relax"
   off, relax = 1. With it on, the setpoint passes a low-pass at the relax
   frequency, and relax = max(0, 1 − |setpoint − low-passed| / 0.4): the
   threshold of 40 deg/s for a step of 100 deg/s. Relax applies only while
   the I term grows; when the error has the sign opposite to the I term,
   relax = 1.
4. D term = −0.000529 · D · M · (the change of the gyro reading over dt,
   passed through the D-term low-pass).
5. F term = 0.00013754 · F · M · (the change of the setpoint over dt): one
   impulse, in the first step. "RC smoothing" does not touch this plot.
6. The sum of the four enters a delay of "Dead time" / dt steps. "PID sum
   limit" does not act here: 500 and 200 give the same curve, though for
   a step of 100 deg/s the feed-forward impulse alone would be far above
   either.
7. The delayed sum passes the motor low-pass, whose time constant is
   "Motor response".
8. Rate += dt · ("Rotational authority" / 1000 · motor − "Drag" · rate).

Every low-pass is one first-order stage, y += k · (x − y), with
k = dt / (RC + dt) and RC = 1 / (2π · cutoff) (for the motor RC is the
time constant itself). The plot shows the gyro reading of step 1, 5, 9, …
at the time of the end of that step.

The six craft are three numbers each (authority, motor response, drag):
3" 90000, 9, 2; 5" 114500, 13, 0.83; 7" 55000, 18, 0.7; 10" 35000, 24,
0.6; 8" X8 30000, 26, 0.6; 11" X8 25000, 32, 0.5; dead time 2.5 ms in
all.

The four printed numbers are read from the plotted points (all eighty
agree):

- Peak: the largest point, to two decimals.
- Latency: the time of the first point at or above 0.5, whole
  milliseconds (the quarter dropped).
- Rise: the time of the first point at or above 0.9 minus that of the
  first at or above 0.1.
- Settling: the time of the last point farther than 0.05 from 1, whole
  milliseconds.

The four inputs, "Level" and "Gust" leave this plot as it is; they drive
the running simulation, which the script did not start.

OpenPID has no loop simulator; nothing to change. Should one be wanted,
this is its specification.

## Round W6 (2026-12-07): probes for what W5 left open

One run of the script of W3 on the twelve logs of round 20 of the probe
tool (edition 1.6): 96 states, 8 min.

| Logs | What they hold |
|---|---|
| `u1-delays-2k`, `u2-delays-8k`, `u3-delays-4k`, `u4-delays-1k` | the gyro of every axis is its setpoint a whole number of samples later (2.125 to 40 ms), nothing else |
| `v1-fdelay-2k`, `v2-fdelay-2k`, `v3-fdelay-8k` | white noise on the unfiltered gyro; the filtered gyro is it through a first-order low-pass (25, 50, 200, 400 Hz; 100 and 300 Hz at 8 kHz) or 1, 2, 3 samples later; the D term is −20 times the change of the filtered gyro, 0 to 7 samples later |
| `x1-dfac-2k`, `x2-dfac-2k`, `x3-dfac-2k` | D terms that have nothing of the gyro's change in them, that are −10 times it plus a tone or noise, that follow it 3 samples later, that have the other sign |
| `y1-mnoise-2k`, `y2-mnoise-2k` | the motors of `m1-mnoise-2k` under a floor of 1 and 4 deg/s RMS and tones on, near and between the motors' harmonics |

### Settled

- **"Sensitivity Freq" is looked for below 100 Hz.** A delay of 5 ms or
  less has its peak at or above that, and the page reads the last grid point
  below 100 Hz (99.61 Hz) in all 22 such numbers. OpenPID looks below
  150 Hz (D-004); with 100 Hz the frequency of the page is found in 37 of
  48 numbers of this round, with 150 Hz in 16.
- **"Filt. Delay" of a filter that is not a shift** is the lag of the
  highest cross-correlation of the two gyro channels taken at low
  frequencies only. With the cross-spectrum weighted down to nothing
  between about 100 and 200 Hz, the lag on a grid of 0.125 ms is the
  page's number on all eleven axes at hand (2.375 ms for 25 Hz, 1.75 for
  50, 1.125 for 100, 0.625 for 200, 0.375 for 400; 1.25 and 0.5 ms for 100
  and 300 Hz at 8 kHz; the four shifts as they are). Several weightings do
  it (a Gaussian of 104 Hz, a triangle to 170 or 180 Hz, a raised cosine
  to 200 Hz, a sixth-order roll-off at 105 Hz): which the page has, the
  eleven numbers do not say. The phase delay at 100 Hz, which W5 pointed
  to, fails at 25 and 50 Hz.
- **The second number of "Filt. Delay"** (the D term behind the change of
  the filtered gyro) reads the delay the log was written with at 2 kHz
  (0.5, 1.0, 1.5, 2.0 and 3.5 ms for 1, 2, 3, 4 and 7 samples) and shows
  nothing for a delay of none. A D term unrelated to the gyro reads a
  meaningless lag (45 ms), one of the other sign half a period of the
  gyro's tone (5.5 ms).
- **The floor of "Motor Noise"**: the mean density within ±20 Hz of a
  motor's harmonic over the segments of the window of frequency against
  time (0.3 s every 0.15 s, a Hann window that is not made up for, hence
  4.26 dB under the true density), in dB, and the mean of those four
  numbers over the motors. On white noise of 1, 2 and 4 deg/s RMS it
  gives the page's fourteen numbers without a tone to 0.13 dB (−34.0,
  −28.1 and −22.2 dB).

### Measured, the rule not found

- **"SP-Gyro Delay" on a pure delay** is the delay in ten of twelve
  numbers and 0.125 ms less in two (5 ms at 2 kHz reads 4.875; 2.125 ms at
  8 kHz reads 2.0), in the step response window and in the spectrum window
  alike. The rule of W4 gives the true delay in all twelve, so it agrees
  with the page in ten. Sums in single precision and a parabola through
  the peak do not explain the two.
- **"Bandwidth" and "Sensitivity Peak" on an ideal step.** At 2, 4 and
  8 kHz the bandwidth reads 590 to 790 Hz, where the transform of the
  page's own mean curve first falls by 3 dB (within 7 % in eight of nine
  numbers, 23 % off in one). At 1 kHz it reads
  87 Hz on all three axes, though that transform never falls by 3 dB below
  the Nyquist frequency. The sensitivity peak of a delay of 10 ms (6.02 dB
  at 50 Hz in theory) reads 5.99 at 4 and 8 kHz, 5.88 at 2 kHz (W5) and
  5.48 at 1 kHz; a delay of 3 ms at 1 kHz reads −1.08 dB at the 100 Hz limit where
  the curve's transform gives +1.26. The page's transform loses height
  with the log rate in a way the mean curve does not show.
- **The factor of "D term raw".** A D term that is −10 times the change of
  the filtered gyro reads 10.0000 also with a tone of 100 added and also
  3 samples late. With white noise of 100 RMS added it reads 21.94 (least
  squares give 10.03, the ratio of the RMS values 14.74). With the other
  sign it reads 1.0000. A D term that is a tone unrelated to the gyro
  reads 0.1167 at an amplitude of 3 and 0.1176 at 30: the factor does not
  follow the size of an unrelated D term. No ratio of spectra, of RMS
  values or of percentiles gives these nine numbers (with 4.00 and 1.83
  of W4 and 10 and 25 of W3).
- **"Motor Noise" with a tone.** A tone of 20 deg/s on a harmonic, 7 Hz
  and 19 Hz from it reads −20.95, −21.0 and −20.67 dB; twice the tone
  −19.36. The rule of the floor gives 0.4 to 0.6 dB more for a tone inside
  one band, and 4 to 7 dB more for a tone where two bands meet (250 Hz
  between the motors at 230 and 270 Hz), which the page counts in one band
  only.
- **The D term's delay at 8 kHz**: 5 samples (0.625 ms) behind a gyro that
  is itself 3 samples late read 1.0 ms, the sum of the two, where at 2 kHz
  (4 samples behind a gyro 5 samples late) the page reads the D term's own
  2.0 ms. One number.

### What follows for OpenPID

- Nothing changes without a decision. The one difference of rule found is
  the range of the sensitivity peak's frequency: below 100 Hz on the page,
  below 150 Hz in OpenPID (D-004).

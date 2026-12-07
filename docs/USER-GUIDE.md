# OpenPID — user guide

OpenPID reads blackbox logs (Betaflight, EmuFlight, Rotorflight, INAV,
ArduPilot DataFlash, `blackbox_decode` CSV) and shows what PID and filter
tuning needs: time plots, step response, spectra, frequency × throttle and
frequency × time heatmaps, a filter simulation and the Betaflight
PID sliders. Everything the GUI does has a CLI equivalent (`openpid run …`),
so a result can be reproduced by a script.

The workflow (DESIGN §7.3): **open a log → pick the session and the epoch →
look at a tool → change its parameters → compare with log B → save the project
or export.**

## 1. Starting and opening logs

```sh
cargo run --release -p openpid-app                      # or ./target/release/openpid-gui
./target/release/openpid-gui logA.bbl logB.bbl --tab step   # two logs and a tab at once
./target/release/openpid-gui flight.openpid.json          # a project (section 12)
```

- **Start screen.** While no log is open, the tab is replaced by a card:
  **Open log…**, **Open sample log** (a synthetic 30 s flight with an
  underdamped response, no file needed, to look around), **Start the tour**,
  the **Recent files** list (up to 8 logs with their date; a click opens one)
  and a link to this guide.

  ![Start screen](screenshots/start.png)

- **Tour.** The first opened log (or the sample) starts a seven-step tour: a
  dimmed screen with a window on the relevant widget and a card with the text:
  slots → analysis window → Spectrum → Freq × throttle → Filter Sim → Step
  response → Advice with its CLI commands. Buttons **Back / Next / Skip**,
  keys `→`/`Enter`, `←`, `Esc`. The tour shows once; again from **··· → Help → Show
  tour**; the autostart can be switched off, and the state reset, in Settings.

  ![Tour, step 3](screenshots/tour-3.png)

- **Open log…** on the start screen or in the **···** menu at the right of the
  top bar (`Ctrl+O`), or drop files into the window: one file takes the free
  slot (A first), two take A and B. Shortcuts: section 13a.
- Every open log is a chip in the top bar: its colour, letter, file name and
  log-check mark. The chips share a zone of fixed width and shrink to fit
  it: with three or more logs only the docked one keeps its name, then the
  chips are letters, and from seven logs discs in the logs' colours (a dot
  on a disc marks a log check that is not fine). The whole name is in the
  chip's tooltip and in the dock. The **timeline dock** at the bottom shows one log: its name,
  firmware, length and rate, the session, the log check, the show / solo /
  close icons and the epoch strip. It shows the log opened last; click a chip
  to dock another one. The tabs never move as logs are added.
- A log with several sessions (several arms) opens on the longest one; another
  is picked in the **session** list in the dock. Switching the session resets
  the epoch.
- The status bar at the bottom says what is loaded, how many sessions and
  samples, and the outcome of a save or export.
- **Log check.** The dock carries the badges `raw`, `rpm`, `sticks` and an
  overall one (`log ok`, `log usable`, `log unfit`), each with a tick (fine),
  "!" (a warning) or a cross (the data for this tab or analysis is missing);
  the chip in the top bar shows the overall mark. Hover for the explanation and the
  CLI command that fixes it (for example `set blackbox_disable_gyrounfilt = OFF`).
  The full list of checks is on the Setup info tab (section 11).
- **Touch mode** (in the **···** menu and in Settings) enlarges the controls; it switches
  itself on at the first touch.
- **One axis at full height.** The tabs with roll, pitch and yaw rows (Log
  viewer, Step response, Spectrum, Freq × throttle, Freq × time, Motors)
  show the three axes by default; **Show** at the top of the control panel
  (`all` / `roll` / `pitch` / `yaw`) or the keys `R`, `P`, `Y` keep one axis
  and give it the full height, and the same key again brings the three
  back. The choice holds on every tab, and the chosen axis is the one the
  export uses.

![Log viewer](screenshots/log.png)

## 2. Log viewer — epoch and channels

![Log viewer](design/log-tab/one-log.jpg)

- **Rows**: roll, pitch and yaw of the docked log (the one in the timeline
  dock at the bottom) at one scale, **Y scale ±** in the panel (500 deg/s by
  default), and under them a row for the throttle and the motors (0–100 %).
  Motor speeds, debug values and other channels get rows of their own when
  chosen. The motor speeds are in revolutions per second (Hz), the frequency
  at which a motor's noise stands in the spectrum; a log holds them in rpm,
  which is 60 times as much. Every row shares the time axis: zoom and pan
  move time only.
- **Quantities** (panel): Gyro, Gyro prefilt, P-term, I-term, D-term, F-term,
  Setpoint, PID sum, PID error (on every axis), Motors, Throttle, Motor speed,
  Debug. Their names are drawn in their line colours; one the log does not
  have is greyed. The default is Gyro, Setpoint, Motors and Throttle.
- **At the top left of each row** the names of its lines in their colours,
  with the values at the cursor once you place it.
- **Line smoothing** (panel, under Y scale): Off (the default, the lines as
  logged), 2, 5, 10 or 20, the list of the reference tool's web edition 1.0.
  Level S replaces every sample of every line on every row by the mean of
  the `2·floor(S/2) + 1` samples centred on it (3, 5, 11 or 21), as the web
  edition does; at the log's two ends the mean is over the samples that
  exist, so the first sample of a ramp 0, 1, 2, … reads 5 at level 20 (the
  mean of samples 0 … 10). A one-sample spike of 500 deg/s reads 166.7,
  100, 45.5 or 23.8. The width is counted in samples, so on a 4 kHz log
  level 20 spans about 5 ms. The values at the cursor are read from the
  smoothed lines. Samples the log marks invalid take no part and stay gaps.
  Only what is drawn changes: the channels, every analysis and every export
  use the logged values.
- **The sticks** at the bottom right of the throttle / motors row: the left
  box throttle (up) and yaw (across), the right box pitch (up) and roll
  (across), as on a mode-2 transmitter. They follow the pointer while it is
  over the plots, else the cursor (from the log's RC commands). **Sticks**
  at the end of the panel hides them.
- **The flight modes** of the same moment on that card, over the sticks
  ("ARM · ANGLE", "ARM · POSHOLD"…), as the log records them: the mode
  switches of Betaflight, INAV and Rotorflight by firmware version
  (EmuFlight: ARM, the other switches by number), the modes and arming of
  `ArduPilot`, the names of a `blackbox_decode` CSV. **Flight modes** at the
  end of the panel hides them.
- **Mode changes** (panel, off by default) marks where the modes change: a
  dashed line through every row, with the modes from then on at its foot
  on the throttle / motors row. Rest the pointer on a line for the time
  and the whole set of modes ("12.9 s · ARM · POSHOLD").
- **Other channels** (panel, folded): checkboxes of every channel of the log;
  the **filter** field narrows the list (`gyro`, `pid.d`, `motor`…). Channel
  names are the same for every firmware: `gyro.filtered.roll`,
  `gyro.raw.pitch`, `setpoint.yaw`, `pid.p.roll`, `motor.0`, `motor_rpm.0`,
  `throttle`, `rc.3`, `debug.0`, `custom:…`.
- **Epoch**: the time window every tool analyses. Under each slot row, on every
  tab, sits a **timeline strip**: the grey throttle envelope (or |gyro| when
  there is no throttle) over the whole session, with the chosen window in the
  slot colour and two handles. Drag a handle to move a bound; drag inside the
  window to shift it; double-click for the whole log. Next to it the
  **start** / **end** fields (0.1 s steps, clamped to the session), the
  **Auto** menu and the **All** button (`Shift+A` for every slot), and the
  label "1.8–16.0 s · 14.2 s".
- **Auto**: "Trim take-off and landing" cuts the ground time: it keeps the
  span from the first to the last airborne moment (throttle ≥ 5 % and, when
  eRPM is logged, motors ≥ 1000 rpm for at least 1 s) minus 1 s on each side;
  under 5 s it says "log too short to trim" and leaves the epoch alone. "Most
  active 20 s" takes the 20 s with the most |setpoint| energy on roll and
  pitch, which gives the step response the most windows. "Without the first
  and last second" takes the stretch other analysis tools take: from one
  second after the first sample to one second before the end, both
  included, counted in samples at the header's rate, on a log of any length
  (a log of 2 s or less has none). It ignores the ground time; choose it to
  put OpenPID's numbers beside theirs.
- **A log opens on its Auto trim** (the "auto" badge in the label) when that is
  possible; otherwise the whole log is analysed. A project keeps its own epoch.
- **Cursor**: click or tap a row (or rest a finger on it in touch mode). The
  panel shows its **Position**; **start = cursor** / **end = cursor** set an
  epoch bound of the docked log from it.
- **Period** (panel, under the cursor): measures the time between two
  moments. Turn it on; the next click, tap or long press places a second
  mark, a vermilion line through every row (without a cursor yet, the first
  click places the cursor and the next one the mark). Every later click
  moves the mark, the cursor stays (type its **Position** to move it). The
  panel reads "Δt = 6681 ms · 0.1497 Hz": the time from the cursor to the
  mark (whole milliseconds from 100 ms, one decimal below) and one over it,
  to four significant digits. Turning Period off removes the mark.
- **Epoch bounds** can also be dragged on any row (the parts outside the
  epoch are dimmed; 8 px handles, 22 px in touch mode); dragging away from a
  handle pans.
- Zoom with the wheel or a pinch, pan by dragging, double-click resets the view.
- The angular-rate unit (deg/s or rad/s) and the acceleration unit (g or m/s²)
  are chosen in Settings and apply to the traces of this tab only.

The epoch is part of the cache key: every combination of session, epoch and
parameters is computed once on the worker thread, so switching tabs is instant.

## 3. Step response

Roll, pitch and yaw are stacked, each with two narrow plots to its right
(Peak and Latency, or another pair chosen with **Plots** in the panel); the
controls are in the panel on the right. Under the plots, one line: **Details**,
a pill per log ("A 3/3 axes" with its worst mark; hover for the axes without
enough data) and the Advice line. **Details** opens the **verdict table** (closed
by default, so it does not push the plots down as logs are added): one row per
axis (roll / pitch / yaw) of every slot, columns windows · rise · delay · latency · overshoot · settling
· final. A cell is the value plus a mark: green `ok`, yellow `!`, red `x`, grey
`?` (not measured, or too few windows). Hover for the threshold and the
explanation. A click on a row shows that axis alone at full height. All three axes are
computed at once (cached), so the switch is instant.

The thresholds (**Settings → Targets**, presets Freestyle / Racing / Cinematic
or custom): overshoot warn 15 % / fail 30 %, rise ≤ 60 ms, settling ≤ 120 ms,
final 1 ± 0.10, windows ≥ 10 (5–9 "weak", < 5 "unreliable", the other verdicts
become `?`). The Advice D rule uses the same overshoot threshold. Changing the
thresholds changes the marks without recomputing anything.

On the plot: the green **target band** 1 ± tol from the settling threshold to
the end of the response, and dashed overshoot warn (yellow) and fail (red)
lines. When Advice has a PID proposal for this axis, a line "Advice: A roll D
40 -> 44 (…)" with a **Go to Advice** button appears in the line under the plots.

![Step response](screenshots/step.png)

The response to a unit step, setpoint → gyro (DESIGN §6.2). The epoch is cut
into windows of 2 s (the **Window** field), one every fortieth of a window
(0.05 s), from its first sample to its last; in each the gyro's spectrum is
divided by the setpoint's; a window counts when the stick was 20 °/s from its
centre on average, its response stays between 0.5 and 1.5 after 150 ms, it starts
within 0.1 of zero (**Max start**), and
(**Dist. to median**) the level it settles at is not far from that of the
other windows; the curve is the mean of those windows, and `n` in the legend
is their number. This is what the web edition 1.0 of the reference tool
computes, and the same numbers come out: on logs of known content the curve,
the window count and the SR latency agree with it to the last digit it draws.
The Peak is the highest point of the whole curve, and its bar the spread of
the windows' own highest points. The reference tool looks for both in the
first 150 ms only, so the two agree for a response that tops before that, and
for a slower one OpenPID shows the real top where the reference tool shows
the value at 150 ms. To compare with it on a log, set the epoch to what it
analyses: from 1 s to one second before the end.

The control panel on the right (hover any field for its explanation):

| Field | What it does | Default |
|---|---|---|
| Smoothing | of the gyro, before the response is computed: off / low / medium / high (a local regression over 1 / 5 / 11 / 21 samples). It brings back windows that noise had dropped and blurs a sharp step | off |
| Plots | the pair of numbers the two narrow plots beside each response show, one point per log (below) | Peak \| Latency |
| Y max | upper end of the response axis | 1.5 |
| Raw responses | the individual windows behind the mean, as a density | off |
| Method | windowed division (above), or Wiener with cut-off: OpenPID's former estimate, which rounds a sharp response and reads a peak a little high | windowed division |
| Window | length of each window the response is computed on (1 to 5 s in the reference tool's list) | 2 s |
| Max start | windowed division: a window counts only when its response at 0 ms lies within this of zero, either side, as in the web edition of the reference tool. On most logs it drops a few windows of a thousand; a craft whose gyro moves in the same sample as the stick (feedforward straight into the gyro) needs a higher value | 0.1 |
| Dist. to median | windowed division: a window counts only when the mean of its response from 150 ms on lies within three scaled median absolute deviations (1.4826 × the median distance) of the median of the windows that passed the other tests, as in the web edition of the reference tool. Off takes every window that stays between 0.5 and 1.5 (version 0.94 of the reference tool) | on |

With **Wiener with cut-off** the panel also has: Smoothing as a moving average
over the mean (0 / 10 / 20 / 40 ms), Y correction (normalise every window on
its settled tail), Window (2 s), Cut-off (25 Hz), Min input (the setpoint
peak a window needs, 80 °/s) and High input (500 °/s: windows above it are
drawn as a separate "high input" curve).

The pairs of **Plots** (hover the list or an entry for the same in short;
DESIGN §6.2, "Performance numbers"):

| Pair | What the two plots show |
|---|---|
| Peak \| Latency | the peak of the mean response and the SR latency (the mean over the windows of each window's time to 0.5), each with its spread over the windows as a bar |
| Latency \| SP-gyro delay | the SR latency and the delay from setpoint to gyro by cross-correlation |
| Rise time \| Bandwidth | the time the mean response takes from 10 % to 90 % of 1 (of the setpoint, not of where the curve settles), and the frequency at which the closed loop falls to −3 dB: up to there the gyro follows the stick. A faster quad has a shorter rise and a wider bandwidth |
| Sensitivity peak \| freq | the most the loop amplifies a disturbance (a gust, prop wash) and the frequency at which it does. Below 4 dB (the amber line) is comfortable; from 6 dB (the red line) a disturbance comes out doubled and the stability margin is too small: too much gain for the delay in the loop |
| Phase margin \| Crossover | how far the open loop's phase is from −180° at the frequency where its gain is 0 dB, and that frequency. The smaller the margin, the nearer the loop is to oscillating; as a rule of thumb 45° and more is comfortable, and under 30° the response rings |

These five numbers and the rise time are read from the mean curve alone, so
they move with it (smoothing, the epoch), and a log with too few windows
gives unsteady ones. A number the curve does not give (a response that never
reaches 0.9, a loop gain that never comes down) has no point.

The metrics: `rise` 10–90 %, `delay (50 %)` the first crossing of half the
settled value, `latency (xcorr)` the lag of the setpoint ↔ gyro
cross-correlation peak (the transport delay of the axis; with smooth stick
input it also carries part of the plant's lag, so read it next to delay),
`overshoot`, `settling` ±5 %, `final` the settled value (≈ 1; less means the
gyro does not reach the setpoint).

How to read it: a slow rise and `final` < 1 mean too little P/FF or too much
filtering; overshoot above 10–15 % and oscillation mean too much P or too
little D; a `latency` clearly above neighbouring logs means extra delay in the
filters.

## 4. Spectrum

The spectrum (DESIGN §6.3) of roll, pitch and yaw at once, one row per axis,
each with two plots: the **full spectrum** (0 … Nyquist) on the left and
**below 100 Hz** on the right, so the propwash and frame range is readable.
Every log is drawn in its colour; for the
gyro the unfiltered gyro (prefilt) is dotted beside the filtered one: the gap
between them is the work of the filters, what is left in the solid line reaches
the PIDs. The x axes of a column move together; a double click resets them.

The control panel on the right (hover any field for its explanation):

- **Channel**: Gyro (default), D-term, P-term, PID sum, PID error, Setpoint;
  **Prefilt (dotted)** (on by default; the gyro only).
- **Spectrum**: what the curves are.
  - **smoothed curve** (default): one transform of the whole analysis window
    whose decibel values are smoothed along the frequency. It is the curve the
    web edition 1.0 of the reference tool draws (decision D-015), within a
    ten-thousandth of a decibel on the same samples, so its numbers and the
    ones in tuning guides are the same. In it the height of a peak follows its width
    as well as its strength: broad noise, such as motor noise that moves with
    the throttle, shows well; a steady tone at one frequency almost vanishes
    (20 deg/s over the whole flight is a bump of a few decibels); white noise
    reads 6.8 dB below its true density.
  - **power density**: Welch's method, the averaged power of 0.25 s segments
    (1 s for the plots below 100 Hz) in unit²/Hz. Noise reads its true density
    and a steady resonance stands tens of decibels above it. Use it to find a
    fixed resonance, and to read absolute levels.
- **Smoothing**: for the smoothed curve low / **medium** (default) / high /
  max, as in the reference tool: a moving average of the decibels over 51 /
  151 / 301 / 601 points of the curve. The points are closer together for a
  longer log, so the same level is a narrower band in hertz (at medium about
  ±2.3 Hz for 24 s at 1 kHz, ±9.2 Hz for 8 s at 2 kHz). For the power
  density off / low / low-med / **medium** (default) / med-high / high, a
  moving average of the power over 0 / 2 / 4 / 8 / 16 / 32 Hz.
- **dB**, **Log frequency** (a logarithmic axis on the full spectrum),
  **Y min** / **Y max**: automatic by default (the drawn data above 2 Hz, the
  same for every plot so the rows compare); click **auto** to fix an end, the
  small **auto** next to a value returns to automatic.
- **Peaks: Count / Prominence**: automatic markers on the N most prominent
  peaks from 20 Hz up (below is the flying, not noise) on each solid line; the
  panel lists each log's top peak per axis ("A top peak: R 156 Hz · P 460 Hz").
- A click on any plot places a manual marker (snapped to the nearest bin); the
  panel lists the markers and the Δ between the last two, **Clear markers**
  removes them. Manual markers are mirrored as horizontal lines on both
  heatmaps, handy for matching a spectrum peak with a motor harmonic.
- **Segment** (power density only): the segment length of the full spectrum
  (longer = finer frequency grid, less averaging).

## 5. Freq × throttle

![Freq × throttle](screenshots/throttle.png)

Maps of the spectrum against throttle (DESIGN §6.4), roll, pitch and yaw
stacked. Every log gets two columns: the unfiltered gyro (**prefilt**) and
the chosen quantity, on one colour scale, so the work of the filters reads as
a darker map. The maps are computed as the web edition 1.0 of the reference
tool computes its own (decision D-015), so a map here and a map there of the
same log and window can be read side by side, down to the two numbers
printed on them. The reference tool's default window leaves out the first
and the last second of the log; the same window here is the epoch `1 … T − 1`
seconds of a log of `T` seconds.

How a map is made: the analysis window is cut into segments of 0.3 s that
overlap, the last one that fits included; each gets a spectrum (zero-padded to
the next power of two, 1 024 points on a 2 kHz log, so a row is 1.95 Hz) and
the mean of its throttle. The throttle axis has 100 bins of one percent; a bin
averages the segments whose throttle lies within three percent centred on it
(the bin drawn at 30.5 % takes 29 ≤ throttle < 32), and the result is smoothed
along the throttle and the frequency. The frequency axis runs to half the
logging rate. All maps move
and zoom together; a double click resets them. With more than two logs the
columns scroll sideways.

How to read it:

- **The colours** run from 0 to 0.5 (in decibels from −40 to 10 dB), the same
  on every map and every log; the colour bar on the right of each log has the
  ticks. The values carry no unit, on purpose: a cell is **not** the
  amplitude of a tone. The window of a segment is not compensated and the
  map is smoothed, so a steady tone of amplitude A shows as about 0.07·A
  with the default smoothing. Compare maps with each other; for an amplitude
  in °/s use the Spectrum tab.
- **mean=… peak=…** in the corner of every map: the mean and the largest
  cell of that map over every throttle bin and the frequencies from 100 Hz
  up, three significant digits; with **< 100 Hz** on, over the frequencies
  between the two limits instead (see below). The mean falls when the map
  is quieter overall or when less of the throttle range was flown (an empty
  bin counts as 0, in decibels as −40 dB); the peak is the strongest spot,
  usually a motor line or a resonance, and falls with a higher smoothing.
  The band starts at 100 Hz whatever the logging rate, so that a log of
  4 kHz compares with one of 2 kHz. The web edition of the reference tool
  starts at a tenth of half the logging rate instead (50 Hz on a 1 kHz log,
  100 Hz at 2 kHz, 400 Hz at 8 kHz): on a 2 kHz log the two programs print
  the same numbers, on any other log different ones, although the maps
  themselves are the same.
  Compare them between maps of the same smoothing and view: prefilt against
  gyro for what the filters remove, one log against another for what a change
  did.
- **Dimmed bins** have fewer segments than **Min segments**: there is no
  data there, not silence. Under the maps: per log how many bins are dimmed,
  and the value under the pointer ("23 %, 128 Hz: 0.13").

The control panel on the right (hover any field for its explanation):

- **Channel**: Gyro (default), D-term, P-term, PID sum, PID error, Setpoint;
  **Prefilt beside it** (the gyro only).
- **Decibels** (the reference tool's "PSD"): the second matrix of the same
  analysis, the mean of the segments' power density in decibels, on
  −40 … 10 dB; an empty bin is −40 dB. It shows the quiet parts of a map that the linear view leaves dark.
  The printed mean and peak are then those of the decibel map.
- **Colour scale**: *0 … 0.5* (*−40 … 10* in decibels), the fixed scale;
  *automatic*, the 99th percentile of the log's maps above 20 Hz, for a log
  so quiet that the fixed scale leaves it dark; or *typed in*, with **Colour
  max** (the linear view). With the automatic scale and several logs, **Link
  scales** gives every log the same ceiling, the largest of the automatic
  ones, so the same colour means the same value.
- **RPM overlay** (off by default; when the log has eRPM): one thin line per harmonic
  `k·rpm/60` at the mean speed of the motors (**Harmonics** = how many to
  draw, 0 = as many as the RPM filter removes); **Per motor** draws a
  coloured line per motor instead, with M1…Mn toggles; **Notches** (off by
  default) adds the static notch bands, the dynamic notch band and the RPM
  filter minimum. The noise
  ridge should sit on the fundamental line; if it is above or below,
  `motor_poles` or `rpm_min` is set wrong.
- **Zoom to the flown range** narrows the throttle axis from 0–100 % to the
  bins the logs sampled; **Max frequency** lowers the top of the frequency
  axis (auto: half the logging rate). Neither changes a map or its numbers.
- **< 100 Hz** (off by default) is the web edition's view below 100 Hz: every
  map shows 0 … 100 Hz (up to half the logging rate on a slower log), two
  dashed lines mark the **Freq lims** (two numbers in Hz, 20 and 60 by
  default, from 0 to half the logging rate, the low one never above the
  high one), and the printed `mean=… peak=…` are taken over the frequencies
  between the two limits, both included, instead of from 100 Hz up (in
  decibels with **Decibels**). The maps are the same; only the axis and the
  two numbers change. It replaces **Max frequency** while it is on, and the
  project file keeps it with its limits. The CLI gives the same numbers with
  `--freq-lims 20..60`.
- **Smoothing**: low, low-med, medium (default), med-high, high: how far a
  cell is spread over its neighbours. Higher reads calmer and lowers the
  peak; the mean moves little.
- **Min segments**: bins with fewer segments are dimmed towards black.

## 6. Freq × time

Spectrograms of roll, pitch and yaw of the **docked log** (the one in the
dock at the bottom; click another log's chip to show it): time across,
frequency up to half the logging rate. By default the unfiltered gyro
(**Prefilt**), where the motor noise shows as lines that follow the throttle.
Beside each row, the spectrum at the player's position; under the rows, the
throttle on the same time axis, so a burst of noise can be matched with what
the throttle did. It shows how the noise changes over the flight (motor
spin-up, propwash, resonances during certain manoeuvres). Manual markers from
the Spectrum tab show here too.

The map is computed as the web edition 1.0 of the reference tool computes
its own (DESIGN §6.5; decisions D-006 and D-015). A column is the spectrum
of 0.3 s of the log, zero-padded to a power of two (513 rows at 2 kHz), and
a cell is a **power density per Hz in decibels**, averaged along the
frequency; it is not an amplitude. At 2 kHz a steady tone of amplitude `A`
(in the channel's unit) reads about `20·log10(A) − 18.5` dB with the default
smoothing, so a line of 10 deg/s is at about 1.5 dB and one of 1 deg/s at
about −18.5 dB. The colours run from −30 dB (black) to 10 dB (brightest), the
same on every log. There is no linear colour: the map is in decibels by
definition. As in the web edition, the first few columns (ten at "max") show
the 0.3 s that *start* at their time, the later ones the 0.3 s around it, so
the very start of the map sits up to 0.15 s early. A short window still gets
a map, as long as it holds 0.3 s.

OpenPID draws the map of any stretch that holds a segment. The reference
tool of the calibration draws none for a stretch under about 9 s (decision
D-014): a short log is still shown here.

![Freq × time](screenshots/time.png)

The control panel on the right (hover any field for its explanation):

- **Channel** and **Prefilt** (the gyro only; off: the filtered gyro).
- **Colour scale**: **−30 … 10 dB** (default), on which every log reads
  alike; **automatic**, from the background noise to the strongest lines of
  the maps (the 30th and the 99.5th percentile of the decibels above 20 Hz),
  for a quiet log; or **typed in**, with **Z min** and **Z max**, the values
  drawn black and brightest (they start from the scale on screen).
- **Player**: **Play / Pause** advances the position in real time
  (× **Speed**, looping at the end), **< step / step >** move one column,
  **To start** rewinds; the **Position** slider and a click on a map (a
  finger drag in touch mode) scrub. The position is the Log viewer cursor: a
  cursor placed there moves the player and the player moves the cursor, so
  the epoch can be set from the place where the spectrum "lights up".
- **Time smoothing** (low, medium, high, max; max by default): how close
  the columns are, 0.3, 0.15, 0.06 or 0.03 s apart. Every column is still
  the spectrum of 0.3 s; nothing is averaged along the time, a higher level
  only draws more, overlapping, columns (and takes longer to compute).
- **Freq smoothing** (low, medium, high, max; medium by default): how many
  rows a cell is averaged over along the frequency, 3, 5, 11 or 21 (fewer at
  the bottom and the top of the axis). Higher reads calmer; it also lowers
  and widens a narrow line (at 2 kHz a tone reads 1.3 dB below its bin at
  "low" and 4.2 dB below it at "medium").
- **Max frequency**: auto (half the logging rate) or a lower top of the
  frequency axis.

## 7. Filter Sim

![Filter Sim](screenshots/filter.png)

The unfiltered gyro (`gyro.raw`) is run through a model of the filter chain
built from the log's settings (DESIGN §6.6): LPF1 (static or throttle-dependent),
LPF2, static notches, the RPM notch on the motor harmonics, the dynamic notch
that tracks the peaks. It needs a log with the unfiltered gyro: Betaflight ≥ 4.5
writes `gyroUnfilt`, older versions need `debug_mode = GYRO_SCALED`; ArduPilot
the batch sampler.

- **The filter chain** (left): magnitude, delay and phase against frequency
  for each part of the chain (each low-pass, the RPM notches, static and
  dynamic notches) and for the whole chain (thick line), at a typical moment
  of the flight: the mean throttle (for a throttle-driven LPF1), the mean
  speed of each motor (RPM notches), the median centre of each dynamic notch.
  The delay is the phase delay: how many milliseconds a sine of that
  frequency comes out late; the line above it gives it at 100 Hz. A notch
  delays the frequencies below its centre and leads those above it.
- **The printed delays** (the line "delay at 25 Hz"): the phase delay of
  each filter at 25 Hz and the phase lag it stands for there, as the
  reference tool's web edition 1.0 prints them; **Delay at** in the panel
  reads them at 1 Hz instead, the low end of the curve, where its version
  0.94 read them. Each part has its own beside its name in the legend (the
  RPM part adds every motor's notches), and the line under the legend gives
  the RPM notches harmonic by harmonic on one motor ("per motor: H1 150 Hz
  · 100 % 0.2179 ms · 1.961°, …"). The line gives the sum of the
  low-passes, the sum of the notches (RPM on every motor, static and
  dynamic) and both, each with its lag. These are the numbers to compare
  with the reference tool's filter simulator set to the same filters, loop
  rate and delay frequency.
- **The RPM notches fade** as the reference tool's web edition 1.0 draws
  them, in the curves and in the simulation on the right alike: every
  harmonic weighs from 0 at the RPM filter's minimum frequency to its full
  weight at the minimum plus the fade range, by the motor frequency (20 % at
  110 Hz for a minimum of 100 Hz and a fade of 50 Hz), and a motor below the
  minimum has no RPM notches at all. The firmware fades each harmonic by its
  own frequency; that only differs when the motors turn slower than the
  minimum plus the fade range, so the simulation still follows the logged
  filtered gyro as closely.
- **Two rates.** The curves on the left are the craft's filters as the craft
  runs them: each at the rate of the loop it runs in, read from the log's
  headers. On Betaflight 4.2 and later the second low-pass runs at the gyro
  rate and everything else at the PID loop rate; on older Betaflight and on
  every other firmware all of them are taken to run at the gyro rate (an
  assumption, not something the log says). The simulation on the right runs
  the same filters on the samples of the log, so at the rate of the log,
  which is usually lower. The two agree at low frequencies and part towards
  half the rate of the log, where a filter computed at the log rate is no
  longer the craft's. The line under the delays names the rates the curves
  were computed at, the line under the fit the rate of the simulation; hover
  over a part's name for its own rate. When the headers give no usable loop
  rate (none, or one below the rate of the log), the curves are computed at
  the rate of the log and the line says so.
- **On the log** (right): the spectrum and the time trace of the unfiltered
  gyro, the filtered gyro the log carries and the simulation. The **fit**
  line gives the residual `gyro.sim − gyro.filtered` in % of the filtered RMS
  (how well the model reproduces the firmware; 5–15 % is normal, the model
  runs at the log rate) and the delay of the simulation against the log; the
  panel's **Model** section has the same with the residual without any filter
  for comparison.
- **What-if** (panel): every field shows the log's value; a changed field
  becomes an override (its label turns the accent colour), recomputes the
  simulation and the curves, and the chain as flown stays as a dashed line.
  0 switches a stage off. **Reset to log** restores everything.
- The tab shows the docked log (the one in the timeline dock); the axis is
  chosen in the panel.

A typical use: remove LPF2 or raise LPF1 and see how much noise reaches the
PIDs (sim what-if against logged) before touching the firmware.

## 8. Motor noise (command line only)

`openpid run motor-noise <log>` prints, per motor, the gyro amplitude at the
motor's harmonics and its ratio to the mean of the motors (DESIGN §6.6); a
bent prop or a worn bearing shows as a motor with a ratio well above 1. The
speeds come from eRPM; without telemetry the estimate of section 9 is used
and there is one row for all motors.

There is no tab for it: the reference tool has no such screen, and the owner
removed the tab on 2026-11-10 (docs/design/motors-tab).

## 9. Motor speed without eRPM

`openpid run rpm <log>` estimates the motor speed from the peaks of the
`gyro.raw` spectrum (DESIGN §6.6): the candidates are the strongest peaks in
`rpm_min..rpm_max` and their harmonics, dynamic programming picks a continuous
path; the output carries the `confidence` of every frame and, when eRPM is
logged, a `median_error` for control. The filtered gyro is no use for this:
the RPM filter has already removed the peaks.

## 10. PID sliders

![PID sliders](screenshots/sliders.png)

A track per slider, for the docked log:

- **The dots under a track** are the positions the visible logs flew with,
  each in its log's colour: two tunes are compared by where their dots sit.
  Hover a track for the numbers.
- **The handle** is a what-if for the docked log. Move it (or type the number
  beside it) and the table "from the sliders" shows the gains it gives, with
  the changed ones highlighted, next to the gains as logged; the filter
  cut-offs the filter sliders give are under the tables.
- **The panel**: the slider model and the firmware, the PID mode (off / RP /
  RPY) and the D-term filter switch, **Reset to log**, **Firmware defaults**
  (when they differ from the log), and the list of sliders you changed.
- **The commands** under the tracks are ready for the firmware's CLI
  (select all, copy).

Which sliders: a Betaflight 4.3+ log has the firmware's own simplified
tuning, reproduced exactly. Any other log with PID gains (Betaflight 4.2,
INAV, Rotorflight, ArduPilot) has **ratio sliders** over the gains it flew
with: master (everything), P:D (D), P:I (I of roll and pitch), roll:pitch
(pitch) and yaw. At 100 % the gains are as flown; the result keeps the
firmware's precision (whole numbers on Betaflight, four decimals on
ArduPilot). They come without commands: type the gains into the firmware's
configurator.

The same in the terminal: `openpid sliders <log> --set simplified_master_multiplier=110`,
or `--set master_multiplier=110,pd_ratio=120` for the ratio sliders.

## 11. Setup info and Settings

- **Setup info**: one table for every visible log, a column per log and a
  row per fact, in four sections:
  - **Log check**: whether the log is fit for each analysis (the table of
    checks below), with the setting to change and a **Copy** button where
    something is missing;
  - **Decoder**: the profile, the samples and their step, the frames by
    kind, corrupt and desynchronised frames, skipped bytes, unmapped fields,
    the decoder's notes (batch sampler, the tail of another file, and so on);
  - **Setup**: the setup in plain words: firmware, board, log date, loop
    rates, PID gains, the gyro and D-term filters, the dynamic notch, the
    RPM filter, motors; and, on Betaflight 4.x logs, the tuning settings:
    rates, throttle curve, TPA, I-term relax, anti-gravity, throttle boost,
    feedforward, the simplified-tuning sliders, motor idle and battery (on
    other firmwares these are under All headers);
  - **All headers**: every header as logged (for ArduPilot every `PARM`).

  A row the logs do not agree in is tinted; **Differences only** leaves
  those rows (it needs two logs). **Search** leaves the rows whose name or
  value contains the text, so `dshot` finds both the ESC protocol and the
  `dshot_*` headers. The check boxes under Sections hide a section. A value
  that does not fit its column is shown whole on hover. **Copy the table**
  copies the rows shown as tab-separated text, for a spreadsheet or a
  message. The table is of the session shown in each log; the eye in the
  dock hides a log's column.

  ![Setup info](screenshots/setup.png)
- **Log check**: the checks and thresholds:

  | Check | Ok | Warning `[!]` | Failure `[x]` |
  |---|---|---|---|
  | rate — log rate | ≥ 1 kHz (≥ 950 Hz) | 500–950 Hz | < 500 Hz |
  | duration — session length | ≥ 20 s | 5–20 s | < 5 s |
  | raw — unfiltered gyro | present | — | missing: Filter Sim and the peak rule are unavailable |
  | rpm — motor eRPM | present | missing (the overlay uses the rpm estimate) | — |
  | frames — corrupt frames | < 0.5 % | 0.5–5 % | > 5 % |
  | gaps — timebase gaps | 0 | ≤ 3 | > 3 |
  | clock — time stamps against the header's rate | within 1 %, ≤ 1 % of the frames missing | otherwise | — |
  | sticks — step windows on roll and pitch | ≥ 10 | 5–9 | < 5: the step response is unreliable |
  | throttle — throttle range coverage | ≥ 30 % | 10–30 % | < 10 %: Freq × throttle is incomplete |
  | debug — `debug_mode` | informational | | |

  The overall mark is the worst of rate, duration and frames; the rest only
  warn. **clock**: OpenPID places every sample at its time stamp, on an even
  grid at the header's rate, and bridges a missing frame with a straight
  line. Another analysis tool that takes the samples one after the other at
  the header's rate puts a tone as far off as the clock runs off the header
  and joins the samples over a gap; when this check warns, its spectra and
  maps of the log differ from OpenPID's (on a log 2 % off, by 2 % in
  frequency and about 2 dB). Next to every fix is a **Copy** button: the command goes to the
  clipboard, ready for the configurator CLI. The Filter Sim tab shows the
  same fix when the raw gyro is missing. A log with several
  sessions is checked per session; the table shows the selected one.
- **Settings**: four cards, all in view. **Appearance**: theme (dark /
  light), plot colours, the **interface language** (English / Ukrainian,
  switched instantly; units and numbers do not change), touch mode at start.
  **Units**: deg/s or rad/s, g or m/s². **Targets**: the step response
  verdict thresholds, a preset (Freestyle, Racing, Cinematic) or your own
  values (section 3). **First run**: show the tour on the first log, show
  the tour now, reset the first-run state. Every row says what it changes
  when the pointer rests on it. **Reset to defaults** puts the settings back
  and keeps the list of recent files. Saved
  in `prefs.json` of the configuration directory (`~/.config/openpid`,
  `~/Library/Application Support/openpid`, `%APPDATA%\openpid`;
  `OPENPID_CONFIG_DIR` overrides it).

## 12. Comparing logs, projects, export

- **Several logs** (up to 8): **Open log…**, **+** in the top bar or dropping files
  into the window opens every log in its own slot A…H with its own colour (Blackbox
  Explorer's palette by default; Settings → Appearance → **Plot colours** →
  **Colour-blind safe** switches to the Okabe–Ito palette and viridis
  heatmaps). Line tabs (Log
  viewer, Step response, Spectrum, Filter Sim) overlay every slot on one plot;
  panel tabs (the heatmaps, Advice) put
  the panels side by side: two across the full width, more in a scroll. In the
  dock, for the docked log: the eye (show / hide), solo (this slot only;
  pressing it again shows every slot) and the cross (close; the other letters do
  not change). Every slot has its own epoch: dock the log to set it. The first loaded slot is the reference for the
  channel list, the PID sliders and the export file names.
- **··· → Project → Save as…** writes `.openpid.json`: the logs (paths relative to
  the project file), sessions, epochs, the tab, touch mode and every tool
  parameter; **Open…**, dropping the file or a command-line argument restores
  the view. `openpid run step --project flight.openpid.json` takes the first
  log of the project, its session, epoch and parameters. A project keeps every
  slot with its letter and visibility (schema v2; v1 files are read).
- **··· → Export → Plot as PNG…** saves the tab area; **<slot> result as JSON…** the
  analysis result exactly as `openpid run …` prints it. For the heatmaps
  `openpid run thr-heatmap <log> --png out.png` writes the grid as an image
  (the linear map on 0 … 0.5 as the tab draws it by default; `--db` the
  decibel map on −40 … 10 dB).

## 12a. Advice — recommendations with evidence

![Advice](screenshots/advice.png)

The **Advice** tab (and `openpid run recommend <log> [--epoch A..B]`) runs
three conservative rules and shows the proposals (`path`, `from`, `to`,
`rationale`, `confidence`) together with the evidence of every rule, the ones
that proposed nothing included:

- **overshoot**: a step-response overshoot above 15 % on an axis with
  non-zero D, when the D-term is not noisy (the PSD level of `pid.d` at
  150–400 Hz against 5–30 Hz below −15 dB) → `pid.<axis>.d` +10 %; a noisy
  D-term gets the advice to lower the D-term filter first; yaw without D is
  left alone.
- **peak**: the most prominent raw-gyro peak above 80 Hz (≥ 8 dB) that no
  static notch, dynamic-notch range or RPM filter covers → widen the dynamic
  notch range or put a static notch on the peak.
- **gyro-lpf**: when the raw-gyro noise in the "cutoff…2×cutoff" band is 10 dB
  below the low band (10…cutoff/2) → static LPF1 cutoff ×1.25 (less phase
  delay; the explanation gives the milliseconds before and after).

On the tab every visible log has its column:

- a **card per proposal**: the setting in words ("Roll D"), the value now and
  the value proposed, how sure the rule is, the reason, the firmware's
  command with **Copy**, and **Show on Step response** / **Show on Spectrum**,
  which opens the tab the proposal was read from;
- **Checked**: what every other rule saw, with a tick (the rule is
  satisfied), a dash (not judged: no data for it, or it does not apply) or
  "!" (something is off but there is no setting to propose, for example an
  overshoot with a D-term too noisy to raise D);
- the commands of all the proposals together, ready for the Betaflight CLI.

The rule thresholds are in the panel (**Overshoot limit**, **D step**, **Peak
prominence**, **LPF headroom**) and are saved in the project; **Checks without
a proposal** hides the Checked list. Export → JSON gives the same result. In
the CLI, `--cli` prints the evidence as comments and
the `set … / save` commands for the Betaflight CLI instead of JSON (the same
name table as `openpid diff --cli`). The commands are written by the firmware
profile of the log: Betaflight logs get them; for INAV, Rotorflight, EmuFlight
and ArduPilot logs the tab shows the proposals in the firmware's own numbers
and says that there are no ready commands, and `--cli` ends with an error
instead of printing Betaflight commands for another firmware. The rules are
hints with evidence, not an autotune: apply one change at a time and check it
with a new log.

## 13. CLI equivalents

| Tab | Command |
|---|---|
| Log viewer | `openpid info <log>`, `openpid decode <log> --scaled` |
| Log check | `openpid info <log>`: the `fitness` block (the `fitness` field with `--json`) |
| Step response | `openpid run step <log> --axis pitch --epoch 2..12` (`--json` carries `verdicts` against the project's targets, or the defaults, and `performance`: `rise_ms`, `bandwidth_hz`, `sensitivity_db`, `sensitivity_hz`, `phase_margin_deg`, `crossover_hz`) |
| Spectrum | `openpid run psd <log> --channel gyro.raw.roll` (`--method density` for the power density, `--smoothing high` for another level of the curve: low, medium, high or max) |
| Freq × throttle | `openpid run thr-heatmap <log> [--smoothing medium] [--db] [--freq-lims 20..60] [--png out.png]` (the JSON carries `mean`, `peak`, `mean_db`, `peak_db`, `counts`, `grid` and `grid_db`; with `--freq-lims` also `freq_lims`, the numbers between the two frequencies) |
| Freq × time | `openpid run stft <log> --channel motor.0 [--smooth-freq low\|medium\|high\|max] [--smooth-time …] [--png out.png]` |
| Filter Sim | `openpid run filter-sim <log> --set lpf1_hz=100,lpf1_type=1` (`response` carries, per part, `rate` — the rate its curves were computed at and where it comes from — and `printed` — its delay `delay_ms` and lag `lag_deg` at `delay_at_hz`, 25 Hz unless `--set delay_at_hz=1` — with `harmonics` for the RPM notches, and `printed_lowpass`, `printed_notch`, `printed_total` and `delay_100hz_ms` of the chain; `fs` is the rate of the simulation) |
| Motor noise (no tab) | `openpid run motor-noise <log>` |
| Motor speed without eRPM | `openpid run rpm <log>` |
| PID sliders | `openpid sliders <log> --set …` |
| Settings diff of two logs | `openpid diff <logA> <logB> [--session N --session-b M] [--cli \| --json]` |
| Advice | `openpid run recommend <log> [--epoch A..B] [--cli]` |
| Synthetic log | `openpid gen --example > spec.json; openpid gen spec.json --out synthetic.csv` (a CSV for OpenPID), or `--out synthetic.bbl` (a Betaflight Blackbox log with the firmware's frames and the header lines the spec defines, for tools that read them; `--firmware 4.5` writes the format of that release instead of 2025.12: 4.2, 4.3, 4.4, 4.5, 2025.12, 2026.6 or 2026.12-dev) |

`--session N` picks the session, `--epoch A..B` the seconds, `--epoch auto`
trims the take-off and landing, `--epoch active` takes the most active 20 s,
`--epoch ends` leaves out the first and the last second (the chosen window is
printed to stderr), `--out` writes to a file.

## 13a. Keyboard shortcuts

The reference is `?` (or `Ctrl+/`, `F1`, the **Help → Keyboard shortcuts**
menu); every button with a key shows it in its tooltip. `Cmd` on macOS, `Ctrl`
on Windows/Linux. Single keys (`1`…`=`, `?`, `Space`, `,`, `.`, `Home`,
`R`, `P`, `Y`, `Shift+A`, `Esc`) work only while no text field has the keyboard: in a field,
`2` types a digit and `Esc` leaves the field.

| Action | Key |
|---|---|
| Tabs in order (Log viewer … Settings) | `1`…`9`, `0` (10th, Settings) |
| Next / previous tab (wrapping) | `Ctrl+Tab` / `Ctrl+Shift+Tab` |
| Open a log into the first empty slot | `Ctrl+O` |
| Open a log to compare (into the slot after the last loaded one) | `Ctrl+Shift+O` |
| Close the last opened slot | `Ctrl+W` |
| Project: save as… / open… | `Ctrl+S` / `Ctrl+Shift+S` |
| Export the tab as PNG | `Ctrl+E` |
| Keyboard reference (show/hide) | `?`, `Ctrl+/`, `F1` |
| Close the reference | `Esc` |
| Player on Freq × time: play/pause, column back/forward, to start | `Space`, `,` / `.`, `Home` |
| Epoch: whole log for every slot | `Shift+A` |
| Touch mode | `Ctrl+T` |
| One axis at full height (again: all three) | `R`, `P`, `Y` |

The digits follow the order of the tabs in the top bar; when a tab is added,
the table is updated with it.

## 14. When something is off

| Symptom | Cause and what to do |
|---|---|
| "no unfiltered gyro in this log" | Enable `gyroUnfilt` in the blackbox fields (BF 4.5+) or `debug_mode = GYRO_SCALED`; on ArduPilot `INS_LOG_BAT_MASK`. |
| No RPM overlay | The log has no eRPM (DShot telemetry off). The speed can be estimated (`run rpm`). |
| Step response: "in none of N windows was the stick 20 deg/s from its centre" | The epoch has no manoeuvres; pick a span with stick movement. |
| Freq × throttle almost empty | A short flight or a narrow throttle range: the line under the maps says how many throttle bins have too few segments. On a quiet log the fixed colour scale can leave the maps dark: choose **Colour scale** *automatic*, or **Decibels**. |
| The log opened with "corrupt frames" in Setup info | Corrupt frames are skipped; many of them point at the card or the log rate (see docs/BLACKBOX-VERSIONS.md). |
| ArduPilot: a stair-stepped setpoint | `RATE`/`PIDR` are written at 10 Hz; enable `ATTITUDE_FAST` and `PID` in `LOG_BITMASK`. |

The screenshots are refreshed by `tools/screenshots.sh` (Xvfb + ImageMagick)
on the Betaflight 2025.12 fixture.

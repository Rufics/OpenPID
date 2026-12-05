# Log viewer tab

The owner's remark (2026-11-09, #33, PR #143): rework every analysis tab in the
axis-row layout ([axis-layout](../axis-layout/README.md)), one tab at a time
with the owner's approval; five conceptually different designs per change;
check every screen against the reference tool's tutorial video.

## Cause

Measured at 1280 × 800 on `betaflight-2025.12.2-btfl_027.bbl` before this change:

- **Everything on one y axis.** Gyro, setpoint and throttle of roll shared
  one plot (−800 … 300 deg/s and 0–100 %); pitch and yaw took three more
  clicks among the channel chips and then sat on the same axis.
- **70 channel chips above the plot** in a wrapping block of five lines
  (≈ 150 px), the cursor buttons under them.
- **No values at the cursor**: the cursor only set the epoch.

The reference video (its log viewer, 1:00–4:20) shows roll, pitch and yaw
rows at one scale (the "y scale" field, ± 500 by default), a throttle /
motor row under them, a checklist of quantities (Gyro prefilt, Gyro, P, I, D
prefilt, D, F, Set point, PID sum, PID error, Motor 1–4, RPM 1–4, Throttle,
Test signal, Debug) whose names are drawn in their line colours, the
trimmed-off parts of the log greyed, and the values at the cursor.

## Options

Five designs on the same data (btfl_027; B = Betaflight 4.5.1, session 1),
mocked up in the shell:

![The five designs](variants.jpg)

| | Design | Pros | Cons | Eff | Disc | Conv | Kbd | Touch | Cost | Score |
|---|---|---|---|---|---|---|---|---|---|---|
| L1 | The reference layout: the checklist in a column on the left, R/P/Y + throttle/motors, the panel on the right | the reference tool's screen | two side columns narrow the plots; controls in two places, against the panel rule | 4 | 5 | 5 | 4 | 3 | 2 | 45 |
| **L2** | **R/P/Y + throttle/motors; the checklist in the right panel; the values at the cursor on each row** | **the reference content in the shell's layout; full width with the panel folded; legend and read-out in one** | **the checklist folds away with the panel** | **5** | **4** | **4** | **4** | **4** | **3** | **46** |
| L3 | A row per quantity group (gyro, setpoint, PID terms, motors), the axes as colours | Blackbox Explorer's way | the axes, the main reading, mix in one row; PID terms of one axis at a time | 3 | 3 | 3 | 4 | 4 | 3 | 36 |
| L4 | L2 with every visible log overlaid on each row | logs compared in one view | flights have their own time axes; lines of two logs tangle | 3 | 4 | 3 | 4 | 4 | 2 | 37 |
| L5 | One plot as before, the channels as removable chips, an overview strip | cheapest | one y axis for everything, the cause of the complaint | 2 | 3 | 2 | 4 | 4 | 5 | 33 |

## Decision (2026-11-10)

**L2**: the reference tool's rows and quantities, with every control in the
right panel as on the other reworked tabs.

## Implementation requirements

- `log_tab.rs`: `control_panel`; rows of the docked log: roll, pitch and yaw
  at ± `Y scale` (deg/s, 500 by default, in the chosen rate unit), then a
  row for the throttle and the motors (0–100 %), a row for the motor speeds
  (in revolutions per second, Hz, since the owner's decision D-010 of
  2026-11-16; the log holds rpm), one for the debug values and one for "Other channels", each only when
  chosen and logged. Every row has the same y-axis width (`Y_AXIS_W`) and
  the rows link the time axis and the pointer; pan and zoom move time only.
- **Quantities** (`LogQuantity`, `LogDisplay::quantities`): Gyro, Gyro
  prefilt, P, I, D, F, Setpoint, PID sum, PID error on every axis; Motors,
  Throttle, Motor speed, Debug in their rows. Default Gyro, Setpoint, Motors,
  Throttle, as the reference tool. The checkbox names carry the line colours
  (Blackbox Explorer's palette, or the colour-blind safe one); a quantity the
  log lacks is greyed with "not in this log". The setpoint is drawn under
  the gyro.
- **Read-out**: the names of a row's lines in their colours at its top left,
  with the value at the cursor once there is one (legend and read-out in
  one).
- **Other channels** (`Tools::viewer_channels`, empty by default): a folded
  list with a filter; channels a quantity already draws are not repeated.
- **Epoch**: the parts outside the docked log's epoch are dimmed, its
  bounds drag on any row; the cursor (click, tap, long press) gives
  **Position** in the panel and **start = cursor** / **end = cursor**.
- One log at a time, the docked one, as on Freq × time.
- **Line smoothing** (`LogDisplay::smoothing`, `LineSmoothing`; the owner's
  decisions D-011 = C, 2026-11-17, and D-015 = A, 2026-11-27: OpenPID
  follows the reference tool's web edition 1.0): a list in the panel under
  Y scale with the web edition's levels Off (the default), 2, 5, 10 and 20.
  Level S is a centred moving average over `2·floor(S/2) + 1` samples
  (3, 5, 11, 21; `openpid_dsp::smooth::CutMovingAverage`), cut at the
  log's ends: there the mean is over the samples that exist, so a ramp
  0, 1, 2, … of 7 000 samples starts at 5 and ends at 6 994 at level 20,
  and a one-sample pulse of height P becomes P/3, P/5, P/11 or P/21, as
  round W2 found the web edition draws them. Invalid samples take no part
  and stay invalid. The width is counted in samples. The smoothing applies
  to every line drawn and to the values at the cursor, never to the
  channels, the analyses or the exports. A line is smoothed in chunks of
  4096 samples as they come into view (each window reaching its `h`
  samples beyond, with running sums) and kept until the level or the log
  changes (`SmoothCache`), so panning and redrawing cost nothing more; off
  frees them. Version 0.94 of the reference tool smoothed with a local
  quadratic regression over 11 … 81 samples ("low" … "high"); OpenPID
  followed it under D-011 until D-015.
- **Period** (`ViewerState::period`, `ViewerState::mark_s`; D-011 = C): a
  check box under the cursor rows. While it is on, a click, a tap or a long
  press places a second mark (the first one places the cursor when there
  is none), drawn through every row like the cursor in vermilion; the panel
  reads "Δt = 6681 ms · 0.1497 Hz" (whole milliseconds from 100 ms, else
  one decimal; the frequency to four significant digits). Off removes the
  mark. Both marks are display state, not saved.

## Tests

`log_tab_stacks_the_axes_with_the_motors_and_reads_the_cursor` (rows and
their lines, the setpoint first, ± 500 by default, P-term and Motor speed
added, the speeds in Hz, Debug greyed, other channels without repeats, Y scale 250, a click
places the cursor); `channel_filter_and_toggles_edit_the_channel_list`
(folded list, filter); `cursor_buttons_set_the_epoch`,
`epoch_bounds_can_be_dragged_on_the_plot` and
`horizontal_pinch_zooms_time_only_and_a_long_press_places_the_cursor`
unchanged in behaviour. D-011 and D-015:
`line_smoothing_smooths_what_the_rows_draw` (the five levels Off, 2, 5, 10
and 20, Off by default, level 20 draws the moving average of 21 samples
and reads the cursor from it, the channel untouched, the motors smoothed
too), `period_places_a_second_mark_and_reads_out_the_time`,
`a_long_press_places_the_second_mark`, `the_period_read_out`, and the
pulse, cut-end (the ramp's 5 and 6 994), part-of-the-series,
invalid-sample, "off" and noise tests of `openpid_dsp::smooth`.

## Implementation

btfl_027, the cursor at 14.2 s:

![btfl_027](one-log.jpg)

Betaflight 4.5.1 with P-term, D-term and the motor speeds (the picture is
older than D-010: its speed row is still in rpm):

![4.5.1](terms.jpg)

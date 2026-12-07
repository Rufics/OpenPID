# OpenPID — design

Status: v0.4 (2026-11-04), phases 0 and 1 implemented (see §12); the development process and style are in `CONTRIBUTING.md`, `docs/STYLE.md`, `docs/RELEASING.md`.

OpenPID is a cross-platform (macOS / Windows / Linux) Rust tool for decoding flight-controller blackbox logs, navigating them and helping with PID and filter tuning. The functional reference is PIDtoolbox / PIDtoolbox Pro, but every line of code (decoder, mathematics, GUI) is our own.

---

## 1. Goals and principles

| # | Principle | What it means in practice |
|---|-----------|---------------------------|
| P1 | **Rust only, minimal dependencies** | Dependencies only where an own implementation is unreasonably expensive or dangerous (GPU / window system, FFT, serialisation). Every dependency is recorded in an ADR with its reasoning. Pulling in C/C++ transitively is forbidden (except the OS system APIs). |
| P2 | **Trustworthy mathematics** | `f64` in every computation; units in the types; explicit validity masks instead of "silent" NaN; every algorithm has reference tests against an independent implementation (NumPy/SciPy scripts in `tools/reference`, development only). |
| P3 | **Extensible without rewriting the core** | Log format, firmware, analysis, recommender (autotune), exporter: everything plugs in through traits and registries. Adding a format = adding a crate that implements `LogFormat`. The core (`openpid-core`) knows nothing about Betaflight. |
| P4 | **One engine, many front-ends** | GUI, CLI and tests use the same pipeline. The GUI only presents data; there is no mathematics in it. |
| P5 | **Honest with the user** | Corrupt frames, gaps, an unstable sample rate, unknown fields are shown, not hidden. Every plot states which parameters it was computed from. |
| P6 | **Cross-platform and touch from day one** | One binary per platform, GPU rendering, multi-touch (pinch zoom, two-finger pan), large touch targets in "touch mode". |

Non-goals (at this stage): a web version, mobile platforms, real time with the FC over USB (the architecture does not block it, see §9).

---

## 2. Functional scope

The mapping to the PIDtoolbox / Pro feature table and the phase plan.

| Feature | PTB | Pro | OpenPID phase | Note |
|---------|:---:|:---:|:---:|------|
| Log viewer (time plots, A/B) | ✓ | ✓ | 1 | Two logs A/B side by side, as in PTB |
| Step response | ✓ | ✓ | 1 | spectral division in windows, as the reference tool; Wiener deconvolution as a second method (§6.2) |
| 2D spectral analyzer (PSD) | ✓ | ✓ | 1 | Welch |
| Freq × throttle heatmap | ✓ | ✓ | 1 | §6.4 |
| Freq × time heatmap (STFT) | ✓ | ✓ | 1 | §6.5 |
| PID slider tool | ✓ | ✓ | 1 | The firmware's own sliders through its profile (Betaflight simplified tuning), else ratio sliders over the logged gains (`RatioSliders`), as the reference tool's slider tool; every log's position on one track per slider |
| Multi-firmware support | ✓ | ✓ | 0→2 | Betaflight/EmuFlight/Rotorflight: phase 0; ArduPilot done (ADR-0010, `docs/ARDUPILOT.md`), then INAV: phase 2; KISS/Fettec/QuickSilver when samples exist (decision Q2) |
| RPM / dyn-notch overlay 2D | — | ✓ | 2 | Needs eRPM (DShot telemetry) and the pole count |
| 3D surface of freq × throttle | — | — | — | Built as a tab, then removed on 2026-11-10 at the owner's decision: the reference tool's tutorial shows no 3D view, and the row had been listed as a Pro feature without a source |
| RPM estimator | — | ✓ | 2 | Motor speed from the noise peaks when there is no telemetry |
| Filter sim | — | ✓ | 2 | `gyroUnfilt` through a model of the firmware filters |
| Test signal generator | — | ✓ | 2 | Synthetic signals to check filters and algorithms |
| Motor / prop noise | — | — | 2 | Our own, command line only (`openpid run motor-noise`). It was listed as a Pro feature by mistake; the reference tool has no such screen, and the tab was removed on 2026-11-10 |
| Dynamic spectrum player | — | ✓ | 2 | Animated playback of the STFT over time |
| Recommendations / autotune | — | — | 3 | Our own extension: `Recommend` (rules with evidence), the Advice tab, export to the Betaflight CLI |
| Export (CSV/JSON/PNG, CLI diff) | partly | partly | 1 | CSV/JSON/PNG from the GUI and CLI; `openpid diff` and `--cli` are phase 3 |
| Headless CLI | — | — | 0 | For CI, scripts and golden tests |

---

## 3. Top-level architecture

```
                 ┌──────────────────────────────────────────────┐
                 │               openpid-app (GUI)              │
                 │  egui/eframe · views · touch · state/cache   │
                 └───────────────┬──────────────────────────────┘
                                 │ only types from core/analysis
┌──────────────┐   ┌─────────────┴────────────┐   ┌──────────────────┐
│ openpid-cli  │──▶│     openpid-analysis     │◀──│  openpid-sim     │
│ (headless)   │   │ step · spectral · heat · │   │ filter sim · gen │
└──────┬───────┘   │ notch overlay · metrics  │   └────────┬─────────┘
       │           └─────────────┬────────────┘            │
       │                         │                         │
       │           ┌─────────────┴────────────┐            │
       │           │       openpid-dsp        │◀───────────┘
       │           │ fft · windows · welch ·  │
       │           │ deconv · filters · resamp│
       │           └─────────────┬────────────┘
       │                         │
       │           ┌─────────────┴────────────┐
       └──────────▶│       openpid-core       │
                   │ FlightLog · Channel ·    │
                   │ units · traits · registry│
                   └─────────────┬────────────┘
                                 │ impl LogFormat / FirmwareProfile
      ┌──────────────┬───────────┴──────────┬──────────────────┐
      │ fmt-blackbox │ fmt-blackbox-csv     │ fmt-ardupilot …  │
      │ (BF/Emu/RF/  │ (blackbox_decode     │ (phase 2)        │
      │  INAV binary)│  output, for tests)  │                  │
      └──────────────┴──────────────────────┴──────────────────┘
```

Cargo workspace:

```
openpid/
├─ Cargo.toml                 # workspace, [workspace.dependencies], lints
├─ crates/
│  ├─ openpid-core/           # domain model, traits, registries, errors
│  ├─ openpid-dsp/            # pure mathematics, no I/O
│  ├─ openpid-analysis/       # analyses on top of core + dsp
│  ├─ openpid-sim/            # filter simulation, signal generator
│  ├─ openpid-fmt-blackbox/   # own binary Blackbox decoder, and a writer of Betaflight logs
│  ├─ openpid-fmt-csv/        # CSV from blackbox_decode (compatibility)
│  ├─ openpid-probe/          # calibration probes: flights of exactly known content (ADR-0006)
│  ├─ openpid-cli/            # the `openpid` binary
│  └─ openpid-app/            # the `openpid-gui` binary
├─ tests/
│  ├─ logs/                   # reference logs (small, several firmwares)
│  └─ golden/                 # expected analysis results (JSON)
├─ tools/
│  └─ reference/              # Python scripts that generate the references (dev only)
└─ docs/
   ├─ DESIGN.md
   └─ adr/
```

Dependency rules between the crates (checked in CI through `cargo deny` and an own script):

- `core` depends on nothing in the workspace.
- `dsp` depends only on `core` (for the unit types) and `rustfft`.
- `fmt-*` depend only on `core`.
- `analysis`, `sim` → `core`, `dsp`.
- `probe` → `core`, `analysis`, `fmt-blackbox` (it writes its flights as logs and analyses them as any log); nothing depends on it.
- `app`, `cli` → everything above; **nothing depends on `app`**.

---

## 4. Domain model (`openpid-core`)

### 4.1 The canonical log representation

```rust
/// One file may hold several flights (sessions), like a .BBL with several logs.
pub struct LogFile {
    pub source: SourceInfo,            // path, size, hash
    pub sessions: Vec<FlightSession>,
}

pub struct FlightSession {
    pub id: SessionId,
    pub firmware: FirmwareInfo,        // vendor, version, target, date
    pub settings: Settings,            // typed settings (PID, filters, rates, …)
    pub raw_headers: Vec<(String, String)>, // every header as is
    pub timebase: Timebase,            // nominal step, actual step, jitter, gaps
    pub channels: ChannelSet,          // every data series
    pub events: Vec<Event>,            // E frames: arm/disarm, inflight adjust, logging resume, …
    pub flight_modes: Vec<ModeChange>, // flight modes over time, decoded per firmware
    pub diagnostics: Diagnostics,      // corrupt frames, resyncs, unknown fields
}
```

**The session is the only thing consumers read** (ADR-0015). The core owns
the model and every lookup on it (`sample_at`, `flight_modes_at`,
`mode_changes`, `sticks_at`); a format crate is a reader (bytes to raw
records), a firmware profile (the only place that knows a firmware: fields,
scales, settings, derived channels, mode words) and a session builder; the
analysis, the simulator and the app never branch on the firmware.

**Flight modes** are one set of values for every firmware (`FlightMode`: Arm,
Angle, Horizon, AirMode, AltHold, PosHold, ReturnHome, GpsRescue, Failsafe, …,
`Other(name)` for the rest). The profile turns the firmware's mode word into
them (`BoundProfile::flight_modes`): the mode-box mask of
`flightModeFlags` by box list and version (Betaflight, Cleanflight, INAV,
Rotorflight; EmuFlight and unknown firmware: ARM, ANGLE, HORIZON, the other
bits numbered), the `ArduPilot` mode number by vehicle (arming from its `EV`
messages); the CSV reader takes the `flightModeFlags` names.

**Sticks** are the channels `stick.roll`, `stick.pitch`, `stick.yaw` (−100 …
100 %: right, forward, right positive) and `stick.throttle` (0 … 100 %; the
collective on a helicopter), derived by the profile: `rcCommand` on the
Cleanflight family (±500 full deflection, yaw stored inverted), `RCIN` by
`RCMAP_*` and `RCn_MIN / MAX / TRIM / REVERSED` on `ArduPilot` (pitch
negated).

A **channel** is one series with one unit:

```rust
pub struct Channel {
    pub id: ChannelId,
    pub unit: Unit,                    // DegPerSec, Percent, Us, Raw, Rpm, Volt, …
    pub data: Series,                  // f64 + validity mask + time index
    pub origin: Origin,                // Logged | Derived { from: Vec<ChannelId>, by: &'static str }
}

/// A semantic identifier, independent of the firmware.
pub enum ChannelId {
    Time,
    LoopIteration,
    Gyro { axis: Axis, stage: GyroStage },     // Raw | Scaled | Filtered
    Setpoint { axis: Axis },
    PidTerm { axis: Axis, term: PidTerm },     // P | I | D | F | S(um)
    PidError { axis: Axis },                   // derived
    RcCommand { ch: u8 },
    Throttle,                                   // derived, 0..100 %
    Motor { idx: u8 },
    Erpm { idx: u8 },
    Debug { idx: u8 },                          // raw debug[n]
    Battery(BatteryField),
    Custom(Arc<str>),                           // everything the format could not map
}
```

The key idea: **a `fmt-*` crate maps the fields of a specific firmware to `ChannelId`**, and every analysis works with `ChannelId` only. For example, in Betaflight 4.x `gyroUnfilt[0]` → `Gyro{Roll, Raw}`, while in older versions the same data sits in `debug[0..2]` with `debug_mode=GYRO_SCALED`; that knowledge lives in the `FirmwareProfile`, not in the analyses.

### 4.2 Timebase

Blackbox does not guarantee a uniform step: there is jitter, dropped frames, `I`/`P` intervals, resync after corruption. The policy:

- The **actual** timestamps (`time` in µs, i64) of every frame are kept.
- `Timebase` holds the nominal step (from `looptime × pid_process_denom × P-interval`), the median actual step, the maximum jitter and the list of gaps.
- For the spectral analyses the series is **resampled** onto a uniform grid (linear interpolation within the tolerance; gaps longer than `gap_tolerance` are marked invalid and excluded from the segments). This happens once in `analysis::Prepared` and is cached.
- All of it is visible to the user on the Setup info tab ("Decoder": samples, sample step, gaps).

### 4.3 Settings

A typed structure with optional fields (`Option<T>`), filled in by the `FirmwareProfile`:

```rust
pub struct Settings {
    pub pid: PerAxis<PidGains>,          // P, I, D, D_min/D_max, F in the firmware's numbers
    pub pid_step: Option<f64>,           // their smallest step: 1 on Betaflight, 0.0001 on ArduPilot
    pub gyro_filters: FilterChain,       // lowpass1/2 (type, cutoff, dyn min/max), notch, dyn-notch, rpm-notch
    pub dterm_filters: FilterChain,
    pub rates: RatesProfile,
    pub motor: MotorConfig,              // protocol, poles, kv?
    pub loop_rates: LoopRates,           // gyro rate, pid rate, log rate; which loop the gyro's filters run in
    pub extra: BTreeMap<String, String>, // everything not mapped
}
```

All mapping goes through explicit `header_name → setter` tables, so adding a parameter is a local change.

### 4.4 Extension traits

```rust
/// A log file format.
pub trait LogFormat: Send + Sync {
    fn id(&self) -> &'static str;                       // "blackbox-binary"
    fn sniff(&self, head: &[u8], name: &str) -> Confidence;
    fn open(&self, src: &dyn ByteSource, opts: &OpenOptions) -> Result<LogFile, FormatError>;
}

/// A firmware family (and its versions): which logs are its own, and the profile of one of them.
pub trait FirmwareProfile: Send + Sync {
    fn id(&self) -> &'static str;                       // "betaflight"
    fn score(&self, fw: &FirmwareInfo, headers: &RawHeaders) -> Option<u8>;
    /// Reads the firmware version and the headers once (ADR-0015, #144).
    fn bind<'a>(&self, fw: &'a FirmwareInfo, headers: &'a RawHeaders) -> Box<dyn BoundProfile + 'a>;
}

/// The profile of one log: field mapping, units, settings, what its firmware can be told.
pub trait BoundProfile {
    fn map_field(&self, field: &str) -> Option<FieldMapping>;        // channel, unit, scale, offset
    fn settings(&self) -> Settings;
    fn derive(&self, session: &mut FlightSession);      // throttle %, pid error, gyro stage, the sticks, …
    fn flight_modes(&self, word: i64) -> Vec<FlightMode>;            // a box mask or a mode number
    fn slider_model(&self) -> Option<Box<dyn SliderModel>>;          // for the PID slider tool
    fn exporter(&self) -> Option<Box<dyn Exporter>>;                 // proposals / a diff as the firmware's commands
}

/// A computation over a session. A pure function of (data, parameters).
pub trait Analysis: Send + Sync {
    type Params: Clone + Hash + Serialize + Default;
    type Output: Serialize;
    fn id(&self) -> &'static str;
    fn requires(&self) -> &'static [Requirement];      // which ChannelIds are needed
    fn run(&self, ctx: &AnalysisCtx, p: &Self::Params) -> Result<Self::Output, AnalysisError>;
}

/// Recommendations of setting changes (autotune and the like), phase 3.
pub trait Recommender: Send + Sync {
    fn id(&self) -> &'static str;
    fn recommend(&self, s: &FlightSession, results: &ResultStore) -> Vec<Proposal>;
}

/// Proposals and setting diffs as text for the firmware of one log; created
/// by that log's `FirmwareProfile`, so it knows the version's setting names.
pub trait Exporter: Send + Sync {
    fn id(&self) -> &'static str;                       // "betaflight-cli"
    fn label(&self) -> &'static str;                    // "Betaflight CLI", shown to the user
    fn export(&self, proposals: &[Proposal]) -> Result<String, ExportError>;
    fn diff(&self, diff: &[HeaderDiff]) -> String;
}
```

The registries (`FormatRegistry`, `ProfileRegistry`, `AnalysisRegistry`, …) are filled statically in `openpid-app`/`openpid-cli` through an own `inventory`-like mechanism (a plain `fn builtin() -> Vec<Box<dyn …>>`, no macros, no dynamic loading). Dynamic plugins (WASM / cdylib) are deliberately postponed: they add an ABI surface and dependencies; when needed they can be added later as one more `LogFormat`/`Analysis` adapter without changing the traits.

### 4.5 Why this is "OOP" in Rust

We follow the principles, not the inheritance syntax:

- **Dependency inversion**: the core depends on abstractions (traits), the concrete firmwares and formats depend on the core.
- **Open/closed**: new formats, analyses and recommenders are new types; existing code does not change.
- **Single responsibility**: a crate is one responsibility (format, mathematics, analysis, GUI).
- **Composition over inheritance**: the `FirmwareProfile` for EmuFlight/Rotorflight *delegates* to the Betaflight profile and overrides only the differences.
- **Types as documentation**: units, axes and filter stages are encoded in enums; a raw gyro cannot be passed where a filtered one is expected by accident.

---

## 5. The Blackbox decoder (`openpid-fmt-blackbox`)

An own implementation from the public specification (Betaflight "Blackbox Logging Internals"; the reference implementation is Blackbox Explorer's `flightlog_parser.js`, the test oracle of ADR-0005).

- **Input**: `&[u8]` (through `memmap2` for big files, or read whole), zero-copy, no intermediate strings.
- **Container**: one file → N logs, separated by the header marker `H Product:Blackbox flight data recorder by Nicholas Sherlock`. Supports `.BBL/.BFL/.TXT` and SD-card dumps with garbage between the logs.
- **Headers**: `H Field I name/signed/predictor/encoding`, `H Field P predictor/encoding`, `H Field S …`, `H Field G/H …`, `I interval`, `P interval`, `P ratio`, `Data version`, `minthrottle`, `vbatref`, `gyro_scale`, `motorOutput` and every other one are kept raw and handed to the `FirmwareProfile`.
- **Frames**: `I` (intra), `P` (inter), `S` (slow), `G`/`H` (GPS), `E` (events). Predictors 0–10, encodings 0–10 (SignedVB, UnsignedVB, Neg14, EliasDelta u/s, TAG8_8SVB, TAG2_3S32, TAG8_4S16, Null, TAG2_3SVariable). Every encoding is a separate function with property tests (an encoder in the tests → decoder → identity).
- **Robustness**: frame validation by the next byte (it must start a known frame), monotonicity checks of `loopIteration`/`time`, resync at the next `I` frame, corruption statistics in `Diagnostics`. Fuzzing of the decoder is mandatory because the input is untrusted (cargo-fuzz in the separate `fuzz/` package with format dictionaries, ADR-0013).
- **Events**: sync beep, inflight adjustment, logging resume, disarm, flight-mode flags → `Event`.
- **Output**: `i64` columns that become `Channel`s with `f64` values and units after the profile mapping (the scale is applied once, in `f64`, without intermediate rounding).
- **Writer** (`openpid_fmt_blackbox::write::betaflight`, #168, #182): the inverse path, a canonical session → the bytes of a Betaflight log of a chosen release. `WriteOptions::target` names the release: 4.2, 4.3, 4.4, 4.5, 2025.12 (the default: the calibration probes of #166 are written for it), 2026.6 and the unreleased `master` (2026.12-dev). Everything that differs between releases comes from one description per release, read from the firmware source at the release's tag and never guessed: the fields of the `I`/`P`, `G`, `H` and `S` frames with predictor, encoding and the condition each is logged on, and the bits of `fields_disabled_mask` (`write/version.rs`); the system-information header lines in the firmware's order with the build option each depends on (`write/sysinfo/lines.txt`: one table for all releases, each line written once with the releases that write it; the table orders the lines and holds no values). The table of differences is in `docs/BLACKBOX-VERSIONS.md`.
  - **Values.** The channels go back through the decoder's own field mapping, inverted, with the scales of the headers written, so what the reader makes of a log is what the writer takes back: gyro and setpoint in whole deg/s (tenths with `blackbox_high_resolution:1`), `rcCommand` in the units of the release (±500 and 1000…2000, or thousandths of full deflection with `rc_command_scale` on `master`), throttle in tenths of a percent, motors in DShot units between the `motorOutput` limits, eRPM / 100, the battery in centi-units against a `vbatref` that is the voltage of the first frame, the accelerometer in counts of `acc_1G`, the attitude quaternion × 32767. Fields without a `ChannelId` of their own are the `Custom(<field name>)` channels the reader makes of them (`magADC[i]`, `baroAlt`, `surfaceRaw`, `servo[i]`, `pitot[i]`, `imuQuaternion[i]`, `setpoint[3]`). Each value is limited to the integer type the firmware keeps it in; the time alone wraps, as the firmware's 32-bit clock does after 71.6 minutes.
  - **The headers decide what is logged**, as on a flight controller: a field is in the frames when the release's condition holds for the configuration the headers describe (`fields_disabled_mask`, `debug_mode`, the D and S gains, `dshot_bidir`, the GPS feature). The session supplies the values. Where it has none for a group the configuration would log, the group is switched off in `fields_disabled_mask` (unfiltered gyro, debug values of a set debug mode, eRPM with telemetry on, stick commands, setpoints, motors), or the craft is one without that sensor; nothing is filled in with made-up readings. The PID terms alone are written as zero when the session has none, which is what the firmware logs while the controller is idle; without gains the D term is logged where the firmware's own gains have one (roll and pitch, `flight/pid.h`), and on any axis the session has a D term for.
  - **A header line is written only when its value is known.** The writer has no configuration of its own: no example craft, no defaults for the settings nobody gave. The values come, later ones winning, from the release (`Firmware type`, the `Firmware revision` of the tag the release was read at, `gyro_scale`, `gyro_sync_denom`, `rc_command_scale` on `master`: constants in the code, each with the file it was read from); from the headers of a session decoded from a Betaflight log (all of them for the release that logged it; for another release those the target has too, except the lines that name the build or follow from the frames); from the typed settings of the session (gains, both filter chains with a filter it does not have written as off, motor poles, protocol and output range, debug mode, craft name, board, start time); from what the frames need (`I interval`, `P interval`, `P ratio`, `looptime`, `pid_process_denom`, `fields_disabled_mask`, `dshot_bidir`, `blackbox_high_resolution`, `vbatref` when the voltage is logged, `motorOutput` and `acc_1G` when the motors and the accelerometer are logged and the session named no scale, `features` with the GPS bit when GPS frames are logged, `motor_poles` when eRPM was made from a mechanical speed); and from the caller (`WriteOptions::headers`). A line of the release the caller gives lands where the firmware writes it (`Target::header_names` lists them in order), any other line after them all. A session that was not decoded from a log is marked as synthetic (`Board information:OPID SYNTHETIC`, `Craft name:OpenPID synthetic`) and has no start time, device identifier or build date. A flight of the simulator written for 2025.12 so has 32 system-information lines, where a flight controller writes about 180: a reader that insists on a line the writer does not know (the independent decoder of ADR-0005 wants `motor_pwm_protocol`) needs it from the settings or the caller.
  - **Frames** in the firmware's order and by its rules (`blackboxLogIteration`, the same from 4.2 to `master`): an `I` frame at every multiple of the `I interval` and a `P` frame every `P interval` iterations counted from it (so P intervals that do not divide the I interval, the default on 3.2 kHz gyros, and `P interval:0` logs of `I` frames only, are written as the firmware writes them); `I interval` and `looptime` rounded as the firmware rounds them (whole microseconds, rounded down, 32 ms of PID loops, rounded down); a slow frame before the first `P` frame, on a change of the flight modes, after a pause and every 256 `I` intervals; the `FLIGHTMODE` event with it; `G` and `H` frames from the session's GPS tables, predicted from the last home frame and the time of the last main frame; the arming beep, in-flight adjustments, "logging resumed", disarm and end-of-log events. A sample without a gyro value pauses the log, which resumes on the next `I` frame.
  - **Two kinds of session.** One decoded from a Blackbox log is written back as that log had it (its loop counter, its events, its slow, GPS and home frames, its own header list), and for the release that logged it the result is the log, header line for header line and byte for byte (`tests/rewrite.rs`: the 2025.12.2 and 4.5.1 fixtures, 60 000 frames of all six kinds, and 46 logs of the 4.2 fixtures). Written for another release it becomes a log of that release: the craft and the flight are kept, the fields, units, mask bits and mode boxes are the target's. Any other session (`openpid gen`, the probes) is logged as a flight by the rules above.
  - **Checks**: the firmware-derived byte vectors of every encoder and event; the field tables against the lines extracted from the firmware (`write/field-tables.txt`); the header tables against the header lists of the release-build fixtures; round trips through the reader for every field, frame and event kind at five schedules (P interval 4, 1, one that does not divide the I interval, `I` frames only, P = I) for every release, in normal and high resolution (`tests/write_releases.rs`); the independent decoder of ADR-0005 on the main frames (`tests/write.rs`, `tests/write_releases.rs`). Not modelled: the storage layer (`blackbox_io.c`: padding between logs, behaviour on overrun), the names of the debug modes of each release (a session keeps its debug mode number), and the conversion of the D-min scheme of 4.5 into the D-max scheme of 2025.12 when a log changes release.

Profiles (`openpid-fmt-blackbox::profiles`): `betaflight` (4.0–4.6+, the various debug modes), `emuflight`, `rotorflight` (delegating to BF with overrides), `inav` (other gyro scales, other names). The profile is chosen by `Firmware revision`, because `Firmware type` is always `Cleanflight`.

The separate crate `openpid-fmt-csv` reads CSV exports in the `blackbox_decode` column layout, as a fallback for exotic logs; `openpid decode` writes the same layout.

---

## 6. Mathematics (`openpid-dsp`, `openpid-analysis`)

### 6.1 Number policy

- Every series is `f64`. Raw counters (`loopIteration`, `time`) stay `i64`/`u64` until the last moment.
- `Series` = `Vec<f64>` + a validity `BitMask`; operations go through the mask, no NaN sentinels.
- FFT: `rustfft` (pure Rust, deterministic, MIT/Apache). The `dsp::fft::Planner` wrapper caches plans by length. Lengths are arbitrary (rustfft does not need powers of two), but for speed the standard segments use the nearest "smooth" number (2^a·3^b·5^c).
- Windows: Hann (the default, as in PTB), Hamming, Blackman-Harris, Tukey(α). The window normalisation (coherent gain / ENBW) is applied **explicitly** in the PSD, so amplitudes are comparable between segment lengths.
- Every `dsp` function has a test against a reference generated by `tools/reference/*.py` (NumPy/SciPy) and stored as a fixture; the tolerance is a relative error ≤ 1e-9 for linear operations and ≤ 1e-6 for iterative ones.
- Also property tests (Parseval for the PSD, linearity of the deconvolution, impulse → step through cumsum).

### 6.2 Step response

Two estimators (`StepMethod`), both from the input (setpoint) to the output (filtered gyro) over windows of the epoch.

**`Division`, the default**: the rule of the web edition 1.0 of the reference tool (decision D-015, 2026-11-27), found by comparing what it draws for synthetic logs of known content, in `openpid_analysis::step_windows`. It is the rule of version 0.94 (decision D-002, issue #172, 2026-11-12) with four changes: the transforms are zero-padded to a power of two, the windows run to the end of the epoch, a window has to start near zero ("Max start", found in round W3 and decided in D-016, 2026-12-04) and to settle near the median of the others ("Dist. to median").

1. The filtered gyro is smoothed by a local regression with tricube weights over 1, 5, 11 or 21 samples ("off", "low", "medium", "high"); the setpoint is not.
2. The epoch is cut into windows of `W` samples, 2 s (the **Window** field; 1 to 5 s in the reference tool's list), a fortieth of a window (0.05 s for 2 s) apart, at every length (version 0.9 had them a twentieth apart: half as many windows, the same curve to the third decimal). The first window starts at the epoch's first sample, and every window that ends at its last sample or before counts: `s + W − 1 ≤ b`, so `(samples − W)/hop + 1` windows (version 0.94 had one fewer).
3. Every window: `x = setpoint·w`, `y = gyro·w` (symmetric Hann of `W` points), each followed by 200 zeros (`M = W + 200`) and zero-padded further to `N`, the next power of two of `M` (`padded_length`; 0.94 transformed over `M`); `X = FFT_N(x)/M`, `Y = FFT_N(y)/M`, `H = Y·conj(X) / (|X|² + 0.0001)`; `h = IFFT_N(H)`; the step response is the running sum of `h`, of which the first 500 ms are kept at the log's own rate.
4. A window counts when the mean of `|setpoint|` over it is 20 °/s or more, its response stays within `1 ± width/2` (both ends included; `settled_width`, the reference tool's "SS width", 1: 0.5 … 1.5) from 150 ms (sample `0.15·fs`) to 500 ms, its response at 0 ms is within `max_start` of zero (`|r(0)| ≤ 0.1`, the reference tool's "Max start"; `step_windows::starts_low`), and, with "Dist. to median" (`dist_to_median`, on by default), the mean of its response from 150 to 500 ms, `v`, lies within `k` (`median_distance`, 3) scaled median absolute deviations of the median over the windows that passed the other tests: `|v − m| ≤ k·1.4826·median|v − m|` (`step_windows::near_median`). In OpenPID a window also needs at least 95 % of its samples valid. Windows with enough stick that fail the other tests are counted as `windows_rejected`.
5. The curve is the plain mean of the windows that count. The peak is the highest value of the whole curve, and its spread the sample standard deviation of each window's highest value over the same 500 ms (decision D-003, 2026-11-13). This is where OpenPID leaves the reference tool, which reads the peak in the first 150 ms of the curve and its spread over the first 150 ms of each window (version 0.94: its first 150 samples, a count and not a time): a response that is still rising at 150 ms reads there lower than it gets. For a response that tops before 150 ms the two peaks are the same number; the bars differ wherever a window tops after 150 ms. "SR latency" is the mean over the windows of the time of the first sample above 0.5, `(i + 1)/fs − 1 ms`, with its sample standard deviation.
6. The delay from setpoint to gyro ("SP-gyro delay"): both brought to 8 kHz along straight lines between the samples; the shift, up to 200 ms, with the largest sum of products.

What it was held to. The web edition 1.0 (round W2, 2026-11-27): eight states of four synthetic logs (windows of 2, 4 and 5 s, at 1 and 2 kHz, the "outlier rules" off), on the epoch the web edition takes (samples `fs … fs·(T − 1)`, both included): all 24 window counts exactly, the mean curves within 1.6·10⁻⁶ (2·10⁻⁷ in the median), the Peak and its bar read as the web edition reads them within 10⁻⁶, the SR latency and its bar to every digit printed. Version 0.94 (issue #172): the 5 610 single-window responses, the 45 mean curves with their window counts and the Peak and latency plots (the peak then read as the reference tool reads it) the reference tool drew for nine synthetic logs of known content; then, with the predictions written down first, 49 more curves with their window counts, peaks and latencies for seven further logs at 1, 2 and 4 kHz. Each agreed to the precision of its copy. On plants whose step response is known in closed form the curve is the true response to a few thousandths (a peak of 1.2520 for a true 1.2538). That holds for responses that are over within about 150 ms. A slower plant is read low: for a second-order plant of 2.5 Hz the curve tops at 1.19 where the plant overshoots to 1.25 (the Peak is that 1.19; the reference tool shows 1.02, the value at 150 ms). Three numbers are counts of samples and not times at every log rate (the smoothing windows, the 200 zeros, the sample at which a latency is read): that is how the reference tool has them, and OpenPID follows. The 150 ms from which a response has to stay settled is a time. The delay of step 6 read the reference tool's value on 39 of 47 plots and was one step of 0.125 ms off on seven more; a part of that rule is still missing. The web edition leaves out the first and the last second of a log (samples `fs … fs·(T − 1)`; version 0.94 started two samples later); in OpenPID that is a choice of epoch (`1 … duration − 1`), not part of the method. "Max start" of the web edition (a window whose response starts more than 0.1 from zero is dropped) was never active on the logs of that round; round W3 (2026-12-04) found its rule on a log made for it, where the window counts at five thresholds agree, and it is part of step 4 (decision D-016).

The metrics of step 6 below are OpenPID's own and are read from this curve as from the other.

**`Wiener`**, the estimator this crate started with, kept for comparison. Against the closed-form responses it is biased: 6 % of overshoot on a pure delay, a peak 0.04 … 0.05 too high on an underdamped plant, the half-way time up to a millisecond off.

1. The epoch (the user's time range) is cut into windows of length `L` (default 2 s) with a hop of `L/superpos` (superpos = 16 → 125 ms).
2. Every window: `x = setpoint·w`, `y = gyro·w` (Hann), zero-padded to a smooth length.
3. `H = Y·conj(X) / (|X|² + λ(f))`, where `λ(f)` is the regularisation: `reg_low` (0.1) below `cutoff` (default 25 Hz), `reg_high` (1e8) above, with a raised-cosine transition of ±20 % on a log scale between them. Both signals are multiplied by Hann before the FFT: without it the unobserved tail of the response beyond the record understates the gain (≈ 10 % for a 4 s record and τ = 20 ms, checked on a synthetic model). The FFT length is a 5-smooth number ≥ 1.5·len so the circular convolution does not wrap. The impulse response is `h = IFFT(H)`, the step response `s = cumsum(h)` over the first 500 ms.
4. Window selection: `max|setpoint| ≥ threshold` (default **80 °/s**, with separate "low/high input" as in PID-Analyzer at 500 °/s), windows with gaps or corruption excluded, and windows whose response **does not settle** between 0.5 and 1.5 (mean of the last quarter, `settle_range`) dropped as failed deconvolutions; the output counts them (`windows_rejected`). Both values are calibrated against PIDtoolbox Pro v0.9 (#33, table below). The earlier 20 °/s took every gentle stick movement, and a few windows whose deconvolution failed pulled the weighted mean: on `btfl_027` the pitch curve ended at 1.26 and the yaw curve, with the automatic trim, at 2.7.
5. Aggregation: a weighted mean (weight = input amplitude) **and** a 2D histogram (time × amplitude) to show the spread; optional Y-offset correction (normalising on the settled tail value) and smoothing (PTB "smoothing 1/20/40/60").
6. Metrics: rise time (10–90 %), overshoot %, settling time (±5 %), delay (the first crossing of 50 % of the mean curve) and **latency**: the lag of the cross-correlation peak of setpoint ↔ gyro on the raw signals of the epoch (`openpid_dsp::xcorr::lag_of_max`, searched up to 100 ms, parabolic peak refinement). For a white input this is the transport delay of the axis; with smooth stick input the peak also catches part of the plant's own lag (on real logs 10–17 ms against a 50 % delay of 18–22 ms), so the value is read next to delay. A "whitened" variant through first differences was rejected: on real logs the gyro noise dominates the derivative (r ≈ 0.1) and the peak jumps between 4 and 37 ms depending on the smoothing. Both values are shown side by side: delay depends on the filters and PIDs, latency is the transport delay of the axis. Y-offset: every window is normalised on the mean of the last quarter of its response when that is > 0.2 (otherwise the window is left as is).

Parameters (`StepParams`): `axis, method, smoothing` (the level of `Division`), and for `Wiener` `window_s, superpos, cutoff_hz, min_input, settle_range, high_input, response_s, y_offset, smooth_ms`.

The table below is the earlier calibration of `Wiener` on screenshots, before the synthetic logs; its numbers are of that estimator.

**Calibration against PIDtoolbox Pro v0.9** (#33; the owner's screenshots of the same logs; PTB leaves out the first and the last second of the log, so the comparison uses that epoch; `step_response_matches_the_reference_tool` in `crates/openpid-analysis/tests/real_logs.rs` keeps it). PTB's selection rule itself is not public: the only public PTB code (2019, GPLv3) still uses the old "end of manoeuvre" heuristic and no deconvolution, so the rule was matched on the results, not read.

| Log, axis | PTB windows / peak / latency | OpenPID windows / peak / 50 % |
|---|---|---|
| `betaflight-2025.12.2-btfl_027`, roll | 78 / 1.15 / 22 ms | 65 / 1.14 / 22 ms |
| `btfl_027`, pitch | 13 / 1.12 / 22.5 ms | 14 / 1.14 / 21 ms |
| `btfl_027`, yaw | 30 / 1.18 / 12.3 ms | 27 / 1.24 / 12 ms |
| `betaflight-4.5.1-two-sessions` (21 s session), roll / pitch | insufficient data | not enough data |
| same, yaw | 32 / 0.87 / 11.7 ms | 27 / 0.88 / 12 ms |

PTB's "SR Latency" is the time the mean response takes to reach 50 % (our *delay*); PTB's other latency option, "SP-Gyro Delay" ("Xcorr Latency" in v0.8), most likely corresponds to our cross-correlation *latency*. With the old defaults (20 °/s, no settle check) the same logs gave 172/133/32 windows and peaks of 1.26/1.35/1.24 on `btfl_027`. A log with only gentle stick inputs (`betaflight-4.2.0.BFL`: 48 windows above 20 °/s, none above 80) now gives "not enough data", as PTB does; the threshold is a step-tab control for such logs.

#### Performance numbers

Six numbers read from the mean curve `s[0 … n−1]` sampled at `fs`, whichever estimator gave it (`openpid_analysis::step_performance`, `StepOutput::performance`). Version 0.94 of the reference tool shows them beside its step response. Its arithmetic is not known, and OpenPID computes them the plain way (decision D-004, option A):

1. **Rise time**, ms: from 0.1 to 0.9 **of 1**, not of where the curve settles. Each level is taken at its first upward crossing, on the straight line between the two samples around it (sample `i` is at `i/fs`). No value when a level is not reached. `StepMetrics::rise_time_ms`, which the verdicts judge, is another reading of the same curve: from 10 % to 90 % of its settled value, in whole samples.
2. Impulse response: `h[k] = (s[k+1] − s[k]) / s[n−1]`, `k = 0 … n−2`: the differences of the curve, with no zero put before it, divided by the last value of the curve, which brings the gain at 0 Hz to 1 as far as the curve has settled. A curve of fewer than 4 samples, or one that ends within 1e-9 of zero, gives none of the numbers below.
3. Closed loop: `H` is the transform of `h` followed by zeros up to `N` points, `N` the smallest power of two ≥ `fs` (and ≥ the length of `h`, for a curve longer than a second); `f[k] = k·fs/N`, `k = 0 … N/2`, a grid about 1 Hz apart (0.98 Hz at 2 kHz).
4. **Bandwidth**, Hz: with `m = 20·log10|H|`, the first `k ≥ 1` with `m[k−1] > −3.0103 ≥ m[k]`; the value is `f[k−1] + w·(f[k] − f[k−1])`, `w = (−3.0103 − m[k−1]) / (m[k] − m[k−1])`. No value when the gain never comes down.
5. **Sensitivity peak**, dB, and **sensitivity frequency**, Hz: the highest `20·log10|1 − H[k]|` over the grid points `k ≥ 1` with `f[k] < 150 Hz`, and the `f[k]` it is at. Nothing is interpolated here: the frequency is a grid point.
6. Open loop: `L[k] = H[k] / (1 − H[k])`, `k ≥ 1`. **Crossover frequency**, Hz: with `l = 20·log10|L|`, the first `k ≥ 2` with `l[k−1] > 0 ≥ l[k]`, read between the two grid points with `w` as in 4. **Phase margin**, degrees: 180° plus the phase of `L`, unwrapped along `k = 1, 2, …` (each step brought into (−π, π]) and read at the same `w` between the same two grid points; whole turns are then taken off so that the margin is within (−180°, 180°]. No value for either when `|L|` never comes down through 0 dB.

Accuracy. Held against the numbers version 0.94 of the reference tool showed for 24 axes of synthetic logs with known plants (issue #172; `openpid run step` on the same logs over the stretch the tool analyses): the rise time is the same on all of them (within 0.02 ms). On the 21 axes with a first- or second-order plant the median / worst difference is 0.13 / 0.56 Hz for the bandwidth, 0.03 / 0.11 dB for the sensitivity peak (on the 18 where the tool shows one), 0.4 / 6.3° for the phase margin and 0.03 / 0.32 Hz for the crossover. The other three axes are pure delays, whose closed loop never falls: both programs then show a bandwidth of several hundred hertz that means nothing, margin and crossover agree as elsewhere (0.7°, 0.3 Hz), and the sharpest of them (5 ms) reads its sensitivity peak 0.5 dB above the tool's, at the next grid point. On curves with a closed form (the unit tests of the module: a pure delay, a first-order lag and a second-order plant, at 2 kHz) the bandwidth is the plant's to 0.02 Hz and the sensitivity peak to 0.15 dB; the crossover reads up to 0.4 Hz high and the margin up to 1.5° wide, for a known reason. The differences of step 2 stand at the sample they start from, half a sample before the middle of the stretch they cover, so `H` leads the plant by `180°·f/fs` (1.4° at 16 Hz and 2 kHz), and the crossover of a fast loop comes out a little high (16.3 Hz for a lag of 10 ms, whose own is 15.9 Hz; 15.95 Hz for 15.72 Hz on a second-order plant of 20 Hz). For the same reason a step that is first seen at sample `i` is read as a delay of `(i − 1)/fs`, up to one sample short. The numbers follow the mean curve, so they move with the window length and the smoothing, as the curve does. A curve of 0.5 s cannot resolve anything slower than about 2 Hz, and the frequency grid is `fs/N` ≈ 1 Hz apart. A mean of few windows wanders by a few hundredths, which can put the first grid point of the open loop on the other side of ±180°: the unwrapped phase is then a whole turn off, which is why whole turns are taken off the margin.

In the Step tab the numbers are the pairs of the two narrow plots beside each response (the "Plots" list: Peak and Latency, Latency and SP-gyro delay, Rise time and Bandwidth, Sensitivity peak and its frequency, Phase margin and Crossover), one point per log; the sensitivity plot has a caution line at 4 dB and a limit line at 6 dB (`|1 − H|` = 2: a disturbance comes out doubled). `openpid run step` prints them as `performance`.

### 6.3 2D spectral analyzer (PSD)

Two methods (`PsdMethod`), chosen on the tab; channels: gyro raw/filtered, D-term, PID error, setpoint, motor, debug[n]; A/B comparison on one axis.

- **Curve** (the tab's and the CLI's default; decisions D-001 and D-015, issues #171 and #166): the curve the reference tool's web edition 1.0 draws, identified from its outputs on synthetic logs. One transform of the whole analysis window as it is (nothing removed, the mean left in) through a symmetric Hann window over its `n` samples, zero-padded to the next power of two at or above `n` (`curve_transform_len`: 32 768 points for 24 001 samples); the level `10·log10(2·|X|² / (fs·n))` with `n` the number of samples, not the padded length, the window's loss not put back and the points at 0 Hz and at the Nyquist frequency not doubled. The decibel values are then smoothed by a centred moving average over 51, 151, 301 or 601 points for low, medium (the default), high and max (`curve_window`, `openpid_dsp::smooth::moving_average_cut`): the same number of points whatever their spacing, and at the ends the mean over the points that exist. It is not a density: noise reads 6.8 dB below its density, a steady tone almost vanishes, and the same level is a wider band in hertz for a shorter log (the points are `fs / nfft` apart). Version 0.94 of the reference tool, which D-001 first followed, took no padding and smoothed by a local regression over five levels; the web edition replaced it (D-015).
- **Density** (the default of the type, and what the advice and the motor-noise analyses are built on): Welch, `nfft` segments (default 1024 at 4 kHz; parameterised in seconds), 50 % overlap, Hann, averaged periodograms with the window's loss put back, units `(°/s)²/Hz` with a dB or linear option.

The web edition analyses the samples from 1 s to T − 1 s of a log of T seconds, both ends included (`fs·(T − 2) + 1` samples); OpenPID analyses the analysis window chosen for the log, and `--epoch 1..T-1` (both ends included) takes the same samples.

### 6.4 Freq × throttle heatmap

The map of frequency against throttle is computed **as the web edition 1.0 of the reference tool computes its own, all of it** (decision D-005 of the calibration, the owner, 2026-11-14, as the reference tool; decision D-015, 2026-11-27, its web edition 1.0 rather than version 0.94; #173, #195): the segments, the spectrum of a segment, the columns, the smoothing, the decibel view, the two numbers printed on a map and the colour scale. The rule was found from the reference tool's behaviour on synthetic logs of known content, never from its code. `ThrottleHeatmap` (`crates/openpid-analysis/src/throttle.rs`) implements it; the tests in `crates/openpid-analysis/tests/throttle_map.rs` state each step on signals made in the test.

For a channel `x` and the throttle `thr` in percent (OpenPID's own throttle channel), over the `n` samples of the analysis window at the log rate `fs`:

1. **Segments** of `L = round(0.3·fs)` samples. The distance `hop` between the starts of two segments depends on the span `T = (n − 1) / fs` of the window, from its first to its last sample (an epoch holds the samples at both of its ends): `T ≤ 20 s` → 0.06 s; `20 s < T ≤ 60 s` → 0.1 s; `T > 60 s` → 0.3 s (each `round(seconds·fs)` samples). Segment `k` starts at sample `k·hop`; there are `floor((n − L) / hop) + 1` of them: the last one that fits is taken. A segment is used when at least 90 % of its samples are valid; inside a used segment the invalid samples are interpolated between their neighbours.
2. **Spectrum of a segment**: the samples times the symmetric Hann window `w[i] = 0.5 − 0.5·cos(2π·i / (L − 1))`, zero-padded to `N`, the next power of two of `L` (1 024 at 2 kHz, 512 at 1 kHz, 2 048 at 4 kHz), an FFT of `N` points, and `a[b] = |X[b]| / L` for the bins `b = 0 … N/2`, 0 Hz to half the rate, `fs / N` apart. There is no compensation for the window and the spectrum is two-sided, so a tone of amplitude `A` on a bin reads `A·(L − 1)/(4L) ≈ A/4` there. The mean is not removed.
3. **Throttle of a segment**: the mean of `thr` over its samples.
4. **Columns**: 100 columns `j = 0 … 99`, column `j` drawn from `j` to `j + 1` percent (at `j + 0.5`); it holds every segment with `j − 1 ≤ throttle < j + 2`, three percent centred on it, closed below and open above, so a segment is in three columns (fewer at the ends of the range). A cell is the plain mean of `a` over the segments of its column; a column without segments is 0. The number of segments per column is kept (`counts`), so that an empty column does not read as silence.
5. **Smoothing**, level `n = 1 … 5` ("low", "low-med", "medium", "med-high", "high"; the default is 3, "medium"): the matrix is convolved with a kernel of `5n` taps along the throttle and `n` taps along the frequency, `K[i][j] ∝ exp(−((i − (5n − 1)/2)² + (j − (n − 1)/2)²) / (2·4²))`, normalised to sum 1, with zeros outside the matrix. With the taps of an axis indexed `0 … size − 1`, `out[p] = Σ K[t] · M[p + o − t]`, where `o = (size − 1) / 2` (integer division), and one more when `size` is even. An odd kernel is therefore centred; an even one spreads a cell half a cell towards the lower throttle and the lower frequency.
6. **Decibel view** (the reference tool's "PSD"), a second matrix from the same segments: per segment `d[b] = 10·log10(2·|X[b]|² / (L·fs))`, the power of 0 Hz and of half the rate halved (`10·log10(|X[b]|² / (L·fs))` there); a cell is the mean of `d` over its segments (a mean of decibels, not the decibels of a mean); a column without segments is −40 dB. The smoothing is that of step 5 with −40 dB outside the matrix (`d + 40` is smoothed with zeros outside, and 40 taken off again). A bin that is exactly 0 is held at a tiny floor before the logarithm.
7. **Printed numbers**: `mean` and `peak` are the mean and the maximum of the smoothed matrix over all 100 columns and the rows of 100 Hz and up (`BAND_FROM_HZ`; rows 52 … 512 at 2 kHz), for the linear and for the decibel matrix alike. The band is 100 Hz at every log rate. The web edition counts the rows from a tenth of the Nyquist frequency up (50 Hz at 1 kHz, 100 Hz at 2 kHz, 400 Hz at 8 kHz; round W3), so the two programs print the same numbers at 2 kHz and different ones at other rates, over maps that agree cell for cell; OpenPID keeps the band in hertz so that logs of different rates compare (decision D-017 = B, 2026-12-04). They are shown with three significant digits. The reference tool's view below 100 Hz ("< 100 Hz") prints instead the numbers over the rows between its two frequency limits, both included ("Freq lims", 20 … 60 Hz by default: rows 11 … 30 at 2 kHz); `ThrottleHeatmapOutput::mean_peak_between` gives them, the tab with its own "< 100 Hz" (the axis 0 … 100 Hz, `LOW_VIEW_TOP_HZ`, dashed lines at the two limits, the limits held to 0 … half the rate with the low one not above the high one; the owner's decision of 2026-11-28) and the CLI with `--freq-lims A..B`.
8. **Colour scale**: 0 … 0.5 for the linear matrix, −40 … 10 dB for the decibel one.

The result (`ThrottleHeatmapOutput`) carries both matrices as `Grid2D { x: throttle, y: frequency }` (`grid`, `grid_db`), their `mean` / `peak` (`mean_db` / `peak_db`), `counts`, the segment length, transform length and distance in samples, and the motor overlay of §6.6. The only parameters are the channel and the smoothing level. The channels are those the reference tool maps where OpenPID has the quantity: the gyro (filtered and unfiltered), the D and P terms, the PID sum (P + I + D + F), the PID error (setpoint − filtered gyro) and the setpoint; its "D term (unfilt)", a line derived from the gyro with a factor that was not found, is not offered. The tab and the CLI add what is OpenPID's own and changes no number: the unfiltered gyro beside the filtered one, the automatic colour maximum (the 99th percentile above 20 Hz) or a typed one as a choice beside the fixed scale, columns with fewer than "Min segments" segments dimmed, the zoom to the flown range, a lower top of the frequency axis, the RPM overlay and the notch bands. The view below 100 Hz is the reference tool's and changes the two printed numbers as there; the project file keeps it (`throttle_below_100`, `throttle_freq_lims`).

**What it was held to.** Version 0.94 (#173): about 300 maps of the reference tool for 17 synthetic logs of known content, at 1, 2, 4 and 8 kHz and from 12 to 84 s, to one colour step of 256 on a median of 99.98 % of a map, and its printed numbers. The web edition 1.0 (rounds W1 and W2 of the calibration, its plots read as numbers): 105 maps of six logs of 10 to 61 s at 2 kHz, every smoothing level, the decibel view, the view below 100 Hz with two pairs of limits, and seven channels (unfiltered and filtered gyro, D term, P term, PID sum, PID error, setpoint), taken on its default window, the samples `fs … fs·(T − 1)` (the epoch `1 … T − 1` s). Every cell agrees to 6.3·10⁻⁶ (the file rounds them to 10⁻⁵), and all 210 printed numbers are the same three digits.

**The two thresholds** (`HOP_MEDIUM_FROM_S`, `HOP_LONG_FROM_S`) were placed by round 16 on version 0.94: the reference tool keeps 0.06 s on a stretch of 19.5 and of 20 s and takes 0.1 s at 20.5 s; it keeps 0.1 s at 59 and 60 s and takes 0.3 s at 61 s. The web edition keeps 0.06 s up to 20 s and 0.1 s up to 60 s on the logs it was asked about; above 60 s it was not asked, and OpenPID keeps 0.94's 0.3 s. It reads the throttle after the mixer (`setpoint[3]`, OpenPID's throttle channel), not the stick's.

**What is not settled.** The web edition above 60 s, at other log rates than 2 kHz, and on a log whose length is not a whole number of seconds.

**What a cell is not.** After a window without compensation and the smoothing, a cell is not the amplitude of a tone: a tone of amplitude `A` reads `A/4` before the smoothing, and with "medium" a steady tone on a bin at a held throttle reads about `0.067·A`. The cells compare maps computed the same way (one log with another, before the filters with after them, one throttle with another), which is why the colour bar and the value under the pointer carry no unit. For an amplitude in the channel's unit, use the spectrum of §6.3.

### 6.5 Freq × time heatmap (STFT)

The map of frequency against time is computed **as the web edition 1.0 of the reference tool computes its own** (decision D-006 of the calibration, the owner, 2026-11-14, and decision D-015, 2026-11-27: OpenPID follows the web edition 1.0; #174): the segments, their padding, the spectrum of a segment, the two lists of levels, which segment each column holds, the smoothing along the frequency and the colour scale. The rule was found from the web edition's outputs on synthetic logs of known content, never from its code. `StftAnalysis` (`crates/openpid-analysis/src/stft.rs`) implements it; the tests in `crates/openpid-analysis/tests/time_map.rs` state each step on signals made in the test.

For a channel `x` over the `N` samples of the analysis window at the log rate `fs` (invalid samples interpolated between their neighbours):

1. **Segment**: `L = round(0.3·fs)` samples (600 at 2 kHz), zero-padded to the next power of two, `nfft` (1 024 at 2 kHz, 512 at 1 kHz, 2 048 at 4 kHz).
2. **Distance between segments**, the list "Time smoothing", factor `F`: low → 1, medium → 2, high → 5, max → 10 (the default); `hop = L/F`, rounded to a whole sample and at least 1, that is 0.3, 0.15, 0.06 and 0.03 s. Nothing is averaged along the time: a column is one segment, and a higher level only puts more, overlapping, segments on the axis.
3. **The columns**: `k = 0 … floor((N − L) / hop)`; column `k` stands at sample `k·hop` of the window, its time `k·hop / fs` after the start of the window. **The first `F` columns hold the segment that starts at their sample, `[k·hop, k·hop + L)`; every later column the segment centred at it, `[k·hop − L/2, k·hop − L/2 + L)`** (`L/2` rounded down). So at "max" the columns 0 … 9 start 0, 0.03, … 0.27 s into the window, column 10 holds the segment centred at 0.3 s (it starts at 0.15 s), and the segments of the columns 5 … 9 come again in the columns 10 … 14. This is the web edition's rule at every level; OpenPID used to draw every column centred (D-006 = A) and follows the web edition now (D-015). The last segment ends inside the window. A window shorter than one segment is refused ("not enough data").
4. **A cell before the smoothing**: the segment times the symmetric Hann window `w[i] = 0.5 − 0.5·cos(2π·i / (L − 1))`, the zeros after it, an FFT of `nfft` points, and for bin `k` the power `P = 2·|X[k]|² / (L·fs)`; the bin of 0 Hz and the last bin, `nfft/2` (half the rate), have no factor 2. The cell is `10·log10(P)`; a bin that is exactly 0 is held at 10⁻³⁰ before the logarithm. The rows are the bins `0 … nfft/2`, `fs/nfft` Hz apart (513 rows, 1.953125 Hz, at 2 kHz). The mean is not removed and the window is not compensated for.
5. **Smoothing along the frequency**, the list "Freq smoothing", factor `F`: low → 2, medium → 5 (the default), high → 10, max → 20; a centred moving average of the decibels of each column over `2·floor(F/2) + 1` rows (3, 5, 11, 21), over all rows and before any row is left out. At the two ends of the axis the mean is over the rows that exist (row 0 at "medium" is the mean of the rows 0, 1 and 2).
6. **Floor**: a cell below −120 dB after the smoothing is drawn at −120 dB, as the web edition draws a channel that is all zero (an I term of 0, for example). The cells of a flight lie far above it.
7. **Colour scale**: −30 … 10 dB.
8. **Rows shown**: all of them, to half the log rate.

The result (`StftOutput`) is `Grid2D { x: time of each column, y: frequency, z: decibels }` with the segment length, the transform length and the distance in samples (`nperseg`, `nfft`, `hop`) and the two levels. The parameters are the channel, the two levels (`smooth_freq`, `smooth_time`) and `max_hz`, which leaves out the rows above it after the smoothing (none by default). A project saved before this rule carries a segment length, a hop and a window; they are ignored on loading, and the two lists come up at their defaults. The CLI is `openpid run stft` with `--smooth-freq` and `--smooth-time` (`low`, `medium`, `high`, `max`).

**The channels.** The tab's list (§6.7) maps to the web edition's signals where OpenPID has the same quantity: the gyro (`gyroADC`, with the unfiltered gyro `gyroUnfilt` as "Prefilt"), the D term (`axisD`), the P term (`axisP`), the setpoint, the PID error (setpoint − filtered gyro) and the PID sum (P + I + D + F). The web edition's "D term raw" has no counterpart here and is not added. A channel that is not in the log (no yaw D term) is reported as missing; the web edition draws it at its floor.

**What a cell is.** A power density per Hz in decibels of the channel's unit squared, not an amplitude: a tone of amplitude `A` on a bin reads `20·log10(A) + 10·log10((L − 1)² / (8·L·fs)) = 20·log10(A) − 14.27` dB on its bin at 2 kHz. The padding puts 1.7 bins on a bin of the segment, so the bins beside it read only 1.96 dB less (8.51 dB two bins away), and after the default "medium" (five rows) the tone reads `20·log10(A) − 18.46` dB. White noise reads 4.26 dB below its density `σ² / (fs/2)` in the mean power of a cell, the window not being compensated for, and the mean of the decibels is another 2.51 dB lower. The cells compare maps computed the same way; for a level in the channel's unit use the spectrum of §6.3.

**What the tab adds** (the Freq × time tab, `time_tab.rs`), none of which changes a number of the map: the spectrum at the player's position beside each row and the throttle under the rows (§6.7); an automatic colour scale (the 30th and the 99.5th percentile of the decibels above 20 Hz) or two typed ends as a choice beside the fixed scale; "Max frequency". The map is in decibels by definition, so the tab has no linear colour (the reference tool has none either); the switch between decibels and a linear colour that the tab had before D-006 is removed. A map with more columns than a texture can be wide is drawn with several columns in a pixel, each pixel in the colour of the largest of its cells. The map is also the source of the "Dynamic spectrum player" (phase 2): the player walks the columns.

**What the rule was seen on, and what is not known.** The web edition's numbers were read directly from its plots (rounds W1 and W2 of the calibration): its map of a log of 47 s at 2 kHz at every level of both lists, its defaults on logs of 10, 11, 23 and 61 s, and every channel of a log of 24 s; OpenPID's map is the web edition's in every cell to the 0.0005 dB to which the web edition's numbers were rounded. Only logs at 2 kHz were read for this map: at other rates OpenPID keeps `L = round(0.3·fs)`, as version 0.94 did at 1, 2, 4 and 8 kHz, and pads it to the next power of two. The web edition draws the map of a stretch of 8 s; OpenPID draws the map of any stretch that holds a segment (decision D-014). The stretch itself is OpenPID's analysis window, as for every analysis; with the window at 1 … T − 1 s it is the web edition's, the samples `fs … fs·(T − 1)` with both ends included.

### 6.6 Filters and overlays (phase 2)

- `openpid-sim` (ADR-0012): PT1/PT2/PT3, biquad LPF/notch (Betaflight/RBJ formulas) as state machines `update(x)` with an analytic `response(f)`, assembled into a `Chain`. All in `f64`, with tests of the frequency response against the analytic formulas and of the consistency of `update` ↔ `response`.
- `ChainModel::from_settings` builds the gyro or D-term chain from the typed `Settings` alone (the firmware profile fills the dynamic low-pass curve, the RPM-notch fade, weights and smoothing and the dynamic-notch count, with the version's defaults; ADR-0015) and runs the signal under a `Drive` (throttle, motor rpm, dynamic-notch centres): lpf1 with a throttle-dependent cutoff `min + (max−min)·(t(1−t)·expo + t)` recomputed every 5 ms in 1 % throttle steps; an RPM notch on the harmonics `k·rpm/60` with a smoothed frequency, a fade-in of every harmonic by the motor frequency above `min_hz` as the web edition 1.0 draws it (`rpm_curve_weight`, the same rule as the curves; see below), harmonic weights and skipping of harmonics above 0.48·fs; a dynamic notch that tracks the strongest STFT peaks (≈ 100 ms, 16 ms hop, PT1 4 Hz) in the `min..max` band. The order: RPM → static notches → lpf1 → lpf2 → dynamic notch. Limits of the model: it runs a signal at the log rate, not the gyro rate (at 1 kHz only the band up to 500 Hz remains, higher RPM harmonics are not modelled; the response curves of Filter Sim are not bound by this, see below), the dynamic-notch tracker approximates the firmware's SDFT, the expo-0 curve for < 4.2 is linear. On the Betaflight 2025.12 fixture (`gyroUnfilt` in the log) the residual `gyro.sim − gyro.filtered` is 5–13 % RMS against 27–75 % without filters (a test in the crate).
- **Filter Sim** (`FilterSimAnalysis`, the Filter Sim tab, `openpid run filter-sim --set …`): `gyro.raw → ChainModel(settings) → gyro.sim`, compared with the log's `gyro.filtered` (validation metrics: residual in % RMS, delay by cross-correlation) and with a "what-if" chain (`FilterOverrides`: LPF1/LPF2 cutoffs and types, the dynamic range, RPM and dynamic notches, a static notch; 0 switches a stage off). Outputs: both series over time, PSD raw/logged/sim/as-flown, a description of the stages, and the response of the chain part by part. It needs the unfiltered gyro in the log (`gyroUnfilt`, `debug_mode GYRO_SCALED`, the ArduPilot batch sampler).
  - **Two rates** (decision D-007, #166). A craft filters at the rate of its own loops, usually faster than it logs, and a filter computed at another rate is another filter towards half that rate: a first-order low-pass of 250 Hz reads 0.28 of magnitude at 1 000 Hz when computed at 2 kHz and 0.23 at 8 kHz, and delays 250 Hz by 0.37 ms against 0.47 ms. So the **response curves** (`FilterSimOutput::response`: magnitude, unwrapped phase and phase delay of every part and of the whole chain, and "delay at 100 Hz") are those of the craft's filters, every part computed at the rate of the loop it runs in on the craft, while the **simulated gyro, its spectra and the fit** run the same filters on the samples of the log, so at the rate of the log (as does `response_db`, the static part of the chain on the frequencies of the spectra). The tab says which is which above each column.
  - **Which stage runs at which rate** is one function, `Settings::gyro_filter_rate(stage)`, over `LoopRates::gyro_filter_layout`, which the firmware profile fills (ADR-0015; `common::gyro_filter_layout` for the Blackbox family):

    | Firmware | Low-pass 2 | RPM notches, static notches, low-pass 1, dynamic notches |
    |---|---|---|
    | Betaflight 4.2 and later | gyro rate (the anti-aliasing filter before the gyro is brought down to the PID loop) | PID loop rate (Betaflight's 4.2 tuning notes) |
    | Betaflight before 4.2; INAV, EmuFlight, Rotorflight, ArduPilot, any other | gyro rate | gyro rate |

    The second row is **taken to be so, not known**: no source was checked for those firmwares, and the two functions are where to correct it. The rates are `LoopRates::gyro_hz` and `pid_hz` of the headers.
  - **Fallback**: when the headers give the loop of a stage no usable rate (none, zero, or one more than 5 % below the rate of the log, which a loop that writes the log cannot have; the 5 % is the room between the nominal rate of the headers and the rate measured from the time stamps), that stage is computed at the rate of the log. Every part of the output carries its rate and where it comes from (`PartResponse::rate`: `gyro_rate`, `pid_loop_rate`, `log_rate_no_loop_rate`, `log_rate_loop_below_log`).
  - **The frequency axis** of the curves is unchanged: 400 points to `min(max_hz or fs/2, fs/2)` with `fs` the rate of the log, so the curves stand beside the spectra of the log on one axis; a curve is computed at the loop rate and drawn to half the log rate. A notch above 0.48 of the log rate, which the simulation cannot hold, is in the curves when its loop rate holds it (it is beyond the axis, but its phase and delay reach into it).
  - **Printed delays**, as the reference tool's web edition 1.0 prints them (decision D-015, which moved D-007's figures from its version 0.94): per part its phase delay and its phase lag at a chosen frequency, `FilterSimParams::delay_at_hz`, **25 Hz by default** (`PartResponse::printed`: `delay_ms = −φ / (2π f)`, `lag_deg = −φ`, the phase unwrapped from the low end up); 1 Hz, the low end of the curve, gives the figures of version 0.94. The sum over the low-pass parts, over the notch parts (RPM, static, dynamic) and both (`ChainResponse::printed_lowpass`, `printed_notch`, `printed_total`, with `delay_at_hz`), each delay with the lag it stands for there (`delay_ms · f · 0.36`). A part is the product of its stages, so the RPM part already adds the delay of every motor's notches; `PartResponse::harmonics` gives the RPM part harmonic by harmonic as the reference tool prints it, the notch of one motor (centre, weight, delay; the mean over the motors that have it), so that the notch column is the number of motors times their sum plus the static notch. For low-passes at 250 and 500 Hz, RPM notches with a Q of 5 on four motors at 150 Hz and a notch at 500 Hz with a Q of 5, all at 8 kHz: at 25 Hz 0.6339 ms (5.705°) for the first low-pass, 0.9517 ms · 8.565° + 1.641 ms · 14.77° = 2.593 ms · 23.33°; at 1 Hz 0.9549 + 1.613 = 2.568 ms (tests). "Delay at 100 Hz" of the whole chain stays beside them. Nothing else of the reference tool's filter simulator is taken over: no step response of a single filter, no chirp, no magnitude as a ratio.
  - **The RPM notches fade as the web edition 1.0 draws them, in the curves and in the simulated gyro** (D-015): harmonic `h` of a motor at `f1` weighs `w = min(1, (f1 − rpm_filter_min_hz) / rpm_filter_fade_range_hz) · weight_h` and acts as `(1 − w) + w·H_notch` in the magnitude, the phase, the delay and the printed figures; a motor below `rpm_filter_min_hz` has no RPM notches at all (`rpm_curve_weight`; with a minimum of 100 Hz and a fade of 50 Hz: 20 % at 110 Hz, 50 % at 125 Hz, none at 80 Hz). The **simulated gyro** (`ChainModel::run`) weighs its notches by the same `rpm_curve_weight`, one rule in one place: the owner's choice of 2026-11-28. The firmware fades each harmonic by its own frequency instead (`(k·f1 − min) / fade`, so at 110 Hz the second and third harmonics are at full weight); the two agree whenever the motors run at `min + fade` or faster, as they do in flight above idle, so the fit to the filtered gyro the firmware logged barely moves (on the Betaflight 2025.12 fixture the residual goes from 8.28 / 13.10 / 4.97 % to 8.34 / 13.13 / 4.98 % of the filtered RMS on roll / pitch / yaw).
- **RPM / dyn-notch overlay** (`RpmOverlay` in the freq × throttle output): from `motor_rpm.*` (eRPM and `motor_poles`), per throttle column the median, over the segments of that column (§6.4, the same segments as the spectra), of their mean rpm, for every motor; the GUI draws the harmonics `k·rpm/60` (toggles per motor, number of harmonics, by default as many as the RPM filter removes), the static notch bands, the dynamic-notch band and the RPM-filter minimum; the CLI JSON always has `overlay` when rpm exists. Checked on the 4.5.1 fixture: the fundamental line sits on the ridge of the unfiltered-gyro spectrum in 91 % of the sampled columns (131 of 144).
- **RPM estimator** (`RpmEstimator`, `openpid run rpm`): without eRPM, the candidates are the strongest STFT peaks of the unfiltered gyro in the `rpm_min..rpm_max` band (as the 1st…3rd harmonic), dynamic programming picks a path continuous in time (penalties for a relative jump and for a higher harmonic), the confidence is the peak's excess over the band median. With four motors at similar speed the estimate follows their mean: a median error of 2.9 % on the 4.5.1 fixture and 2.0 % on 2025.12 (against the logged eRPM, reported as `median_error`). `gyro.filtered` is unusable: the RPM filter has already removed the peaks.
- **Motor noise** (`MotorNoiseAnalysis`, `openpid run motor-noise`; no tab): per motor, the gyro amplitude at its harmonics `k·rpm/60` in every STFT frame (averaged), the ratio to the mean over the motors, the sum; the speeds come from eRPM or the RPM estimator (then one row for all motors). A "bent prop" shows as a row with a ratio > 1 and the loudest motor highlighted; checked on the generator's synthetic data with one motor amplified 2.5×.

### 6.7 Defaults against the reference tool (#33)

What the reference tool shows by default, from the owner's PIDtoolbox Pro v0.9 screenshots (#33) and its v0.8 tutorial video, against what OpenPID does and why. "Not recorded" means neither source shows the value; nothing is guessed, and no code of the reference tool was read.

| Screen | Setting | Reference tool | OpenPID default | Why |
|---|---|---|---|---|
| Step | Window selection | rule not public; on `btfl_027` 78 / 13 / 30 windows (roll / pitch / yaw) | stick input ≥ 80 °/s and a response that settles between 0.5 and 1.5: 65 / 14 / 27 windows | matched on the results (§6.2); 20 °/s gave 172 / 133 / 32 and curves that ended off 1 |
| Step | Part of the log analysed | leaves out the first and the last second | the automatic trim of take-off and landing ("Auto"), or the whole log ("All") | the trim follows the throttle and the motor rpm, so a long idle before take-off is left out too; the calibration of §6.2 used the reference tool's epoch |
| Step | Latency shown | "SR Latency": the time to 50 % of the mean response; "SP-Gyro Delay" as the other option | the same two, "SR latency" first | same quantity, same name |
| Step | Raw responses | "Raw", off | "Raw" (the response histogram), off | the mean is what is read; the spread is one click away |
| Step | Y axis | not recorded | 0 … 1.5, fixed ("Y max") | a fixed axis makes two logs comparable by eye |
| Step | Smoothing | several levels; the default is not recorded | off (0 ms); low / medium / high = 10 / 20 / 40 ms | smoothing hides a little of the overshoot the verdicts measure, so it is opt-in |
| Step | Y correction | a control exists; the default is not recorded | off | it rescales every window to end at 1, which would hide a response that really settles off 1 |
| Spectrum | Layout | roll, pitch, yaw, each with a "Sub 100Hz" panel | the same: three rows × (full range, below 100 Hz) | the low range is where propwash and frame resonances are |
| Spectrum | Unfiltered gyro | gyro solid, gyro prefilt dotted | the same, on | the effect of the filters is on screen without a second plot |
| Spectrum | Curve | one transform of the whole log, zero-padded to a power of two, its decibels smoothed by a moving average (web edition 1.0) | the same curve by default (D-001, option A; D-015, option A); Welch's power density as the second choice | a user who knows the reference tool reads the same numbers; the density stays one click away because it is the exact quantity and the one that shows a steady resonance |
| Spectrum | Smoothing | Medium of four levels: Low, Medium, High, Max, a moving average over 51, 151, 301 or 601 points | the same four levels for the curve, medium; for the density a moving average over 8 Hz of the power | same |
| Spectrum | Window | Hann, the whole log, zero-padded to the next power of two | the same for the curve; for the density 0.25 s segments, 1 s for the column below 100 Hz | the longer segment gives 1 Hz bins where 4 Hz bins leave 25 points |
| Spectrum | Level | `10·log10(2·\|X\|² / (fs·n))`, `n` the samples, the window's loss not put back, 0 Hz and Nyquist not doubled | the same for the curve; for the density (°/s)²/Hz in dB; the range automatic | the curve reads noise 6.8 dB below its density; the automatic range fits either |
| Freq × throttle | Columns | gyro prefilt beside gyro (its preset 1) | the same, per log | before and after the filters side by side |
| Freq × throttle | Throttle axis | 0–100 % | 0–100 %; "Zoom to the flown range" as an option | a zoomed axis stretched 25 bins into blocks |
| Freq × throttle | Lines over the maps | none from the data; fixed 20 / 60 Hz guides in its "<100Hz" view, whose printed mean and peak are taken between them | none; "RPM overlay" and "Notches" as options; no view below 100 Hz (the CLI's `--freq-lims` prints its numbers) | the owner: a line from the data reads as part of the map |
| Freq × throttle | Colour map | MATLAB "hot" (black, red, yellow, white) | Blackbox Explorer's black, red, white; a colour-blind safe option | the owner's choice (docs/design/plot-colours) |
| Freq × throttle | The map itself | segments of 0.3 s zero-padded to a power of two, 100 throttle columns of three percent each, a Gaussian smoothing ("medium"), mean and peak printed on each map from 100 Hz up | the same, all of it, as its web edition 1.0 (§6.4) | decisions D-005 (the owner, 2026-11-14) and D-015 (2026-11-27) |
| Freq × throttle | Colour limit | 0 … 0.5; −40 … 10 dB in its decibel view | the same; the automatic maximum (one scale per log) or a typed one as a choice | a fixed scale reads alike on every log; the automatic one keeps the contrast of a quiet log |
| Freq × throttle | Frequency axis | to half the log rate | the same; "Max frequency" lowers the top | the noise of interest is often below 500 Hz |
| Freq × time | Layout and channel | roll, pitch, yaw spectrograms of the unfiltered gyro, a power density in dB; no linear colour | the same; the spectrum at the position and the throttle are added | what the noise did when, without leaving the tab |
| Freq × time | The map itself | web edition 1.0: segments of 0.3 s zero-padded to a power of two, "Time smoothing" at "Max" (0.03 s apart), "Freq smoothing" at "Medium" (a mean of 5 rows); the first columns hold the segment that starts at their time | the same rule and the same two lists (§6.5), the first columns included | decisions D-006 (the owner, 2026-11-14) and D-015 (2026-11-27: the web edition 1.0) |
| Freq × time | Colour range | Z min −30, Z max 10 dB | the same, fixed; automatic (the 30th and 99.5th percentile of the dB values above 20 Hz) or two typed ends as a choice | a fixed scale reads alike on every log; the automatic one keeps the contrast of a quiet log |
| Freq × time | Frequency axis | to half the log rate | the same; "Max frequency" lowers the top | the noise of interest is often below 500 Hz |
| Log viewer | Rows | roll, pitch, yaw at ± 500 °/s, throttle and motors in a row of their own | the same; "Y scale ±" in the panel | same |
| Log viewer | Quantities shown | Gyro, Set point, Motors, Throttle | the same | same |
| Log viewer | Motor speeds | "RPS (Hz)": revolutions per second, on the axis of the motors' percent (0 … 150) | revolutions per second (Hz), in a row of their own that follows the data | same unit (the owner's decision D-010) |
| Log viewer | Sticks | two boxes beside the plots | a card on the throttle / motors row, with the flight modes | the owner's choice (docs/design/log-sticks) |
| Log viewer | Flight-mode changes | a dashed line through the panels, the names under the throttle row | the same, as an option that is off | the owner: off by default |
| Log viewer | Line smoothing | the web edition 1.0: "Smooth" Off / 2 / 5 / 10 / 20, a centred moving average over 3 / 5 / 11 / 21 samples (`2·floor(S/2) + 1`), cut at the log's ends (version 0.94: a local quadratic regression over 11 … 81 samples) | the web edition's five levels, Off by default; the lines and the values at the cursor only, never the channels or the analyses | the owner's decisions D-011 (C): known exactly, it makes a noisy gyro readable; D-015 (A): OpenPID follows the web edition 1.0 |
| Log viewer | Period | a red mark at each of two clicked times, "6681ms, 0.1497Hz" | "Period" in the panel: the next click or long press places a second mark beside the cursor, "Δt = 6681 ms · 0.1497 Hz" | the owner's decision D-011 (C) |
| Filter Sim | Rate the filter curves are computed at | a loop rate picked from a list (8 kHz as it comes up) | the loop rates of the craft from the log's headers, per filter (§6.6); the rate of the log when the headers give none | the craft's filters run at its loop rate; computed at the rate of the log they are other filters towards half that rate (decision D-007, the owner, 2026-11-16) |
| Filter Sim | Delay printed | the web edition 1.0: per filter its phase delay and phase lag at "Delay @" 25 Hz (1 Hz on request; version 0.94 printed at 1 Hz), the RPM notches per harmonic of one motor, the sum of each column (an RPM notch once per motor) and the total | the same: per part and per RPM harmonic, the low-passes, the notches, the total, at "Delay at" 25 Hz or 1 Hz; "delay at 100 Hz" of the whole chain beside them | the figures the two tools can be compared on (D-007, D-015) |
| Filter Sim | RPM notch fade | every harmonic fades with the motor frequency from the minimum over the fade range; none below the minimum | the same, in the curves and in the simulated gyro (§6.6); the firmware fades each harmonic by its own frequency, which only differs below the minimum plus the fade range | one rule for the curves and the simulation (D-015; the owner, 2026-11-28) |
| Filter Sim | What runs through the filters | a step, an impulse or a chirp; it reads no log | the log's own unfiltered gyro, at the rate of the log, against the filtered gyro it logged | the fit to the flight and the what-if on real noise are what the tab is for; the step response of a single filter, the chirp and the magnitude as a ratio are not taken over |
| Sliders | Slider tool | start gains and five ratios (P:D, P:I, roll:pitch, yaw, master) | the firmware's own sliders when the log has them, else the same five ratios over the logged gains | Betaflight's sliders give commands to paste; the ratios keep every other firmware from a dead end |

### 6.8 Cache and incrementality

`ResultStore` caches an `Output` by the key `(session_id, epoch, analysis_id, hash(params))`. Heavy computations run on a worker thread (`std::thread` plus a channel; `rayon` only if measurements show the need); the GUI receives progress and never blocks.

---

## 7. GUI (`openpid-app`)

### 7.1 Technology

**egui + eframe (wgpu backend) + egui_plot**, ADR-0002. Pure Rust, one binary per platform (macOS/Windows/Linux), GPU rendering, built-in multi-touch (`MultiTouchInfo`: pinch zoom, two-finger pan, rotation), an active community, stable releases.

Alternatives considered: `iced` 0.14 (Elm architecture, fewer ready plot components), `slint` 1.18 (its own markup DSL, licence GPLv3 / royalty-free with restrictions / commercial), `tauri` (a web stack, against P1).

### 7.2 Application structure

```
AppState
├─ Workspace { logs: [LoadedLog], active: {A, B}, epoch: {A, B} }
├─ ResultStore (analysis cache)
├─ ViewState (current tab, the parameters of every tool, zoom/pan)
└─ Prefs (theme, touch mode, units, language)

Views (each a struct implementing trait View { fn ui(&mut self, ctx, state) })
├─ LogViewer      — time plots, epoch selection, A/B cursor sync
├─ StepResponse   — curves, metrics, spread histogram
├─ Spectral2D     — PSD, A/B overlay, frequency markers
├─ HeatmapThr     — freq × throttle, notch/RPM overlay
├─ HeatmapTime    — freq × time, player (phase 2)
├─ SliderTool     — PID slider ↔ gains
├─ FilterSim      — (phase 2)
├─ SetupInfo      — log check, frame statistics, setup and headers of every log side by side
└─ Settings
```

- A heatmap is rendered into a texture (`ColorImage` → `TextureHandle`) once per data change; axes and overlays are drawn on top through `egui_plot`. That keeps 60 fps even on 100 × 1000 grids.
- Every tool parameter is a plain `struct`, serialised into a "project" (`.openpid.json`, the `openpid_analysis::Project` v1 schema with a default for every field): logs with paths relative to the project file, the session and epoch of every slot, the active tab, touch mode, every tool parameter. Project → Open / Save as, drag-and-drop of a `.openpid.json`, or a command-line argument; `openpid run <analysis> --project p.openpid.json` takes the log of slot A, its session, epoch and parameters from the project (the `--axis/--channel/--epoch` flags win).
- **Touch mode**: switched on automatically at the first touch event or by hand; it enlarges the controls (≥ 44 pt) and adds gestures: pinch zooms an axis (egui classifies a horizontal or vertical pinch, egui_plot scales the matching axis), two fingers pan, a long press (≥ 0.6 s without moving > 8 px) places the measuring cursor in the log viewer, a double tap resets the zoom. The channel list of the log viewer is height-limited and scrolls, so in touch mode it does not push the plot away.
- Themes: dark (the default, PTB-like) and light; UA/EN localisation through a simple string table.
- **Settings** (phase 1): theme, touch mode and units (deg/s ↔ rad/s, g ↔ m/s²) are saved in `prefs.json` in the platform's configuration directory (`~/.config/openpid`, `~/Library/Application Support/openpid`, `%APPDATA%\openpid`; override with `OPENPID_CONFIG_DIR`). Unknown fields are ignored, missing ones take their defaults, so versions can share the file. The units apply to the log-viewer traces; the analyses stay in deg/s.

### 7.3 The user's workflow

1. Open a file (the `rfd` dialog or drag-and-drop) → the list of sessions in the file → pick one.
2. Log viewer: see the whole flight, pick the epoch (in PTB the "start/end sec" fields; here also by dragging the bounds on the plot).
3. Go to a tool; parameters change and the result is recomputed in the background.
4. Load log B, compare.
5. Export: a PNG of the plot, CSV/JSON of the results, (phase 3) a settings diff.

---

## 8. CLI (`openpid-cli`)

```
openpid info  <log>                      # sessions, firmware, diagnostics
openpid decode <log> --session 1 --csv   # blackbox_decode-compatible CSV
openpid run step <log> --axis roll --epoch 5..60 --json
openpid run psd  <log> --channel gyro.filtered.roll
openpid run thr-heatmap <log> --png out.png
```

`openpid gen [<spec.json>] [--out synthetic.csv]` (`openpid-sim::SignalSpec`): a synthetic session with known ground truth: a throttle profile (constant / ramp / sine), stick input (steps / chirp / sine), a first-order plant with delay, motor harmonics tied to the throttle, white/pink noise and tones, a PT1 "firmware" filter, jitter and dropouts. Written as a scaled CSV with the canonical column keys, which `openpid` opens like any log (`gen --example` prints the default spec), or, with `--out <name>.bbl`, as a Betaflight Blackbox log through the writer of §5 (`--firmware` names the release whose format is written), for any tool that reads such logs. The generator tests of the analyses (`crates/openpid-analysis/tests/synthetic.rs`) are built on it.

The CLI uses the same registries as the GUI and is the basis of the golden tests in CI (the output is compared with `tests/golden/*.json`).

---

## 9. Autotune / device integration (phase 3, the architectural groundwork)

- A `Recommender` receives a `FlightSession` plus the analysis results and returns `Vec<Proposal>` (`{ path: "pid.roll.d", from, to, rationale, confidence }`).
- `Exporter("betaflight-cli")` turns `Proposal`s into `set …` commands / a diff.
- Implemented (v1.0): `openpid-core::recommend` (`Proposal`, `Exporter`, `diff_headers`), `openpid-analysis::recommend::Recommend` with three rules and explicit evidence (overshoot → D, an uncovered peak → notch, headroom above the gyro LPF → cutoff), `openpid-fmt-blackbox::BetaflightCli`, `openpid diff` and `openpid run recommend --cli`.
- `FormatRegistry::slider_model` falls back to `openpid_core::RatioSliders` (firmware-agnostic: master, P:D, P:I, roll:pitch and yaw ratios over the logged gains, rounded to the firmware's gain step, no commands) when the profile has no slider model, so a log with PID gains always has sliders.
- The exporter and the slider model of a log are asked from its firmware profile through the format registry (`FormatRegistry::exporter(&session)`, `slider_model(&session)`; ADR-0015): the app and the CLI name no firmware. Betaflight (and a log that does not name its firmware) has the CLI exporter; INAV, Rotorflight, `EmuFlight` and `ArduPilot` have none yet, so the Advice tab shows their proposals without commands and `--cli` reports that there is no export.
- Later: a `Device` trait (MSP over serial) to read and write settings and to download logs from the FC. The decision is ADR-0014: no device access in v1.0; later a separate `openpid-msp` crate behind the `device` feature on `serial2` (pure Rust), writes only with confirmation and a read-back.

None of these parts needs a change in `core`: all of them are new implementations of existing traits.

---

## 10. Dependencies (the initial list, ADR-0001)

| Crate | Why | Why not our own |
|-------|-----|-----------------|
| `eframe`/`egui`/`egui_plot` | GUI, windows, GPU | An own UI toolkit is years of work |
| `wgpu`, `winit` | transitively through eframe | the same |
| `rustfft` | FFT | an own FFT is possible, but rustfft is reference-validated, pure Rust, SIMD; the risk of mistakes in our own outweighs the benefit |
| `serde` + `serde_json` | projects, golden tests, export | the de-facto standard, pure Rust |
| ~~`memmap2`~~ | zero-copy of big logs | not needed: logs are read whole into memory (audit 2026-11-05, removed from the workspace) |
| `rfd` | native file dialogs | platform APIs |
| `thiserror` | error types | only a derive macro; possible without it |
| `clap` (CLI only) | argument parsing | optional; replaceable by a hand-written parser |

Dev only: `proptest`, `criterion`, `insta` (snapshots); `cargo-fuzz` with `libfuzzer-sys` only in the separate `fuzz/` package (ADR-0013). Everything else is added only through an ADR. `cargo deny` checks licences (allow: MIT/Apache-2.0/BSD/Zlib/MPL-2.0, aligned with Q1) and duplicates.

---

## 11. Quality and testing

- **Unit**: the blackbox encodings (round trip), predictors, windows, the FFT wrapper, filters (frequency response against the analytic formulas).
- **Reference**: `tools/reference/*.py` generates fixtures (JSON) for step / PSD / heatmap on synthetic signals and on the reference logs; the Rust tests compare with tolerances.
- **Conformance**: our decoder against the parser of Blackbox Explorer on `tests/logs/*` (every flight log in full: every frame, table and event; ADR-0005).
- **Golden**: the CLI output on the reference logs is pinned in `tests/golden`; an algorithm change is a deliberate golden update described in the PR.
- **Fuzz**: every decoder entry point with cargo-fuzz / libFuzzer (`fuzz/`, ADR-0013): weekly with a time budget and for a minute on decoder PRs (`fuzz.yml`), with dictionaries of the format tokens.
- **Bench**: `criterion` for the decoder (MB/s) and for step / heatmap (ms per 60 s of log at 8 kHz).
- **CI**: a GitHub Actions matrix macOS/Windows/Linux: `fmt`, `clippy -D warnings`, tests, `cargo deny`, release binaries. Performance targets: an 8 kHz × 3 min log decodes in < 1 s, every phase-1 analysis in < 2 s on a laptop.
- **Lints**: `#![deny(unsafe_code)]` in every crate except `fmt-blackbox` (mmap) with documented `unsafe` blocks; `clippy::pedantic` selectively.

---

## 12. Phase plan

| Phase | Content | Done when |
|-------|---------|-----------|
| 0 — Foundation ✅ | workspace, the `core` model and traits, `fmt-blackbox` (BF/Emu/RF), `fmt-csv`, `cli info/decode`, conformance and robustness tests, CI | Conformance with the independent `blackbox-log` decoder on every test log; since 2026-11-09 also whole-log conformance with Blackbox Explorer (#137) |
| 1 — PTB (free) parity ✅ | the `dsp` basis, step, PSD, heatmaps, a GUI with 7 tabs, A/B, touch, the PID slider tool (Betaflight simplified tuning, checked on 4.5 and 2025.12 logs). Audit 2026-11-05, moved to the backlog (milestone v0.4 unless stated otherwise): projects (#31), PNG/CSV export (#32), PTB default comparison (#33), touch gestures §7.2 (#35), theme / localisation (#34), the Settings tab and saved Prefs (#53), frequency markers in the spectrum (#51), dragging the epoch bounds on the plot (#52), the segment counter on the heatmap (#54), Y-offset / latency in the step response (#50), deconvolution property tests (#55, v0.3), `blackbox_decode` CSV fixtures from phase 0 (#49, v0.2; replaced by the Blackbox Explorer reference, #137) | The user reproduces the whole usual PTB workflow in OpenPID |
| 2 — Pro parity ✅ | filters / sim (ADR-0012), notch / RPM overlay 2D (a 3D surface tab was built and removed on 2026-11-10, §2), the RPM estimator, the generator (`openpid gen`), motor noise (in the CLI; its tab was removed on 2026-11-10), the spectrum player, benchmarks (#36), fuzzing (ADR-0013), touch gestures, UA/EN localisation, the user guide; the ArduPilot (ADR-0010) and INAV formats done, KISS/Fettec/QuickSilver wait for sample logs (#18) | Every row of the §2 table is "yes" (except the formats without samples) |
| 3 — Extensions ✅ | a `Recommender` with three rules and evidence, the Advice tab, `openpid run recommend --cli`, `openpid diff`, the Betaflight CLI exporter; MSP postponed (ADR-0014) | The first recommendation a user really applies: the `set …` text from the Advice tab |

---

## 13. Risks

| Risk | Mitigation |
|------|------------|
| Format details between firmware versions (field names, scales, debug modes) | Profiles plus conformance with Blackbox Explorer; collect a library of test logs from the community |
| No public specification for KISS/Fettec/QuickSilver/ArduPilot | Separate `fmt-*` crates, each after samples arrive; ArduPilot (the self-describing DataFlash `FMT`) is the best documented |
| Our plots differ from PTB "by eye" because of other smoothing parameters | The parameters are in the UI with PTB-compatible defaults; the difference is documented |
| egui performance on large point arrays | Decimation (min/max per pixel) for line plots, textures for heatmaps |
| Licence cleanliness | No code copied from GPL sources; only own implementations from the algorithm descriptions |

---

## 14. Open questions

See `docs/OPEN-QUESTIONS.md`. The answers to Q1–Q5 were needed before phase 0.

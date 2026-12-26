# Tube Channel

**A circuit-modelled channel strip for Windows, macOS, and desktop audio workstations.** Tube Channel combines a preamp, compressor, four-band equalizer, output stage, and optional power-supply simulation in one plug-in.

> **Circuit files:** the circuit netlists (`Netlists/`) are not part of the public repository, so the public source does not build a complete plug-in on its own. The downloads are offline until a new version is ready.

![Digital interface: input, compressor, equalizer, and output](docs/ui-digital.png)

The interface is available in a digital layout and an analogue-style layout. Both control the same audio model.

| Digital | Analogue-style |
|---|---|
| ![Digital interface](docs/ui-digital.png) | ![Analogue-style interface](docs/ui-analogue.png) |

## Version 2.0.0

**2.0.0** moves Tube Channel from JUCE to [OpenPluginSDK](https://github.com/MistaMin/OpenPluginSDK), with the editor drawn by GoodLookin DRI. The audio model is the same code as 1.2.x.

- Projects and presets saved with 1.x open with the same settings. At the default settings the output is bit-identical to the 1.2.5 build (VST3, 48 kHz).
- New: **Autogain** (loudness-matched output) and **Delta** (hear only what the processing changes), both off by default.
- Engine, oversampling and phase changes are built in the background and faded in.
- An offline render always starts with the circuit at rest, so repeated bounces match.
- Removed: the plug-in's own undo history, the CPU readout and the standalone app.

See the [2.0.0 release notes](docs/RELEASE_2.0.0.md) and the [changelog](CHANGELOG.md).

## Download

The downloads are offline until a new version is ready; the links in this section do not work until then.

Pick the download for your operating system. 2.0.0 installs over 1.x: it has the same plug-in ids.

**macOS (11 or later, Apple silicon and Intel)** — [Tube-Channel-2.0.0-macos.pkg](https://github.com/MistaMin/TubeChannel/releases/download/v2.0.0/Tube-Channel-2.0.0-macos.pkg) ([SHA-256](https://github.com/MistaMin/TubeChannel/releases/download/v2.0.0/Tube-Channel-2.0.0-macos.pkg.sha256))
Signed and notarized. The installer lets you choose VST3, Audio Unit, CLAP, LV2 and AAX.

**Windows (10 or later, x64)** — [Tube-Channel-2.0.0-windows-x64-setup.exe](https://github.com/MistaMin/TubeChannel/releases/download/v2.0.0/Tube-Channel-2.0.0-windows-x64-setup.exe) ([SHA-256](https://github.com/MistaMin/TubeChannel/releases/download/v2.0.0/Tube-Channel-2.0.0-windows-x64-setup.exe.sha256))
An installer for VST3, CLAP and LV2. No AAX on Windows.

**Linux (x86_64, glibc 2.35 or later)** — [Tube-Channel-2.0.0-linux-x86_64.tar.gz](https://github.com/MistaMin/TubeChannel/releases/download/v2.0.0/Tube-Channel-2.0.0-linux-x86_64.tar.gz) ([SHA-256](https://github.com/MistaMin/TubeChannel/releases/download/v2.0.0/Tube-Channel-2.0.0-linux-x86_64.tar.gz.sha256))
VST3, CLAP and LV2. Extract the archive and copy the contents of `usr/lib/vst3`, `usr/lib/clap` and `usr/lib/lv2` into `~/.vst3`, `~/.clap` and `~/.lv2` (or extract it at `/`).

There is no standalone app in 2.0. All packages include the user guide and the license texts. The Windows and Linux builds are made and tested by automated builds; they were not tried in a host on those systems before release. Browse all downloads, 1.2.4 included, on [GitHub Releases](https://github.com/MistaMin/TubeChannel/releases).

> **Windows may show a security prompt.** The Windows installer is not code-signed, so Windows SmartScreen might show a blue "Windows protected your PC" message the first time you run it. Click **More info**, then **Run anyway**.

## User guide

See the [Tube Channel User Guide](docs/USER_MANUAL.md) for the complete control reference, signal-flow diagrams, quality-mode details, and setup notes. It describes 2.0; the [changelog](CHANGELOG.md) lists what each version changed.

For engineering teams, the [HQ-to-Eco engineering guide](docs/HQ_TO_ECO_ENGINEERING_GUIDE.md) documents the model-reduction process, measurement pipeline, validation, compatibility work and reusable project handoff.

## Modes and oversampling

The System page has three engine buttons, in this order: **Eco**, **Circuit**, **HQ**.
Eco is the new-instance default and uses the reduced engine. Circuit is the renamed
Default mode with its prototype detector; HQ uses the original modeled detector.
The original circuit code remains available in Circuit and HQ.

Three separate small buttons select **2x**, **4x**, or **8x** (the Derp symbol).
Oversampling applies independently to every engine at every session rate. Clicking
the selected oversampling button returns to **1x**, shown with no button lit.
New instances start at 1x to retain Eco's low CPU cost. **+L LINEAR** chooses
linear-phase filters and reports their latency when oversampling is active;
minimum-phase filtering reports zero latency.

Older saved states retain their previous adaptive oversampling and quality mapping.
The first engine click freezes their current factor as an independent setting.
The legacy Quality automation parameter retains its three-value range; the new
Oversampling parameter is appended after the existing parameters.

Eco approximates the stages with calibrated filters, nonlinear maps, the retained
optical response, and reduced supply/load states. Heavy-drive harmonics and aliasing
differ; Eco is not circuit-identical. Oversampling increases CPU cost; the published
Eco measurements use its 1x default. PSU SIM is off for new instances.

## Audio model

In Circuit and HQ, the audio path is solved sample by sample at the selected oversampling rate. Eco uses fixed-cost filter and nonlinear stages. The detector is mode-selected and runs at the session rate. The supply model can feed changing rails back into the audio stages when enabled.

![Signal flow and supply interaction](docs/signal-path.svg)

Stereo processing uses a lockstep circuit pair. Tests compare it with two independent channels to better than -125 dB. The circuit netlists are embedded at build time.

## Performance

Earlier development measurements on an Apple M1 Max at 48 kHz, 2x, 256-sample blocks, with circuit noise and component tolerances on, processing a -18 dBFS sine:

| Configuration | Measured real-time CPU |
|---|---:|
| Mono, supply simulation on | about 35% |
| Mono, supply simulation off | about 30% |
| Stereo, supply simulation on | about 70% |
| Stereo, supply simulation off | about 60% |

These measurements predate the current quality-mode mapping and came from a machine that was not idle; use them as historical reference only. Actual results vary by host, session settings, and computer. The supply simulation is off by default for new instances.

## Build from source

The plug-in is the Rust crate in [`plugin/`](plugin/README.md). It compiles the circuit code in `Source/` (C++, no framework) behind a C interface. You need Rust, a C++ compiler, and a checkout of OpenPluginSDK at the revision `plugin/Cargo.toml` pins for its bundle scripts.

```sh
cd plugin
cargo test --release
scripts/build.sh --archs universal --out dist   # CLAP, LV2, VST3, Audio Unit, AAX; nothing is installed or signed
```

VST3, Audio Unit and AAX need their SDKs (`VST3_SDK`, `AU_SDK`, `AAX_SDK`, or a `Dependencies` folder beside the repository). AAX also needs a separately licensed AAX SDK and PACE signing access. `scripts/build.sh --qa` builds a test copy with its own ids that installs beside a release.

The JUCE project in the repository root (`CMakeLists.txt`, `Source/Plugin`, `Source/UI`) is what 1.2.x was built from. It is kept as the reference for the port and is no longer developed.

## Repository layout

| Folder | What it holds |
|---|---|
| `plugin/` | The 2.0 plug-in: parameters, state, editor, tests, build script |
| `Source/` | The circuit, channel, hybrid (Eco) and oversampling code both builds share; the 1.2.x JUCE plug-in and editor |
| `Netlists/` | The circuit netlists, embedded at build time; not part of the public repository |
| `docs/` | User guide, release notes, engineering notes, measurements |
| `tests/`, `tools/`, `installer/` | The 1.2.x tests, fitting and packaging tools |
| `qa/` | Test evidence per run |

## License

Tube Channel source code is MIT licensed, copyright Marcos Quirino Deida; see [LICENSE](LICENSE). All official plugin binaries, including the macOS AAX binary, are freeware under [BINARY_LICENSE.txt](BINARY_LICENSE.txt). The package includes the applicable third-party license texts. See [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) for the dependency list and build requirements.

VST is a registered trademark of Steinberg Media Technologies GmbH. Audio Units is a trademark of Apple Inc. AAX and Pro Tools are trademarks of Avid Technology, Inc.

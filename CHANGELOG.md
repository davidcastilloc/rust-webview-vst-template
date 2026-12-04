## [1.1.3](https://github.com/davidcastilloc/rust-webview-vst-template/compare/v1.1.2...v1.1.3) (2026-12-04)

### Bug Fixes

* **webview:** gate AtomicU32 import with cfg(windows) for macOS/Linux clippy and bump actions to v7 ([48da0d7](https://github.com/davidcastilloc/rust-webview-vst-template/commit/48da0d791b7467c89639c456e3875c27ed257bc7))

## [1.1.2](https://github.com/davidcastilloc/rust-webview-vst-template/compare/v1.1.1...v1.1.2) (2026-12-04)

### Bug Fixes

* **xtask:** prevent webview scaffold ID collisions and add cross-platform Win/macOS/Linux CI with xtask audit ([ee40772](https://github.com/davidcastilloc/rust-webview-vst-template/commit/ee40772ca3a476a573c08c025a51036c55616a6f))

## [1.1.1](https://github.com/davidcastilloc/rust-webview-vst-template/compare/v1.1.0...v1.1.1) (2026-12-04)

### Bug Fixes

* **xtask:** make --ui wgpu-egui scaffold compile zero-alloc GOLD and update llms-full.txt to v2 ([0b2ed31](https://github.com/davidcastilloc/rust-webview-vst-template/commit/0b2ed31802f7f66d7db49bd5bb1dda1ffab6ba2b))

## [1.1.0](https://github.com/davidcastilloc/rust-webview-vst-template/compare/v1.0.0...v1.1.0) (2026-12-04)

### Features

* **core:** add native GATE-04 contract macro, DragReadyState, and bounded CustomEventQueue ([dd042a4](https://github.com/davidcastilloc/rust-webview-vst-template/commit/dd042a4e89e027f1a747e97ce28a894caa5ae7de))
* **core:** promote AtomicMeterBridge, 6-skin palette, editor_open, and UiPreferences ([eb3239b](https://github.com/davidcastilloc/rust-webview-vst-template/commit/eb3239b7b48227ff4079396ee0559572dfddfc1f))
* **dnd:** add reusable base_plugin_dnd crate for multi-file Win32 CF_HDROP drag-to-DAW ([ddc539e](https://github.com/davidcastilloc/rust-webview-vst-template/commit/ddc539eacb288c0a950085f0e47bf03fe4fe75ab))
* **sdk:** expand QWERTY key forwarding in wgpu_egui, add cross-platform xtask audit, and update sync script ([e99527c](https://github.com/davidcastilloc/rust-webview-vst-template/commit/e99527ceddb321804445c6d8ed7c2e3c15e8f474))
* **ui:** add base_plugin_wgpu_egui with wgpu 25 DX12, egui 0.32, 6 skins, incoming drop, and WaveformRuler ([ca1da47](https://github.com/davidcastilloc/rust-webview-vst-template/commit/ca1da47c77663b32e5d686c92412aaa1c623f486))
* **xtask:** add --ui <webview|wgpu-egui> multi-UI plugin scaffolding ([20f817d](https://github.com/davidcastilloc/rust-webview-vst-template/commit/20f817da8c954612baa8f6836585eb4140c743ad))

### Bug Fixes

* **dnd:** backport deferred HWND-subclassed DoDragDrop, SafeFileDropTarget, and OleMainThreadWndClass timer pump ([ad8dacc](https://github.com/davidcastilloc/rust-webview-vst-template/commit/ad8dacc5a223891b1c19a4065acf364659ce0883))

## 1.0.0 (2026-11-08)

### Features

* **docs:** add visual identity, semantic-release, GitHub Pages portal, and llms.txt vibe-coding kit ([ea515a1](https://github.com/davidcastilloc/rust-webview-vst-template/commit/ea515a131476026c46ad9cfeae4c8dfcc778aa2f))
* initial release of decoupled Rust + WebView + audio-ui VST3/CLAP/Standalone template & SDK ([73710bb](https://github.com/davidcastilloc/rust-webview-vst-template/commit/73710bb80a271c3a37a2af8388a6de951dce868a))

### Bug Fixes

* **ci:** allow vst3_com macro trailing semicolon lint across Rust compiler versions ([88b0b60](https://github.com/davidcastilloc/rust-webview-vst-template/commit/88b0b60c481b6ada15ce85e6948fdf6dd60e81a9))
* **release:** include conventional-changelog-conventionalcommits preset in npx runner ([9bb3999](https://github.com/davidcastilloc/rust-webview-vst-template/commit/9bb3999460d104ea7d6d1ba9f89dcf37218a78c5))

# Changelog

All notable changes to this project will be documented in this file. This file is automatically maintained by [semantic-release](https://github.com/semantic-release/semantic-release).

## [1.0.0](https://github.com/davidcastilloc/rust-webview-vst-template/releases/tag/v1.0.0) (2026-11-08)

### Features

* **dsp_core:** zero-allocation DSP primitives (`StateVariableFilter` TPT ZDF, `LadderFilter24dB`, `CombFilter`, `AllpassFilter`, `AdsrEnvelope`, `LfoOscillator`, `FeedForwardCompressor`, `BrickwallLimiter`, `StereoDelayLine`, `StereoChorus`, `AlgorithmicReverb`, `OnePoleSmoother`, `SeqLockArray`, `SpscRingBuffer`).
* **base_plugin_core:** universal `DspEngine` trait with PDC (`latency_samples`, `tail_samples`), $O(1)$ `AtomicParamBank`, and `declare_plugin_contract!` certification macro.
* **base_plugin_webview:** serverless `GenericWebViewEditor` (`app://localhost/index.html`), 60 FPS `AtomicMeterBridge`, Win32 `HWND_MESSAGE` timer pump, resizable window styles, and per-host WebView2 User Data Folder isolation.
* **base-plugin-ui:** `@plugin-base/ui-bridge` component library over `@audio-ui/react` & `@audio-ui/core` with 6 Hardware Skins (`minimal`, `dark`, `retro`, `synth70`, `gunmetal`, `phosphor`).
* **studio_bus_comp:** complete VCA Bus Compressor + Sidechain HPF + Tape Saturator reference plugin (`.vst3`, `.clap`, and `.exe` standalone with built-in 120 BPM test loop).
* **ai-ready:** `llms.txt`, `llms-full.txt`, and `docs/VIBE_CODING_PROMPTS.md` for autonomous coding agents and vibe coders.

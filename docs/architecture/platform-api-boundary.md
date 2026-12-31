# Reborn ↔ Y2Linux platform API boundary

The platform's side is [Platform API v1](https://github.com/SchulzCode/Y2Linux/blob/main/docs/architecture/platform-api-v1.md).

```
reborn-ui (pages, diagnostics, screens)   ← typed models only, no I/O
        ↑ AppModel / typed views
app/reborn (Runtime)                      ← presents state, executes Effects
        ↑ typed state, typed actions
reborn-platform (client, power, wifi, bluetooth, storage, input, workload, contract)
        ↑ y2-platform CLI · /run/y2 records · power socket · D-Bus · evdev · sysfs
Y2Linux platform services → kernel → hardware
```

## Rules

1. **Y2-specific access lives in `reborn-platform`.** Y2Linux runtime
   records (`/run/y2`, `/etc/y2linux`, `/data/system`), the `y2-platform`
   and `y2-media` tools, Y2 device names, backlight and power-supply sysfs,
   the workload device and the power socket are only touched there.
2. **The UI receives typed models.** `reborn-core::platform` defines
   `BatteryState`, `ChargingState`, `LowBattery`, `SleepState`/`SleepPhase`/
   `SleepProblem`/`WakeReason`, `BluetoothQuality`, `StorageState`,
   `VolumeSpace`, `SdCard`, `UsbTransfer`, `UpdateState`/`UpdatePhase`/
   `UpdateProblem`, `HealthLevel`, `WifiProblem`, `PlatformInfo`,
   `PlatformSnapshot`, `DiagnosticSection`/`Fact`, `ShutdownIntent` and
   `OperationResult`. The UI also receives `WifiView`, `BluetoothView` and
   their device/network views. `reborn-ui` and `reborn-core` production code
   use no `std::fs`, `std::process`, sockets or `serde_json::Value`.
3. **One owner per state.** Battery, charging and low battery: Y2Linux
   (`/run/y2/power.json` via `power::battery`). Storage, USB, update and
   health: Y2Linux status (via `client::snapshot`). Wi-Fi readiness:
   Y2Linux (`readiness` record) via `wifi::problem` and the app projection.
   Active Bluetooth codec: the BlueALSA transport observation. Reborn
   presents these; it does not re-derive them.
4. **One poller.** `client::Client` is a single worker. The application
   requests a refresh when a platform-backed screen becomes visible and
   then at most every 15 s (4 s on PC Transfer and Sleep), never with the display off.
   Operations trigger one refresh afterwards. Battery is read every 2 s from
   the platform's power record (file reads, no process).
5. **Application-owned standard APIs stay in Reborn.** FFmpeg decode and
   DSP (`reborn-media`), the ALSA sink (`reborn-audio`), SQLite library
   (`reborn-library`), DRM/GBM/EGL rendering (`reborn-graphics`), the
   control socket and Reborn's own `/data/reborn` state.
6. **Guarded.** `app/reborn/tests/architecture_guard.rs` fails on any new
   platform literal (`/sys/`, `/proc/`, `/dev/`, `/run/y2`, `/etc/y2linux`,
   `/usr/sbin/y2`, `/usr/bin/y2`, `/data/system`, `/run/wpa_supplicant`) or
   `Command::new` outside `reborn-platform` and an explicit, justified
   allowlist, and on I/O in `reborn-ui`/`reborn-core`.

## Typed actions

| Action | API |
| --- | --- |
| Wi-Fi on/off, scan, connect, saved connect, forget, disconnect | `wifi::Command::{Power, Scan, Connect, Saved, Forget, Disconnect}` |
| Bluetooth on/off, scan, pair, connect, disconnect, forget, pairing confirm | `bluetooth::Command::{Power, Scan, Pair, Connect, Disconnect, Forget, Confirm}` |
| Codec preference | `bluetooth::Command::Codec`; choices from `bluetooth::Status::codec_choices` |
| The player's Bluetooth name (#217) | `bluetooth::Command::Name` → `radiod::Request::DeviceName`; shown from `bluetooth::Status::name` |
| Shutdown / restart request and acknowledgement | `power::request_shutdown`, `power::shutdown_intent`, `power::acknowledge_shutdown` |
| Backlight off/on, brightness | `power::blank`, `power::brightness_available`, `power::set_brightness` |
| Update check, stage, apply, cancel, rollback | `PlatformTask::Update*` via `client::Client` |
| Deliberate sleep | `PlatformTask::SleepRequest` → `y2-platform sleep request`; typed `power.sleep` observation |
| SBC/LDAC quality, LDAC ABR | `PlatformTask::{SbcQuality, LdacQuality, LdacAbr}` → `codec-settings`; saved/effective state kept separate |
| Redacted report export | `PlatformTask::DiagnosticsExport` → `export-diagnostics`; separate from private `Export` |
| Export, health, network check, benchmarks | `PlatformTask::{Export, Health, NetworkCheck, StorageBenchmark, LibraryBenchmark}` |
| Bluetooth PCM lease (codec-switch exclusion) | `bluetooth::playback_pcm_lease` |
| Application readiness, maintenance gate, splash evidence | `contract::{application_ready, maintenance_pending, splash_evidence}` |

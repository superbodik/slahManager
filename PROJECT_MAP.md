# slahManager project map

```
slahManager/
├── SlahManager.slnx
├── PROJECT_RULES.md
├── PROJECT_MAP.md
├── README.md                  public description and download instructions
├── .gitignore
├── dist/                      published single file executable (generated)
├── release/                   build attached to GitHub releases (generated)
├── windows/                   slahOS: Windows image build analysis and scripts
├── updates/                   update patches and the signing key generator
├── site/                      slahmanager.pp.ua static website
├── data/                      tweaks, presets and strings shared by both versions
├── rust/                      Rust rewrite (Slint UI)
├── tools/UpdatePublisher/     signs the update manifest and uploads it to the server
└── src/SlahManager/
    ├── SlahManager.csproj
    ├── App.xaml / App.xaml.cs
    ├── Assets/
    ├── Properties/
    ├── Data/
    ├── Infrastructure/
    ├── Localization/
    ├── Models/
    ├── Services/
    ├── ViewModels/
    ├── Views/
    └── Themes/
```

## Entry point

| File | Purpose |
| --- | --- |
| `App.xaml` | Merges theme dictionaries and maps each page view model to its view. |
| `App.xaml.cs` | Single instance check, builds services, applies the saved language, starts Game Boost, creates the tray, supports the `--tray` start mode, stops everything on exit. |
| `SlahManager.csproj` | Project definition. Embeds `Data/**/*.json`. Picks the manifest by configuration. |

## Assets

| File | Purpose |
| --- | --- |
| `app.ico` | Application icon, seven sizes. Used by the executable and the tray. |

## Properties

| File | Purpose |
| --- | --- |
| `admin.manifest` | Release builds. Requires administrator rights and enables per monitor DPI. |
| `standard.manifest` | Debug builds. Runs as the invoking user. |
| `PublishProfiles/SingleExe.pubxml` | Self contained, compressed, single file win-x64 publish into `dist/`. |

## Data

Embedded in the assembly. Edit the files and rebuild.

| Path | Purpose |
| --- | --- |
| `Tweaks/gaming.json` | Game Mode, game capture, multimedia scheduler, responsiveness, network throttling, pointer, foreground boost, GPU scheduling, power plan. |
| `Tweaks/input.json` | Global timer requests, accessibility popups, windowed game optimizations, USB suspend, PCIe link state, core parking, CPU full speed. |
| `Tweaks/network.json` | Wi-Fi power saving, adapter sleep, low latency Ethernet, Nagle, update sharing. |
| `Tweaks/performance.json` | Startup delay, menu delay, SysMain, background apps, Fast Startup, transparency, window animations. |
| `Tweaks/privacy.json` | Diagnostic data, telemetry services and tasks, advertising ID, suggestions, web search, activity history, Recall, widgets. |
| `Tweaks/debloat.json` | Removal of preinstalled apps. All entries are permanent. |
| `Strings/en.json` | English interface text. Fallback language. |
| `Strings/ru.json` | Russian interface text and tweak translations. |

## Infrastructure

Cross cutting helpers with no business logic.

| File | Purpose |
| --- | --- |
| `AppPaths.cs` | Data folder and file locations. The `SLAHMANAGER_DATA` variable moves everything to another folder. Derives the instance key. |
| `EmbeddedData.cs`, `EmbeddedFile.cs` | Reads the embedded JSON files. |
| `JsonSettings.cs` | Shared JSON options: camelCase, string enums, out of order polymorphic metadata. |
| `Logger.cs` | Append only file log under the data folder. |
| `SingleInstanceGuard.cs` | Named mutex and show signal so a second launch reopens the first window. |
| `Processes/` | `ProcessRunner`, `ProcessResult`, `PowerShellRunner`, `PowerShellText`: external programs and generated scripts. |
| `Native/` | Raw Windows API imports: `Kernel32`, `Advapi32` with `Privileges`, `NetApi32` (local account name, full name and password), `Ntdll`, `PowrProf`, `Shell32`, `User32`, their structures, `ProcessHandle` for process queries and power throttling, `NvApi` (NVIDIA digital vibrance) and `AdlApi` (AMD saturation), both loaded at run time only when the driver is present. |

## Localization

| File | Purpose |
| --- | --- |
| `AppLanguage.cs`, `AppLanguageExtensions.cs` | Supported languages and their file codes. |
| `StringTable.cs` | Loads a string table from the embedded data. |
| `Localizer.cs` | Current language, key lookup with English fallback, change notifications. |
| `LocExtension.cs` | `{loc:Loc key}` markup extension that updates live when the language changes. |

## Models

Data only.

| Folder | Contents |
| --- | --- |
| `Hardware/` | `HardwareProfile` and its parts: `CpuInfo`, `GpuInfo`, `MemoryInfo`, `StorageInfo`, `OsInfo`, plus `DeviceKind`, `GpuVendor`, `StorageKind`. |
| `Profiles/` | `SystemProfile`: detected usage profile with localization keys. |
| `Settings/` | `AppSettings`: language, restore point, tray, Game Boost options and custom games. |
| `Backup/` | `TweakBackup` and `OperationSnapshot`: original state saved before a change. |
| `Boost/` | `BoostOptions`, `BoostState`, `GameProcess`, `PowerSettingTarget`, `BoostJournal`, `BoostJournalEntry`, `VibranceJournalEntry`, `TrafficJournal`, `MemoryLists`. |
| `Display/` | `DisplayVendor`, `VibranceTarget` (raw driver value and percent mapping). |
| `Network/` | `ConnectionKind`, `PingStats`, `PingReport`, `RelayRegion`, `RegionPing`, `HopZone`, `RouteHop`, `RouteVerdict`, `RouteReport`. |
| `WindowsUpdate/` | `UpdateKind`, `WindowsUpdateItem` (keeps the COM update for install), `InstallOutcome`, `UpdateFailure`. |
| `Updates/` | `UpdateManifest` (schema, issue time, app release, patches), `AppRelease` (version, URL, SHA-256, size, notes), `UpdateCheckState`. |
| `Welcome/` | `WelcomeStep` and `FirstRunPlan`: the welcome wizard steps and the choices it hands to the main window. |
| `Tweaks/` | `TweakDefinition` (with optional per language `Translations` of `TweakText`), `TweakRequirements`, `TweakCategory`, `RiskLevel`, `Availability`, `TweakResult`, `CategoryDescriptor(s)`. |
| `Tweaks/Operations/` | Polymorphic operations: `RegistryOperation`, `RegistryFlagOperation`, `ServiceOperation`, `ScheduledTaskOperation`, `PowerPlanOperation`, `PowerSettingOperation`, `AppxOperation`, `ScriptOperation` (PowerShell check, capture, apply and restore with saved state), with their enums. |

## Services

Logic with no UI dependencies.

| Folder | Contents |
| --- | --- |
| `AppServices.cs` | Composition root that wires every service. |
| `Hardware/` | `HardwareScanner` composes `CpuDetector`, `GpuDetector`, `MemoryDetector`, `StorageDetector`, `DeviceKindDetector`, `OsDetector`. `GpuClassifier` decides vendor and discrete or integrated. `WmiClient` wraps WMI queries. |
| `Tweaks/` | `TweakCatalog` loads definitions. `TweakEngine` applies, checks and reverts with snapshots and rollback. `BackupStore` persists snapshots. `RequirementEvaluator` decides availability for the detected hardware. |
| `Tweaks/Executors/` | One executor per operation kind plus `OperationExecutorRegistry`. Registry helpers: `RegistryAccess`, `RegistryValueConverter`, `RegistrySnapshotCodec`, `RegistryFlagString`. |
| `Boost/` | `GameBoostService` ticks every two seconds. `IGameDetector` and `GameDetector` find games, `GameLocations` holds library paths and name rules. `TimerBooster` holds the 0.5 ms timer, `ProcessBooster` raises priority and disables power throttling, `PowerBooster` applies power settings with a journal in `BoostJournalStore`. `BoostPowerSettings` lists the targets. `TimerPolicy` checks the system wide timer requirement. `WifiScanBooster` pauses Wi-Fi background scanning with `WifiJournalStore`. `VibranceBooster` raises digital vibrance while CS2 runs with `VibranceJournalStore`. `TrafficBooster` adds `slahManager-*` QoS policies that cap uploads of torrent and cloud sync apps and lowers Delivery Optimization background bandwidth, with `TrafficJournalStore`. `MemoryBooster` purges the standby list when a game starts and when free memory runs out. |
| `Display/` | `VibranceController` reads and writes vibrance on every NVIDIA and AMD screen. |
| `Network/` | `PingTester` measures router and internet latency, jitter and loss on the interface that actually carries traffic. `PingSampler` takes the samples, also per hop with a limited TTL. `ValveRelayDirectory` reads Valve's CS2 relay list and ranks regions by ping. `RouteTracer` finds the hops to a relay, measures each one and classifies it as home, provider or internet. `RouteAnalyzer` decides where loss starts. |
| `Hardware/` telemetry | `TelemetryReader` combines CPU load, memory and power from Windows, GPU readings from `NvidiaSmi` and sensors from `AcerGaming` (Acer gaming WMI: sensors, supported and current cooling mode, mode switch). |
| `Platform/` | `ElevationService`, `RestorePointService`, `RestorePointGuard`, `ActivationService` (status only), `ProfileDetector`, `PowerProfile` (power API wrapper), `StartupService` (logon task), `ShellService`, `DialogService`, `AppLifetime` (restart request after an update), `AccountService` (renames the preset slahOS `Player` account and sets its password, only when running as that account). |
| `WindowsUpdate/` | `WindowsUpdateClient`: searches and installs drivers and Windows updates through the Windows Update Agent COM API, classifies failures (service off, offline, not elevated). |
| `Updates/` | `UpdateSource` (manifest URL, allowed host, public key), `ManifestVerifier` (ECDSA P-256 signature check), `UpdateClient` (fetch, verify, refuse older manifests, cache), `AppUpdater` (download with size and SHA-256 check, swap the running exe, clean up the old one), `UntrustedUpdateException`. |
| `Settings/` | `SettingsStore` reads and writes `settings.json`. `SettingsService` exposes settings, cleans the custom game list and applies the language. |

## ViewModels

| Path | Purpose |
| --- | --- |
| `Items/ChoiceOption.cs` | One option of a segmented choice, used for vibrance levels. |
| `Base/` | `ObservableObject`, `LocalizedObject` (refreshes on language change), `RelayCommand`, `AsyncRelayCommand`, `ParameterizedCommand`. |
| `MainViewModel.cs` | Shell: scans hardware, builds pages, owns navigation and loading state, runs the first run plan. |
| `Pages/PageViewModel.cs` | Base for navigation pages with localized title and badge. |
| `Pages/DashboardViewModel.cs` | Overview: detected profile, hardware and Windows details, apply recommended, restore point. |
| `Pages/RouteCheckViewModel.cs` | Route check on the Game Boost page: nearest CS2 regions, hops and a verdict. |
| `Items/RegionRowViewModel.cs`, `HopRowViewModel.cs` | Rows of the route check. |
| `Pages/GameBoostViewModel.cs` | Game Boost: live status, options, CS2 vibrance, ping test, custom games, one click input lag and ping fix. |
| `Pages/TweakPageViewModel.cs` | One tweak category with an applied counter. |
| `Pages/HardwareViewModel.cs` | Hardware page: live CPU, GPU, memory and power readings every two seconds while visible, Acer cooling mode switch. |
| `Pages/DriversViewModel.cs` | Drivers page: Windows Update drivers for this PC, graphics driver link, Windows updates. Also installs drivers on first run. |
| `Pages/UpdateListViewModel.cs` | One searchable and installable list (drivers or Windows updates). |
| `Items/UpdateRowViewModel.cs` | One update with a selection switch. |
| `Pages/UpdatesViewModel.cs` | Updates: app version check and install, signed patches shown as tweak rows. |
| `Pages/SettingsViewModel.cs` | Language, restore point, tray, start with Windows, revert everything this app changed, open logs. |
| `Items/TweakItemViewModel.cs` | One tweak row: state, busy and error handling, toggle command. |
| `Items/SpecRowViewModel.cs`, `SpecGroupViewModel.cs`, `SpecTone.cs` | Rows and groups of the overview details table. |
| `Items/StepMarker.cs` | One progress bar segment of the welcome wizard. |
| `Welcome/WelcomeViewModel.cs` | First run wizard: language, account (slahOS only), setup choices. |
| `Builders/SpecGroupBuilder.cs` | Builds the overview details from the hardware profile. |

## Views

| Path | Purpose |
| --- | --- |
| `MainWindow.xaml(.cs)` | Custom title bar, sidebar navigation, administrator notice, page host. |
| `Pages/DashboardPage.xaml` | Overview page. |
| `Pages/GameBoostPage.xaml` | Game Boost page. |
| `Pages/TweakPage.xaml` | Generic tweak list page used by every category. |
| `Pages/HardwarePage.xaml` | Hardware page. |
| `Pages/DriversPage.xaml` | Drivers page. |
| `Templates/UpdateListTemplate.xaml` | Layout of one update list. |
| `Pages/UpdatesPage.xaml` | Updates page. |
| `Pages/SettingsPage.xaml` | Settings page. |
| `Templates/TweakRowTemplate.xaml` | Tweak row shared by category pages and the patch list. |
| `Tray/TrayIcon.cs` | Notification area icon on plain Win32: message window, click handling, native menu. |
| `Tray/TrayController.cs` | Hides the window to the tray on close, restores it, supports silent start. |
| `Welcome/WelcomeWindow.xaml(.cs)` | First run wizard shown with `--first-run` before the main window. Closing it skips the setup. |

## Themes

| File | Purpose |
| --- | --- |
| `Converters.xaml` | Shared value converters. Merged first. |
| `Colors.xaml` | Every color token. The only place colors are defined. |
| `Typography.xaml` | Font families and text styles. |
| `Buttons.xaml` | Primary and ghost buttons. |
| `Switch.xaml` | Animated on off switch. |
| `Segmented.xaml` | Segmented choice control used for language. |
| `TextBox.xaml` | Flat text box and password box. |
| `Navigation.xaml` | Sidebar list and items. |
| `ScrollBars.xaml` | Thin dark scroll bar. |
| `WindowControls.xaml` | Minimize, maximize and close buttons. |

## Runtime data

Stored per user under `%LOCALAPPDATA%\slahManager`, or under the folder named by `SLAHMANAGER_DATA`.

| Path | Purpose |
| --- | --- |
| `settings.json` | Saved language and options. |
| `backups/<tweak id>.json` | Original state captured before a tweak was applied. Removed after a revert. |
| `boost-journal.json` | Original power values while a Game Boost session is active. Removed when it ends. |
| `wifi-journal.json` | Wi-Fi interfaces whose scanning is paused. Removed when the game closes. |
| `traffic-journal.json` | Delivery Optimization value saved while background uploads are limited. Removed when the game closes. |
| `vibrance-journal.json` | Original screen vibrance while CS2 runs. Removed when the game closes. |
| `logs/app.log` | Record of changes and errors. |
| `updates/` | Last verified manifest and signature, and a downloaded exe until it is installed. |

## Data flow

1. `App` takes the instance lock, builds `AppServices`, applies the saved language and starts `GameBoostService`.
2. `MainViewModel` scans hardware, evaluates each tweak's requirements and builds one item per tweak.
3. Each item asks `TweakEngine` whether it is applied by reading the real system state.
4. Toggling an item runs `TweakEngine`: capture snapshots, save backup, apply operations, roll back on failure.
5. `GameBoostService` scans for games. When one appears it holds the timer, raises priority and applies the power
   profile, and when it closes it releases everything and deletes the journal.

## windows (slahOS)

Scripts that build a debloated Windows 11 image from the official ISO and a multiboot Ventoy USB. Run from an elevated PowerShell. Working files go to `D:\slahOS`.

| Path | Purpose |
| --- | --- |
| `ANALYSIS.md` | Options compared, decisions, measurement plan. |
| `README.md` | Run order. |
| `Get-Iso.ps1` | Downloads the official Windows 11 Pro ISO through Fido. |
| `Export-Drivers.ps1` | Exports this PC's third-party drivers, skipping VPN adapters. |
| `Build-SlahOS.ps1` | Builds `slahOS-Gaming.iso` or `slahOS-Core.iso`: removes apps, telemetry tasks, legacy components, applies offline registry settings, adds drivers and the Rust slahManager build, writes the answer file, packs the ISO with Microsoft's oscdimg. |
| `New-TestVm.ps1` | Creates a Hyper-V generation 2 VM with TPM and Secure Boot to test an ISO. |
| `New-SlahUsb.ps1` | Installs Ventoy on a USB drive and copies the ISOs with menu names. |
| `Read-AcerFirmware.ps1` | Read-only dump of the Acer BIOS configuration and NitroSense WMI interfaces, for building the BIOS tab. |
| `lists/apps-*.txt` | Provisioned app name prefixes removed per variant. |
| `lists/registry-*.txt` | Offline registry values as `HIVE|path|name|type|data`. |
| `lists/registry-ram.txt` | Memory saving profile applied to both variants: prefetch off, background services disabled, web search off. Skipped with `-NoRamProfile`. |
| `lists/install-apps.txt` | Applications installed silently at first logon, as `name|download url|required signer|installer arguments`. The build downloads each installer, checks its Authenticode signer and puts it in `C:\slahOS\apps` with a generated `Install-Apps.cmd`. |
| `lists/registry-firefox.txt` | Firefox policies (no telemetry, studies, Pocket, onboarding or default browser prompts). |
| `lists/registry-vbs.txt` | Turns off virtualization based security and memory integrity. Applied with the RAM profile unless `-KeepVbs`. |
| `Measure-Ram.ps1` | Copied to `C:\slahOS` in the image. Waits, then writes a memory report (used memory, caches, kernel pools, VBS state, top processes, service hosts, startup entries). |
| `lists/tasks-common.txt` | Telemetry scheduled tasks deleted from the image. |
| `lists/capabilities-common.txt` | Name prefixes of legacy Windows capabilities removed when installed (IE mode, WMP legacy, Math Recognizer, PowerShell ISE, WordPad, Steps Recorder, Fax and Scan). |
| `lists/features-common.txt` | Optional features disabled with their payload removed (Recall, PowerShell 2.0, Work Folders). |
| `unattend/slahos.xml` | Answer file: Russian setup, generic Pro install key, all Windows setup screens skipped, local `Player` account with one auto sign-in, updates paused for 7 days, slahManager welcome on first sign-in. |

## updates

Signed updates served from `https://slahmanager.pp.ua/updates/`.

| Path | Purpose |
| --- | --- |
| `updates/New-SigningKey.ps1` | Creates the ECDSA P-256 signing key once, outside the repository, and prints the public key for `UpdateSource`. |
| `updates/patches/*.json` | Patches: tweak definitions with ids starting with `patch.`, category `updates` and optional translations. |
| `tools/UpdatePublisher/` | Console tool: builds the manifest from the release exe and the patches, signs it, uploads the exe, manifest and signature over SSH to the server in `SLAHMANAGER_SERVER` (kept out of the repository). `dotnet run --project tools/UpdatePublisher -- --ssh-key <key> --notes-ru "..." --notes-en "..."`. |

## site

Static website served by nginx at `https://slahmanager.pp.ua` from `/var/www/slahmanager`.

| Path | Purpose |
| --- | --- |
| `index.html` | Russian page. |
| `en/index.html` | English page. |
| `assets/style.css` | All styles. Same palette as the app. |
| `assets/site.js` | Reads `/updates/manifest.json` to show the current version and size and to point download buttons at the latest exe. Falls back to GitHub releases. |
| `assets/*.png` | Real app screenshots (no machine name, no administrator notice) and the link preview image. |
| `Publish-Site.ps1` | Uploads the site over SSH to the server in `SLAHMANAGER_SERVER` and swaps it in place without touching `/updates`. |

## data

| Path | Purpose |
| --- | --- |
| `Tweaks/*.json` | Tweak definitions per category. |
| `Presets/presets.json` | Presets on the overview: tweak ids, boost options, Acer cooling mode, texts in both languages. |
| `Strings/en.json`, `ru.json` | Strings of both versions. |
| `Strings/app.en.json`, `app.ru.json` | Strings used only by the Rust version. |

## rust

| Path | Purpose |
| --- | --- |
| `Cargo.toml` | Workspace with shared dependency versions and the release profile. |
| `crates/slah-core/` | `paths`, `settings` (same `settings.json` as the C# version), `localization` (`Language`, `Localizer` over the shared string tables), `hardware` (profile types), `telemetry`, `tweaks` (`Catalog`, `TweakDefinition`, `Category`, `Risk`, `LocalizedText`, `Requirements` with `Availability`, typed `operations`), `backup` (`Snapshot`, `TweakBackup`, `BackupStore`), `updates` (manifest and release models, ECDSA signature check, `UpdateClient` fetch, downgrade refusal, verified download, exe swap), `boost` models, `log`, `clock`, `winupdate` models, `thermal` (laptop cooling modes), `network` (ping and route models, route verdict, Valve relay list), `presets` (`Preset`, `BoostPreset`), `welcome` (`FirstRunPlan`, account name validation). |
| `crates/slah-windows/` | `network` (ICMP echo through the Windows API, ping sampler, gateway and connection detection, region ranking, route tracer), `acer` (Acer gaming WMI: sensors, supported and current cooling mode, mode switch; administrator only), `instance` (single instance mutex and show signal, same names as the C# version, plus a quit signal used by setup), `startup` (logon scheduled task with `--tray`), `local_time`, `winupdate` (Windows Update Agent through COM on its own thread: search and install drivers and updates), `tweaks` (`TweakEngine` with capture, backup, apply, rollback and revert in the same backup format as the C# version, `RestorePoint`, `executors` for registry, registry flags, services, scheduled tasks, power plans, power settings through powrprof, apps and scripts), `powershell` (encoded runs, quoting), `elevation`, `system_language`, `process` (hidden console runs), `hardware` (WMI scan with one file per WMI row and vendor and storage classification), `telemetry` (`TelemetryReader`: CPU load, memory, power, `nvidia_smi`), `window_theme` (dark title bar), `installer` (copy to Program Files, Start menu and desktop shortcuts, Windows uninstall entry, uninstall with optional revert and data removal; in debug builds `SLAHMANAGER_INSTALL_TEST` redirects everything to a test folder and `HKCU`), `account` (name and password of the preset slahOS account). |
| `crates/slah-app/src/` | `main` wires everything. `launch` picks the mode: `--install` (or an exe with `setup` in its name), `--uninstall`, `--tray`, `--first-run`. `setup/` drives the install and uninstall window. `welcome/` is the first run wizard and executes its plan. `tweak_batch` applies a list of tweaks with progress. `option_rows` updates switch lists in place. `context` holds settings, strings and presets. `shared` holds the catalog, engine, restore point and live tweak states for worker threads. `tweak_checks` evaluates requirements and checks states on four workers. `overview`, `presets`, `optimization`, `system`, `telemetry` fill the UI and handle its callbacks. `frame` darkens the window frame and brings it to front. `tray` handles the Slint tray icon, restore and close to tray. `settings_page` fills the settings tab (language, restore point, tray, startup, revert all, logs). `refresh` redraws everything after a language change. `drivers_page` fills the drivers tab (searchable and installable lists, graphics driver link). `network_page` runs the ping and route checks on the boost page. `thermal_page` switches Acer cooling modes, also from presets. `updates_page` checks for updates, shows signed patches and installs a new version with a restart. `strings` pushes texts into the UI. |
| `crates/slah-app/ui/` | `app.slint` window, `theme.slint`, `strings.slint`, `models.slint`, `sidebar.slint` with the live status panel, `tray.slint` (system tray icon and menu), `settings_strings.slint`, `update_strings.slint`, `driver_strings.slint`, `thermal_strings.slint`, `network_strings.slint`, `setup/` and `welcome/` windows, `pages/` (overview with presets, boost, optimization tabs, system tabs with live hardware and settings), `widgets/` (nav item, tab bar, switch, button, preset card, tweak row, toggle row, text field, metric cell, labels), `assets/icon.png`. |

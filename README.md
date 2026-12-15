<img align="left" src="assets/app-icon.svg" width="160" height="160" alt="">

<ul type="none">
  <li>
    <summary><h1>UnfocusMute</h1></summary>
    Automatically mutes selected games and apps when they lose focus<br>
    and restores their audio when you switch back.
  </li>
</ul>

<br clear="left">

<div align="center">
  <p>
    <a href="README.md"><img src="https://img.shields.io/badge/English-2563a1?style=flat" alt="English"></a>
    <a href="docs/README_ko.md"><img src="https://img.shields.io/badge/%ED%95%9C%EA%B5%AD%EC%96%B4-485665?style=flat" alt="한국어"></a>
    <a href="docs/README_ja.md"><img src="https://img.shields.io/badge/%E6%97%A5%E6%9C%AC%E8%AA%9E-485665?style=flat" alt="日本語"></a>
    <a href="docs/README_zh-CN.md"><img src="https://img.shields.io/badge/%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-485665?style=flat" alt="简体中文"></a>
    <a href="docs/README_es.md"><img src="https://img.shields.io/badge/Espa%C3%B1ol-485665?style=flat" alt="Español"></a>
    <a href="docs/README_fr.md"><img src="https://img.shields.io/badge/Fran%C3%A7ais-485665?style=flat" alt="Français"></a>
    <a href="docs/README_pt.md"><img src="https://img.shields.io/badge/Portugu%C3%AAs-485665?style=flat" alt="Português"></a>
    <a href="docs/README_hi.md"><img src="https://img.shields.io/badge/Hindi-485665?style=flat" alt="Hindi"></a>
    <a href="docs/README_ar.md"><img src="https://img.shields.io/badge/Arabic-485665?style=flat" alt="Arabic"></a>
  </p>
  <p>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="Download UnfocusMute-windows-x64.zip"><img src="https://img.shields.io/github/downloads/ilsd7/UnfocusMute/UnfocusMute-windows-x64.zip?style=flat&amp;color=238636&amp;label=Downloads&amp;displayAssetName=false" alt="Download the latest ZIP for Windows x64"></a>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest"><img src="https://img.shields.io/github/v/release/ilsd7/UnfocusMute?style=flat&amp;label=Release&amp;color=0078D4" alt="Latest release"></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/License-Apache--2.0-7851a9?style=flat" alt="Apache-2.0 license"></a>
  </p>

  <br>
  <p><sub>Fully local &nbsp;·&nbsp; Privacy-first &nbsp;·&nbsp; No installation required</sub></p>
  <p>
    <img src="docs/images/screenshot_en.png" width="800" alt="UnfocusMute main window">
  </p>
</div>

---

<br>

## What is this?

UnfocusMute is a lightweight Windows tray app that automatically mutes selected games and apps when they go into the background, then unmutes them when they return to the foreground.

When you use `Alt`+`Tab` to leave a game that has no background mute option, UnfocusMute keeps it quiet until you switch back. You can also use it with any other app, including your browser.

UnfocusMute is a native Windows app written in Rust. The executable is about 500 KB. You can run it directly without installing the app or a separate runtime.

<br>

## Download

Supports Windows 10 (version 1703 or later) and Windows 11.

<a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="Download UnfocusMute-windows-x64.zip"><img src="docs/images/download-windows-x64.svg" alt="Download for Windows (x64)"></a>

Extract the downloaded ZIP file and move the `UnfocusMute-windows-x64` folder wherever you want to keep it.<br>
Then run the `.exe` file from that folder (for example, `UnfocusMute-v2.0.0.exe`).

> **Note:** Because code signing is costly, the Windows executable is unsigned. This means you may see a SmartScreen or “Unknown publisher” warning the first time you run it. To verify the file’s origin and integrity, see [Transparency and Release File Verification](#transparency-and-release-file-verification).

<br>

## Usage

1. Launch UnfocusMute.
2. Start the game or app you want to register and play some audio so it appears under `Audio detected`.
3. Return to UnfocusMute, choose the app from the list or enter its file name, then click `Register`.

That’s it!

> **Can't find the app?** Switch from `Audio detected` to `All apps` to see all running apps.<br>
> If you don’t know the app’s file name, [here’s how to find it](#find-the-apps-file-name).

### Find the app’s file name

1. Start the game or app you want to register, then open Windows Task Manager.
2. Under `Processes`, sort by `CPU` usage from highest to lowest, then right-click the app and choose `Properties`.
3. In the properties window, note the file name with its extension, such as `game.exe`.

### Tips

- When you see a suggested file name in the search box, press `Tab` or `Enter` to autocomplete it.
- In the list of registered apps, use the right-click menu to pause or resume monitoring for just the selected apps.
- Use `Tab`, the arrow keys (`←` `↑` `↓` `→`), and `Enter` to navigate UnfocusMute without a mouse.
- Drag registered apps to reorder them. Use `Ctrl+↑` or `Ctrl+↓` to move the selected app one place at a time.
- Hold `Ctrl` and click to select individual apps, or hold `Shift` and click to select a range.
- In the list of registered apps, double-click an app to add a note, or right-click it and choose `Edit note`.
- If you mute an app manually, UnfocusMute leaves it muted. This also lets you listen to just one of an app’s audio sessions. Pause monitoring, mute the other sessions in the Windows `Volume mixer`, then resume monitoring.

<br>

## Troubleshooting

**No sound from the app:** An app can stay muted if UnfocusMute exits unexpectedly. Open the Windows `Volume mixer` and unmute that app.

**If an error appears at the top of the main window**, click the message for an explanation and diagnostic information.

If the problem continues, [open a GitHub issue](https://github.com/ilsd7/UnfocusMute/issues/new/choose).

If you suspect a security vulnerability, do not post details in a public issue. Instead, follow the instructions in [SECURITY.md](SECURITY.md) to report it privately.

<br>

## Good to know

**Anti-cheat compatibility:** UnfocusMute checks the foreground window through Windows and controls audio through Core Audio. Because it operates outside the game, we expect it to work with most anti-cheat systems, but we can’t guarantee compatibility with every game.

**PID registration:** When you register an app, all processes with the same file name are included by default. To mute just one of them, turn on `PID` and select that process from the list. If the PID changes when you restart the app, you’ll need to register the new PID.

On Windows, an audio session and the foreground window can have different PIDs, so the PID alone doesn’t always tell you which window the sound comes from. If you switch to a window belonging to another process with the same file name, UnfocusMute treats that as returning to the registered app and restores its sound. This means you can’t keep one instance muted while using another window from that executable. While working in a different app, you can still mute just the registered PID and hear the other instances.

<br>

## Settings File

To inspect or back up the settings file directly, click `Open settings folder` in `Settings`. File Explorer opens the `%APPDATA%\UnfocusMute` folder where settings are stored.

You can also edit `config.json` directly. When UnfocusMute automatically recovers a damaged settings file, it backs up the original as `config.invalid-<timestamp>.json` and creates a new file using the current settings or the defaults.

<br>

## Security and Privacy

UnfocusMute runs entirely locally. It works normally without an internet connection and does not require administrator rights. It also does not make automatic network requests, send telemetry, send crash reports, perform remote logging, or collect data.

Audio session detection and mute control use only Windows Core Audio APIs. UnfocusMute does not inject code into target apps, read their memory, or intercept input sent to them.

<details>
<summary><strong>What It Stores</strong></summary>

UnfocusMute stores only the settings it needs to operate in `%APPDATA%\UnfocusMute\config.json`.

- Registered process names and their display order in the list
- PIDs you registered directly
- Whether UnfocusMute muted each registered app
- Notes you write
- Selected language and settings
- Window position and size

If you enable auto-start at Windows sign-in, the current executable path is also stored in the `UnfocusMute` value under `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`.

UnfocusMute stores only the information listed above and never sends it off your device.

</details>

<details>
<summary><strong>Remove UnfocusMute Completely</strong></summary>

1. If you enabled `Auto-start at Windows sign-in`, turn it off in `Settings` first.
2. Right-click the tray icon and choose `Quit` to close UnfocusMute.
3. Delete the `UnfocusMute-windows-x64` folder and `%APPDATA%\UnfocusMute`.

If you deleted the executable before disabling auto-start, delete the `UnfocusMute` value under `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`.

</details>

<br>

## Transparency and Release File Verification

UnfocusMute is designed to be safe to use in typical environments, so most users do not need to perform the verification steps below.

However, if you’d rather not rely on the developer’s word alone, or if software supply chain security is important to you, you can use the steps below to verify the origin and integrity of the files you download.

### Why Separate Verification Matters

Even if you review the repository's source code and determine that it is safe, you cannot assume that files published in a GitHub release were actually built from that source. If a developer account is compromised or release permissions are abused, files unrelated to the published source code could be distributed.

Comparing SHA-256 hashes can confirm that a downloaded file matches the published checksum, but it does not prove which source code and build environment produced the file.

To address these supply chain risks transparently, UnfocusMute publishes a method for verifying that a file in a GitHub release is an official build artifact generated by GitHub Actions from the commit referenced by that release tag.

<details>
<summary><strong>Show the release file verification steps</strong></summary>

### Verify the build’s origin

Use `UnfocusMute-windows-x64.zip` as downloaded from the release page. [Install GitHub CLI](https://cli.github.com/) and open PowerShell in the folder where you saved the file. If prompted to sign in, run `gh auth login`.

Replace `vX.Y.Z` with the tag shown on the release page, then run the commands below. GitHub CLI retrieves the signed build record for the archive (SLSA provenance attestation) from GitHub.

```powershell
$version = "vX.Y.Z"
$sourceRef = "refs/tags/$version"
$workflow = "ilsd7/UnfocusMute/.github/workflows/release.yml"

gh attestation verify .\UnfocusMute-windows-x64.zip `
  -R ilsd7/UnfocusMute `
  --source-ref $sourceRef `
  --signer-workflow $workflow `
  --deny-self-hosted-runners
```

GitHub CLI compares the archive’s SHA-256 hash with the recorded value and verifies that the release workflow for the selected tag signed the attestation on a GitHub-hosted runner. Successful verification confirms that you have the official package that GitHub Actions built from the public source for that version. If you trust that source and its build process, you can use the package with confidence.

### Compare the checksum (optional)

Download `UnfocusMute-windows-x64.zip.sha256` from the same release page and save it alongside the ZIP file. The commands below compare the archive’s SHA-256 hash with the value in the checksum file.

```powershell
$expectedHash = ((Get-Content .\UnfocusMute-windows-x64.zip.sha256 -TotalCount 1) -split '\s+')[0]
$actualHash = (Get-FileHash .\UnfocusMute-windows-x64.zip -Algorithm SHA256).Hash

if ($actualHash -ne $expectedHash) {
  throw "SHA-256 verification failed."
}

"SHA-256 verified: $actualHash"
```

</details>

<br>

## Build From Source

The recommended release target is `x86_64-pc-windows-msvc`. Run the commands below in PowerShell 7 from the repository root.

Required tools:

- Rust (the version pinned in [`rust-toolchain.toml`](rust-toolchain.toml))
- Microsoft C++ Build Tools (MSVC for x64/x86)
- Windows 10 SDK (version 1703 or later) or Windows 11 SDK

<details>
<summary>Show build and packaging commands</summary>

If you use rustup and the x64 MSVC target is missing, run `rustup target add x86_64-pc-windows-msvc`.

**Build just the executable**

```powershell
cargo build --release --target x86_64-pc-windows-msvc --locked
```

Executable:

```text
target\x86_64-pc-windows-msvc\release\unfocusmute.exe
```

**Create the distribution ZIP**

The script builds the executable and creates the ZIP in one step. Run `rustup component add rust-src` first for a smaller x64 executable. This lets the script use experimental build options to optimize the Rust standard library as well.

```powershell
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts\package-windows.ps1
```

The script creates `dist\UnfocusMute-windows-x64.zip` and its SHA-256 checksum file, `dist\UnfocusMute-windows-x64.zip.sha256`. The ZIP contains `UnfocusMute-v<version>.exe`, `LICENSE`, and `THIRD_PARTY_NOTICES.md`.

**Update third-party license notices**

You need `cargo-about` only if you want to regenerate `THIRD_PARTY_NOTICES.md`.

```powershell
cargo about generate about.hbs -c about.toml --locked --offline -o THIRD_PARTY_NOTICES.md
```

</details>

<br>

## License

Apache License 2.0. See [LICENSE](LICENSE) for details.

See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for third-party Rust crate license notices.

<div align="center">
  <img src="docs/images/app-icon.png" width="128" height="128" alt="">
  <h1>UnfocusMute</h1>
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
    <br><br>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="Download UnfocusMute-windows-x64.zip"><img src="https://img.shields.io/github/downloads/ilsd7/UnfocusMute/UnfocusMute-windows-x64.zip?style=flat&amp;color=238636&amp;label=Downloads&amp;displayAssetName=false" alt="Download the latest ZIP for Windows x64"></a>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest"><img src="https://img.shields.io/github/v/release/ilsd7/UnfocusMute?style=flat&amp;label=Release&amp;color=0078D4" alt="Latest release"></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/License-Apache--2.0-7851a9?style=flat" alt="Apache-2.0 license"></a>
  </p>

  <br>
  <p>Automatically mutes selected games and apps when they lose focus and restores their audio when you switch back.</p>

  <br>
  <p><sub>Fully local &nbsp;·&nbsp; Privacy-first &nbsp;·&nbsp; No installation required</sub></p>
  <p>
    <img src="docs/images/screenshot_en.png" width="700" alt="UnfocusMute main window">
  </p>
</div>

---

<br>

### What is this?

UnfocusMute is a lightweight Windows tray app that automatically mutes selected games and apps when they go into the background, then unmutes them when they return to the foreground.

It’s especially handy when you `Alt`+`Tab` out of a game that has no background mute option. You can use it with browsers and other apps, too.

UnfocusMute is a native Windows app written in Rust. The executable is about 500 KB and runs without installation or a separate runtime.

<br>

## Download

Supports Windows 10 (version 1703 or later) and Windows 11.

<a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="Download UnfocusMute-windows-x64.zip"><img src="docs/images/download-windows-x64.svg" alt="Download for Windows (x64)"></a>

Extract the downloaded ZIP file and move the `UnfocusMute-windows-x64` folder wherever you want to keep it.<br>
Then run the `.exe` file from that folder (for example, `UnfocusMute-v2.0.1.exe`).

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
- Use `Tab`, the arrow keys (`←` `↑` `↓` `→`), `Enter`, and `Esc` to navigate UnfocusMute without a mouse.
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

**Anti-cheat compatibility:** UnfocusMute uses the Windows API to identify the foreground window and Core Audio to mute and unmute apps. It runs outside the game process, so it should work with most anti-cheat systems, but there’s no guarantee it will work with every game.

<details>
<summary><strong>PID registration</strong></summary>

When you register an app, all processes with the same file name are included by default. To mute just one of them, turn on `PID` and select that process from the list. If the PID changes when you restart the app, you’ll need to register the new PID.

On Windows, an audio session and the foreground window can have different PIDs, so the PID alone doesn’t always tell you which window the sound comes from. If you switch to a window belonging to another process with the same file name, UnfocusMute assumes you’ve returned to the registered app and restores its sound.

This means you can’t keep a single process muted while using another window opened from the same executable. If you switch to a different app, you can mute just the process you registered by PID and still hear the others.

</details>

<br>

## Settings File

To inspect or back up the settings file directly, click `Open settings folder` in `Settings`. File Explorer opens the `%APPDATA%\UnfocusMute` folder where settings are stored.

You can also edit `config.json` directly. When UnfocusMute automatically recovers a damaged settings file, it backs up the original as `config.invalid-<timestamp>.json` and creates a new file using the current settings or the defaults.

<br>

## Security and Privacy

UnfocusMute runs entirely on your PC. It works normally without an internet connection and doesn’t require administrator rights. It doesn’t make automatic network requests, send telemetry or crash reports, log anything remotely, or collect data.

Audio session detection and mute control use only Windows Core Audio APIs. UnfocusMute does not inject code into target apps, read their memory, or intercept input sent to them.

<details>
<summary><strong>What It Stores</strong></summary>

UnfocusMute stores only the settings it needs to operate in `%APPDATA%\UnfocusMute\config.json`.

- File names of registered processes and their order in the list
- PIDs you registered directly
- Whether monitoring is enabled for each registered app
- Whether UnfocusMute muted each registered app
- Notes you write
- Language, theme, startup preferences, and other app settings
- Window position and size

If you enable `Auto-start at Windows sign-in`, the `UnfocusMute` value under `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run` stores the path to the executable. If you also enable `Start in the system tray`, the startup command includes `--minimized`.

UnfocusMute stores only the information listed above and never sends it off your device.

</details>

<details>
<summary><strong>Remove UnfocusMute Completely</strong></summary>

1. If you enabled `Auto-start at Windows sign-in`, turn it off in `Settings` first.
2. Right-click the tray icon and choose `Quit`.
3. Delete the `UnfocusMute-windows-x64` folder and `%APPDATA%\UnfocusMute`.

If you deleted the executable before disabling auto-start, delete the `UnfocusMute` value under `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`.

</details>

<br>

## Transparency and Release File Verification

I value transparency and privacy, so I’ve put together these instructions to help anyone verify the origin and integrity of the files I release.

Verification is optional, but understanding why it matters can help you decide what to check when you download other open-source software.

### Why verify release files?

You can’t assume the files attached to a GitHub release are safe just because the public source code is. An attacker could take over a developer’s account and upload a malicious file. A developer could also deliberately add malicious code to the release files while leaving it out of the public source.

You can compare SHA-256 hashes to check whether the file you downloaded matches the published file. The [Immutable](https://docs.github.com/en/code-security/concepts/supply-chain-security/immutable-releases) label tells you the file hasn’t been replaced since publication. Neither tells you whether the original file was built from the public source code.

UnfocusMute provides a **build provenance attestation** so you can trace how the release files were produced. This signed record includes the file’s hash and identifies the GitHub Actions workflow and the commit associated with its run.

Even if `github-actions` is listed as the release author and the attestation is valid, you should still review the workflow to see what code it actually builds and which files it publishes. That’s because a workflow can download a file built elsewhere, generate a signed attestation for it, and publish the file unchanged.

For UnfocusMute, the [build workflow](.github/workflows/ci.yml) runs the [build and packaging script](scripts/package-windows.ps1) on Windows to create the ZIP archive from the public source code. The [release workflow](.github/workflows/release.yml) then signs a build provenance attestation for that archive.

<details>
<summary><strong>Verify build provenance with GitHub CLI</strong></summary>

The PowerShell script below checks which commit the release tag currently points to on GitHub, then verifies the SLSA build provenance attestation for the ZIP archive.

[Install GitHub CLI](https://cli.github.com/) and open PowerShell in the folder where you saved the ZIP archive. If you need to sign in, run `gh auth login`.

Run the entire script. When prompted, enter the tag shown on the release page.

```powershell
try {
    & {
        $ErrorActionPreference = "Stop"

        $files = @(Get-ChildItem -Path '*UnfocusMute*.zip' -File -Force | Sort-Object Name)
        if ($files.Count -eq 0) {
            throw "No ZIP file with UnfocusMute in its name was found in this folder."
        }

        $number = 1
        if ($files.Count -gt 1) {
            for ($i = 0; $i -lt $files.Count; $i++) {
                Write-Host "$($i + 1). $($files[$i].Name)"
            }
            $choice = Read-Host "Enter the number of the ZIP file to verify"
            if (-not [int]::TryParse($choice, [ref]$number) -or
                $number -lt 1 -or $number -gt $files.Count) {
                throw "Choose a number from the list."
            }
        }
        $zip = $files[$number - 1]

        $version = (Read-Host "Enter the release tag (e.g. v2.0.1)").Trim()
        Write-Host
        if (-not $version) { throw "A release tag is required." }

        # The leading v is optional.
        if ($version -match '^[0-9]') { $version = "v$version" }

        $repo = "ilsd7/UnfocusMute"
        $tagRef = "refs/tags/$version"
        $workflow = "$repo/.github/workflows/release.yml"

        $commitSha = gh api "repos/$repo/commits/$tagRef" --jq '.sha'  # Commit SHA only
        if ($LASTEXITCODE -ne 0 -or
            $commitSha -isnot [string] -or
            $commitSha -notmatch '^[0-9a-f]{40}$') {
            throw "Could not resolve the release tag to a commit SHA."
        }

        $verifyArgs = @(
            '-R', $repo                           # Limit verification to this repository
            '--source-ref', $tagRef               # Match the release tag
            '--source-digest', $commitSha         # Match the commit SHA from GitHub
            '--signer-workflow', $workflow        # Require this workflow to sign the attestation
            '--deny-self-hosted-runners'          # Reject attestations from self-hosted runners
        )

        # gh sends progress to stderr, so check the exit code for success.
        $details = & {
            $ErrorActionPreference = "Continue"
            gh attestation verify $zip.FullName @verifyArgs 2>&1
        }
        if ($LASTEXITCODE -ne 0) {
            throw "Could not verify the build provenance. $details"
        }

        "Build provenance verified: $($zip.Name) ($version)"
        "Verified commit SHA: $commitSha"
        "https://github.com/$repo/commit/$commitSha"
    }
} catch { Write-Error -Message $_.Exception.Message }
```

On success, the script prints the verified commit SHA and a link to the changes on GitHub. Select `Browse files` on the commit page to review the full source code, both workflows, and the build script as they were at that commit.

If you trust that source and its build process, you can use the package with confidence.

</details>

<details>
<summary><strong>Compare checksums without GitHub CLI</strong></summary>

Verifying the build provenance also checks the ZIP archive’s hash. If verification succeeded, you can skip this comparison.

To check file integrity without GitHub CLI, download the ZIP archive and `UnfocusMute-windows-x64.zip.sha256` from the same release. Save both files in one folder, open PowerShell there, and run the entire script below.

```powershell
try {
    & {
        $ErrorActionPreference = "Stop"

        function Select-ReleaseFile($extension) {
            $files = @(Get-ChildItem -Path "*UnfocusMute*.$extension" -File -Force | Sort-Object Name)
            if ($files.Count -eq 0) {
                throw "No .$extension file with UnfocusMute in its name was found in this folder."
            }
            if ($files.Count -eq 1) { return $files[0] }

            for ($i = 0; $i -lt $files.Count; $i++) {
                Write-Host "$($i + 1). $($files[$i].Name)"
            }
            $choice = Read-Host "Enter the number of the .$extension file to use"
            $number = 0
            if (-not [int]::TryParse($choice, [ref]$number) -or
                $number -lt 1 -or $number -gt $files.Count) {
                throw "Choose a number from the list."
            }
            return $files[$number - 1]
        }

        $zip = Select-ReleaseFile "zip"
        $checksumFile = Select-ReleaseFile "sha256"

        $checksum = Get-Content -LiteralPath $checksumFile.FullName -Raw
        $actualHash = (Get-FileHash -LiteralPath $zip.FullName -Algorithm SHA256).Hash

        # Two spaces separate the hash from the original ZIP file name.
        $expected = "$actualHash  UnfocusMute-windows-x64.zip"
        if (-not $actualHash -or -not $checksum -or
            -not $checksum.TrimEnd().Equals($expected, [StringComparison]::OrdinalIgnoreCase)) {
            throw "SHA-256 verification failed."
        }

        "SHA-256 verified: $($zip.Name)"
        $actualHash
    }
} catch { Write-Error -Message $_.Exception.Message }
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

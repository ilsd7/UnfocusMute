<div align="center">
  <img src="images/app-icon.png" width="128" height="128" alt="">
  <h1>UnfocusMute</h1>
  <p>
    <a href="../README.md"><img src="https://img.shields.io/badge/English-485665?style=flat" alt="English"></a>
    <a href="README_ko.md"><img src="https://img.shields.io/badge/%ED%95%9C%EA%B5%AD%EC%96%B4-485665?style=flat" alt="한국어"></a>
    <a href="README_ja.md"><img src="https://img.shields.io/badge/%E6%97%A5%E6%9C%AC%E8%AA%9E-485665?style=flat" alt="日本語"></a>
    <a href="README_zh-CN.md"><img src="https://img.shields.io/badge/%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-2563a1?style=flat" alt="简体中文"></a>
    <a href="README_es.md"><img src="https://img.shields.io/badge/Espa%C3%B1ol-485665?style=flat" alt="Español"></a>
    <a href="README_fr.md"><img src="https://img.shields.io/badge/Fran%C3%A7ais-485665?style=flat" alt="Français"></a>
    <a href="README_pt.md"><img src="https://img.shields.io/badge/Portugu%C3%AAs-485665?style=flat" alt="Português"></a>
    <a href="README_hi.md"><img src="https://img.shields.io/badge/Hindi-485665?style=flat" alt="Hindi"></a>
    <a href="README_ar.md"><img src="https://img.shields.io/badge/Arabic-485665?style=flat" alt="Arabic"></a>
    <br><br>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="下载 UnfocusMute-windows-x64.zip"><img src="https://img.shields.io/github/downloads/ilsd7/UnfocusMute/UnfocusMute-windows-x64.zip?style=flat&amp;color=238636&amp;label=Downloads&amp;displayAssetName=false" alt="下载适用于 Windows x64 的最新 ZIP 压缩包"></a>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest"><img src="https://img.shields.io/github/v/release/ilsd7/UnfocusMute?style=flat&amp;label=Release&amp;color=0078D4" alt="最新版本"></a>
    <a href="../LICENSE"><img src="https://img.shields.io/badge/License-Apache--2.0-7851a9?style=flat" alt="Apache-2.0 许可证"></a>
  </p>

  <br>
  <p>切换到其他窗口时，所选游戏或应用会自动静音，切换回来时恢复声音。</p>

  <br>
  <p><sub>Fully local &nbsp;·&nbsp; Privacy-first &nbsp;·&nbsp; No installation required</sub></p>
  <p>
    <img src="images/screenshot_zh-CN.png" width="700" alt="UnfocusMute 主窗口">
  </p>
</div>

---

<br>

### UnfocusMute 是什么？

UnfocusMute 是一款轻量级 Windows 托盘应用，可在所选游戏或应用转入后台时自动静音，并在回到前台时恢复声音。

如果游戏不支持后台静音，用 `Alt`+`Tab` 切换到其他窗口时，这个功能就特别实用。它也适用于浏览器等其他应用。

这款原生 Windows 应用采用 Rust 编写，可执行文件大小约为 500 KB。无需安装即可直接运行，也不需要额外的运行库。

<br>

## 下载

支持 Windows 10（1703 及更高版本）和 Windows 11。

<a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="下载 UnfocusMute-windows-x64.zip"><img src="images/download-windows-x64-zh-CN.svg" alt="下载 Windows 版（x64）"></a>

解压下载的 ZIP 文件，将 `UnfocusMute-windows-x64` 文件夹移到你想存放的位置。<br>
然后运行该文件夹中的 `.exe` 文件（例如 `UnfocusMute-v2.0.1.exe`）。

> **提示：** 由于代码签名费用较高，Windows 可执行文件未签名。因此，首次运行时可能会出现 SmartScreen 或“未知发布者”警告。如需验证文件的来源和完整性，请参阅[透明度与发布文件验证](#透明度与发布文件验证)。

<br>

## 使用方法

1. 启动 UnfocusMute。
2. 打开要添加的游戏或应用，在其中播放一段音频，即可在 `使用音频的应用` 列表中看到它。
3. 返回 UnfocusMute，从列表中选择应用或输入文件名，然后点击 `添加`。

这样就设置好了！

> **列表里找不到应用？** 从 `使用音频的应用` 切换到 `所有应用`，即可查看所有正在运行的应用。<br>
> 如果不知道应用的文件名，请参阅[查找应用的文件名](#查找应用的文件名)。

### 查找应用的文件名

1. 启动要添加的游戏或应用，然后打开 Windows 任务管理器。
2. 在 `进程` 列表中按 `CPU` 使用率从高到低排序，然后右键点击目标应用，选择 `属性`。
3. 在属性窗口中查看带扩展名的文件名，例如 `game.exe`。

### 小技巧

- 搜索框中出现文件名建议时，按 `Tab` 或 `Enter` 即可自动补全。
- 在已添加的应用列表中，可以通过右键菜单暂停或恢复对所选应用的监控。
- 使用 `Tab` 键、方向键（`←` `↑` `↓` `→`）、`Enter` 键和 `Esc` 键，无需鼠标也能操作 UnfocusMute。
- 拖动已添加的应用即可调整列表顺序。按 `Ctrl+↑` 或 `Ctrl+↓` 可将选中的应用向上或向下移动一行。
- 按住 `Ctrl` 键单击可逐个选择应用。要选择连续的多个应用，先单击第一个，再按住 `Shift` 键单击最后一个。
- 在已添加的应用列表中，双击应用或从右键菜单中选择 `编辑备注`，即可添加备注。
- 如果你手动将应用静音，UnfocusMute 会保留这一设置。这样，当同一应用有多个音频会话时，你就可以只听其中一个会话的声音。先暂停监控，在 Windows 的 `音量合成器` 中将该应用的其他会话静音，然后恢复监控。

<br>

## 故障排查

**听不到应用的声音：** 如果 UnfocusMute 异常退出，应用可能会保持静音。请打开 Windows 的 `音量合成器`，为该应用解除静音。

**如果主窗口顶部出现错误消息**，点击该消息即可查看详细说明和诊断信息。

如果问题仍然存在，请[提交 GitHub Issue](https://github.com/ilsd7/UnfocusMute/issues/new/choose)。

如果怀疑存在安全漏洞，请勿在公开 Issue 中发布细节。请按 [SECURITY.md](../SECURITY.md) 中的说明私下报告。

<br>

## 使用须知

**反作弊兼容性：** UnfocusMute 通过 Windows 获取前台窗口信息，并通过 Core Audio 切换静音状态。由于它在游戏进程之外工作，预计可以与大多数反作弊系统兼容，但无法保证适用于所有游戏。

<details>
<summary><strong>按 PID 添加</strong></summary>

按默认方式添加应用时，静音规则适用于所有文件名相同的进程。如果只想让其中一个进程静音，请勾选 `PID`，再从列表中选择该进程。如果重启应用后 PID 发生变化，就需要添加新的 PID。

在 Windows 中，音频会话和前台窗口的 PID 可能不同，仅凭 PID 有时无法判断声音来自哪个窗口。即使你切换到另一个同名进程的窗口，UnfocusMute 也会认为你回到了已添加的应用，从而解除所选进程的静音。

因此，使用同一可执行文件打开的另一个窗口时，你无法让某个进程单独保持静音。切换到其他应用后，你可以只将通过 PID 添加的进程静音，其他进程的声音不受影响。

</details>

<br>

## 设置文件

如果需要直接查看或备份设置文件，请点击设置界面的 `打开设置文件夹` 按钮。文件资源管理器会打开保存设置文件的 `%APPDATA%\UnfocusMute` 文件夹。

你也可以直接编辑 `config.json`。UnfocusMute 自动修复损坏的设置文件时，会先将原文件备份为 `config.invalid-<timestamp>.json`，再根据当前设置或默认值创建新的设置文件。

<br>

## 安全与隐私

UnfocusMute 是完全在本地运行的应用。即使没有互联网连接也能正常工作，并且不需要管理员权限。它也不会发起自动网络请求、发送遥测数据、崩溃报告或远程日志，也不会收集数据。

音频会话检测和静音控制只使用 Windows Core Audio API。UnfocusMute 不会向目标应用注入代码，不会读取其内存，也不会拦截发往该应用的输入。

<details>
<summary><strong>保存的信息</strong></summary>

UnfocusMute 只会把运行所需的设置保存到 `%APPDATA%\UnfocusMute\config.json`。

- 已添加进程的文件名及其在列表中的显示顺序
- 手动添加的 PID
- 每个已添加的应用是否启用了监控
- UnfocusMute 是否已将各个已添加的应用静音
- 你添加的备注
- 语言、主题、自动启动等应用设置
- 窗口位置和大小

开启 `Windows 登录时自动启动` 后，可执行文件的路径会保存在 `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run` 下的 `UnfocusMute` 注册表值中。如果同时开启 `启动时隐藏到托盘`，启动命令中还会包含 `--minimized` 参数。

UnfocusMute 仅保存上述信息，不会将其发送到设备之外。

</details>

<details>
<summary><strong>彻底删除</strong></summary>

1. 如果开启了 `Windows 登录时自动启动`，请先在 `设置` 中将其关闭。
2. 右键点击托盘图标，选择 `退出`。
3. 删除 `UnfocusMute-windows-x64` 文件夹和 `%APPDATA%\UnfocusMute` 文件夹。

如果在关闭自动启动前就删除了可执行文件，请删除 `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run` 下的 `UnfocusMute` 值。

</details>

<br>

## 透明度与发布文件验证

我重视透明度和隐私，所以整理了这份指南，方便大家自行核实文件来源和完整性。

你可以自行决定是否验证。了解为什么要验证文件，在下载其他开源软件时也能派上用场。

### 为什么要验证发布的文件？

即使公开的源代码是安全的，也不能据此断定 GitHub 发布页面上的文件同样安全。攻击者可能盗用开发者的账号上传恶意软件，恶意开发者也可能只在发布的文件中植入恶意代码，而不改动公开的源代码。

比对 SHA-256 哈希值可以确认下载的文件是否与发布的文件一致。[Immutable](https://docs.github.com/en/code-security/concepts/supply-chain-security/immutable-releases) 标记还表明文件在发布后没有被替换。但仅凭这两点，无法判断最初发布的文件是否确实由公开的源代码构建而成。

为了方便大家了解发布文件的构建过程，UnfocusMute 提供了**构建来源证明**。这份经过签名的记录包含文件的哈希值、运行的 GitHub Actions 工作流以及该次运行对应的提交。

即使发布者显示为 `github-actions`，且来源证明有效，也要查看 GitHub Actions 工作流，确认它实际构建了哪些代码、发布了哪些文件。这是因为工作流可以下载在其他环境中构建好的文件，为其生成并签署来源证明，再将文件原样发布。

以 UnfocusMute 为例，[构建工作流](../.github/workflows/ci.yml)在 Windows 上运行[构建和打包脚本](../scripts/package-windows.ps1)，用公开的源代码生成供下载的 ZIP 压缩包。随后，[发布工作流](../.github/workflows/release.yml)为这个压缩包生成并签署构建来源证明。

<details>
<summary><strong>使用 GitHub CLI 验证构建来源</strong></summary>

下面的 PowerShell 脚本会先向 GitHub 查询发布标签当前指向的提交，再验证 ZIP 压缩包的 SLSA 构建来源证明。

安装 [GitHub CLI](https://cli.github.com/) 后，在保存文件的文件夹中打开 PowerShell。如果提示登录，请运行 `gh auth login`。

运行完整脚本，按提示输入发布页面上显示的标签。

```powershell
try {
    & {
        $ErrorActionPreference = "Stop"

        $files = @(Get-ChildItem -Path '*UnfocusMute*.zip' -File -Force | Sort-Object Name)
        if ($files.Count -eq 0) {
            throw "当前文件夹中没有找到文件名包含 UnfocusMute 的 ZIP 压缩包。"
        }

        $number = 1
        if ($files.Count -gt 1) {
            for ($i = 0; $i -lt $files.Count; $i++) {
                Write-Host "$($i + 1). $($files[$i].Name)"
            }
            $choice = Read-Host "请输入要验证的 ZIP 压缩包编号"
            if (-not [int]::TryParse($choice, [ref]$number) -or
                $number -lt 1 -or $number -gt $files.Count) {
                throw "请输入列表中的编号。"
            }
        }
        $zip = $files[$number - 1]

        $version = (Read-Host "请输入发布标签（例如 v2.0.1）").Trim()
        Write-Host
        if (-not $version) { throw "发布标签不能为空。" }

        # 版本号开头的 v 可以省略
        if ($version -match '^[0-9]') { $version = "v$version" }

        $repo = "ilsd7/UnfocusMute"
        $tagRef = "refs/tags/$version"
        $workflow = "$repo/.github/workflows/release.yml"

        $commitSha = gh api "repos/$repo/commits/$tagRef" --jq '.sha'  # 只提取提交的 SHA 值
        if ($LASTEXITCODE -ne 0 -or
            $commitSha -isnot [string] -or
            $commitSha -notmatch '^[0-9a-f]{40}$') {
            throw "无法获取发布标签所指向的提交的 SHA 值。"
        }

        $verifyArgs = @(
            '-R', $repo                           # 只接受此仓库的证明
            '--source-ref', $tagRef               # 核对发布标签
            '--source-digest', $commitSha         # 核对从 GitHub 获取的提交 SHA 值
            '--signer-workflow', $workflow        # 确认签名来自指定的工作流
            '--deny-self-hosted-runners'          # 排除在自托管运行器上生成的证明
        )

        # gh 也会将进度信息写入标准错误流，因此用退出码判断验证是否成功
        $details = & {
            $ErrorActionPreference = "Continue"
            gh attestation verify $zip.FullName @verifyArgs 2>&1
        }
        if ($LASTEXITCODE -ne 0) {
            throw "无法验证构建来源。 $details"
        }

        "构建来源验证通过：$($zip.Name) ($version)"
        "已验证的提交 SHA：$commitSha"
        "https://github.com/$repo/commit/$commitSha"
    }
} catch { Write-Error -Message $_.Exception.Message }
```

验证成功后，脚本会显示提交的 SHA 值和 GitHub 链接。打开链接可以查看这次提交的改动，选择 `Browse files` 则可查看该提交时的完整源代码、上述两个工作流和构建脚本。

如果你信任这份源代码和构建流程，就可以放心使用这个发布包。

</details>

<details>
<summary><strong>不使用 GitHub CLI，仅比对校验和</strong></summary>

验证构建来源时也会核对 ZIP 压缩包的哈希值。如果验证已通过，就无需再单独比对校验和。

如果只想检查文件的完整性，可以不使用 GitHub CLI。请从同一版本的发布页面下载 ZIP 压缩包和 `UnfocusMute-windows-x64.zip.sha256`，保存到同一文件夹。在该文件夹中打开 PowerShell，运行下面的完整脚本。

```powershell
try {
    & {
        $ErrorActionPreference = "Stop"

        function Select-ReleaseFile($extension) {
            $files = @(Get-ChildItem -Path "*UnfocusMute*.$extension" -File -Force | Sort-Object Name)
            if ($files.Count -eq 0) {
                throw "当前文件夹中没有找到文件名包含 UnfocusMute 的 .$extension 文件。"
            }
            if ($files.Count -eq 1) { return $files[0] }

            for ($i = 0; $i -lt $files.Count; $i++) {
                Write-Host "$($i + 1). $($files[$i].Name)"
            }
            $choice = Read-Host "请输入要使用的 .$extension 文件编号"
            $number = 0
            if (-not [int]::TryParse($choice, [ref]$number) -or
                $number -lt 1 -or $number -gt $files.Count) {
                throw "请输入列表中的编号。"
            }
            return $files[$number - 1]
        }

        $zip = Select-ReleaseFile "zip"
        $checksumFile = Select-ReleaseFile "sha256"

        $checksum = Get-Content -LiteralPath $checksumFile.FullName -Raw
        $actualHash = (Get-FileHash -LiteralPath $zip.FullName -Algorithm SHA256).Hash

        # 校验和文件中的哈希值和 ZIP 原始文件名之间有两个空格
        $expected = "$actualHash  UnfocusMute-windows-x64.zip"
        if (-not $actualHash -or -not $checksum -or
            -not $checksum.TrimEnd().Equals($expected, [StringComparison]::OrdinalIgnoreCase)) {
            throw "SHA-256 验证失败。"
        }

        "SHA-256 验证成功：$($zip.Name)"
        $actualHash
    }
} catch { Write-Error -Message $_.Exception.Message }
```

</details>

<br>

## 自行构建

推荐的发布目标是 `x86_64-pc-windows-msvc`。请在仓库根目录打开 PowerShell 7，运行以下命令。

所需工具：

- Rust（版本由 [`rust-toolchain.toml`](../rust-toolchain.toml) 指定）
- 适用于 x64/x86 的 Microsoft C++ 生成工具（MSVC）
- Windows 10 SDK（版本 1703 或更高版本）或 Windows 11 SDK

<details>
<summary>查看构建和打包命令</summary>

如果使用 rustup 且尚未安装 x64 MSVC 目标，请运行 `rustup target add x86_64-pc-windows-msvc`。

**仅生成可执行文件**

```powershell
cargo build --release --target x86_64-pc-windows-msvc --locked
```

可执行文件：

```text
target\x86_64-pc-windows-msvc\release\unfocusmute.exe
```

**创建用于发布的 ZIP 压缩包**

以下脚本会自动构建可执行文件并打包为 ZIP 文件。若要减小 x64 可执行文件的体积，请先运行 `rustup component add rust-src`，这样脚本就能使用实验性构建选项一并优化 Rust 标准库。

```powershell
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts\package-windows.ps1
```

脚本会生成 `dist\UnfocusMute-windows-x64.zip` 和对应的 SHA-256 校验文件 `dist\UnfocusMute-windows-x64.zip.sha256`。压缩包内含 `UnfocusMute-v<version>.exe`、`LICENSE` 和 `THIRD_PARTY_NOTICES.md`。

**更新第三方许可证声明**

只有在更新 `THIRD_PARTY_NOTICES.md` 时才需要 `cargo-about`。

```powershell
cargo about generate about.hbs -c about.toml --locked --offline -o THIRD_PARTY_NOTICES.md
```

</details>

<br>

## 许可证

Apache License 2.0。详情请查看 [LICENSE](../LICENSE)。

第三方 Rust crate 许可证声明请查看 [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md)。

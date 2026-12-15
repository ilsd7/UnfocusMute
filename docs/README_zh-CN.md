<img align="left" src="../assets/app-icon.svg" width="160" height="160" alt="">

<ul type="none">
  <li>
    <summary><h1>UnfocusMute</h1></summary>
    切换到其他窗口时，所选游戏或应用会自动静音，<br>
    切换回来时恢复声音。
  </li>
</ul>

<br clear="left">

<div align="center">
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
  </p>
  <p>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="下载 UnfocusMute-windows-x64.zip"><img src="https://img.shields.io/github/downloads/ilsd7/UnfocusMute/UnfocusMute-windows-x64.zip?style=flat&amp;color=238636&amp;label=Downloads&amp;displayAssetName=false" alt="下载适用于 Windows x64 的最新 ZIP 压缩包"></a>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest"><img src="https://img.shields.io/github/v/release/ilsd7/UnfocusMute?style=flat&amp;label=Release&amp;color=0078D4" alt="最新版本"></a>
    <a href="../LICENSE"><img src="https://img.shields.io/badge/License-Apache--2.0-7851a9?style=flat" alt="Apache-2.0 许可证"></a>
  </p>

  <br>
  <p><sub>Fully local &nbsp;·&nbsp; Privacy-first &nbsp;·&nbsp; No installation required</sub></p>
  <p>
    <img src="images/screenshot_zh-CN.png" width="800" alt="UnfocusMute 主窗口">
  </p>
</div>

---

<br>

## UnfocusMute 是什么？

UnfocusMute 是一款轻量级 Windows 托盘应用，可在所选游戏或应用转入后台时自动静音，并在回到前台时恢复声音。

有些游戏没有后台静音选项。想让游戏继续运行，又要用 `Alt`+`Tab` 切换窗口做别的事时，这个功能就特别实用。除了游戏，它也适用于其他任何应用，包括你的浏览器。

UnfocusMute 是用 Rust 编写的原生 Windows 应用，可执行文件大小约为 500 KB。无需安装即可直接运行，也不需要额外的运行库。

<br>

## 下载

支持 Windows 10（1703 及更高版本）和 Windows 11。

<a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="下载 UnfocusMute-windows-x64.zip"><img src="images/download-windows-x64-zh-CN.svg" alt="下载 Windows 版（x64）"></a>

解压下载的 ZIP 文件，将 `UnfocusMute-windows-x64` 文件夹移到你想存放的位置。<br>
然后运行该文件夹中的 `.exe` 文件（例如 `UnfocusMute-v2.0.0.exe`）。

> **提示：** 由于代码签名费用较高，Windows 可执行文件未签名。因此，首次运行时可能会出现 SmartScreen 或“未知发布者”警告。如需验证文件的来源和完整性，请参阅[透明度与发布文件验证](#透明度与发布文件验证)。

<br>

## 使用方法

1. 启动 UnfocusMute。
2. 打开要添加的游戏或应用。开始播放音频后，它就会出现在 `使用音频的应用` 列表中。
3. 返回 UnfocusMute，从列表中选择应用或输入文件名，然后点击 `添加`。

这样就设置好了！

> **列表里找不到应用？** 从 `使用音频的应用` 切换到 `所有应用`，即可查看所有正在运行的应用。<br>
> 如果不知道应用的文件名，请参阅[查找应用的文件名](#查找应用的文件名)。

### 查找应用的文件名

1. 启动要添加的游戏或应用，然后打开 Windows 任务管理器。
2. 在 `进程` 列表中按 `CPU` 使用率从高到低排序，然后右键点击目标应用，选择 `属性`。
3. 在属性窗口中查看带扩展名的文件名，例如 `game.exe`。

### 小技巧

- 在搜索框中输入文件名时，如果剩余部分以浅色显示，按 `Tab` 或 `Enter` 即可自动补全。
- 在已添加的应用列表中选中一个或多个应用，右键单击即可暂停或恢复对这些应用的监控。
- 使用 `Tab` 键、方向键（`←` `↑` `↓` `→`）和 `Enter` 键，无需鼠标也能操作 UnfocusMute。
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

**按 PID 添加：** 按默认方式添加应用时，静音规则适用于所有文件名相同的进程。如果只想让其中一个进程静音，请勾选 `PID`，再从列表中选择该进程。如果重启应用后 PID 发生变化，就需要添加新的 PID。

在 Windows 中，音频会话和前台窗口的 PID 可能不同，仅凭 PID 有时无法判断声音来自哪个窗口。即使你切换到另一个同名进程的窗口，UnfocusMute 也会认为你回到了已添加的应用，从而解除所选进程的静音。使用同一可执行文件打开的另一个窗口时，无法只让指定 PID 对应的进程保持静音。切换到其他应用工作时，仍可以仅将按 PID 添加的进程静音，同时听到其他实例的声音。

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

- 已添加的进程名称及其在列表中的显示顺序
- 手动添加的 PID
- UnfocusMute 是否已将各个已添加的应用静音
- 你添加的备注
- 选择的语言和设置
- 窗口位置和大小

不过，如果你开启 `Windows 登录时自动启动`，当前可执行文件路径也会保存到 `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run` 下的 `UnfocusMute` 值中。

UnfocusMute 仅保存上述信息，不会将其发送到设备之外。

</details>

<details>
<summary><strong>彻底删除</strong></summary>

1. 如果开启了 `Windows 登录时自动启动`，请先在 `设置` 中将其关闭。
2. 右键点击托盘图标，选择 `退出`，关闭 UnfocusMute。
3. 删除 `UnfocusMute-windows-x64` 文件夹和 `%APPDATA%\UnfocusMute` 文件夹。

如果在关闭自动启动前就删除了可执行文件，请删除 `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run` 下的 `UnfocusMute` 值。

</details>

<br>

## 透明度与发布文件验证

UnfocusMute 旨在一般使用环境中安全运行，因此大多数用户无需另外执行以下验证步骤。

不过，如果你不想仅凭对开发者的信任来判断文件是否可靠，或特别重视软件供应链安全，可以按照公开步骤验证下载文件的来源和完整性。

### 为什么需要单独验证

即使亲自检查仓库中的源代码并认为它是安全的，也不能断定 GitHub 发布版本中的文件确实由该源代码构建而成。如果开发者账号被盗或发布权限遭到滥用，可能会分发与公开源代码无关的文件。

比较 SHA-256 哈希可以确认下载的文件是否与公开的校验和一致，但无法证明它基于哪些源代码、在何种构建环境中生成。

为了透明地应对这些供应链风险，UnfocusMute 公开了验证方法，可直接确认 GitHub 发布版本中的文件是否为 GitHub Actions 基于相应发布标签所指向的提交生成的官方构建产物。

<details>
<summary><strong>查看发布文件验证步骤</strong></summary>

### 验证构建来源

验证时直接使用从发布页面下载的 `UnfocusMute-windows-x64.zip`。安装 [GitHub CLI](https://cli.github.com/) 后，在保存文件的文件夹中打开 PowerShell。如果提示登录，请运行 `gh auth login`。

将下面的 `vX.Y.Z` 替换为发布页面上显示的标签，然后运行命令。GitHub CLI 会从 GitHub 获取该压缩包的已签名构建记录（SLSA 来源证明）。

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

GitHub CLI 会将压缩包的 SHA-256 哈希值与记录中的值进行比对，并验证所选标签的发布工作流是否在 GitHub 托管的运行器上签署了这份来源证明。验证通过后，就能确认下载的是 GitHub Actions 根据该版本的公开源代码构建的官方发布包。如果你信任这份源代码和构建流程，就可以放心使用这个发布包。

### 比对校验和（可选）

从同一发布页面下载 `UnfocusMute-windows-x64.zip.sha256`，将它和压缩包放在同一文件夹中。以下命令会计算压缩包的 SHA-256 哈希值，并与校验文件中记录的值进行比对。

```powershell
$expectedHash = ((Get-Content .\UnfocusMute-windows-x64.zip.sha256 -TotalCount 1) -split '\s+')[0]
$actualHash = (Get-FileHash .\UnfocusMute-windows-x64.zip -Algorithm SHA256).Hash

if ($actualHash -ne $expectedHash) {
  throw "SHA-256 验证失败。"
}

"SHA-256 验证成功：$actualHash"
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

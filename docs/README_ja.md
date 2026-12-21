<div align="center">
  <img src="images/app-icon.png" width="128" height="128" alt="">
  <h1>UnfocusMute</h1>
  <p>
    <a href="../README.md"><img src="https://img.shields.io/badge/English-485665?style=flat" alt="English"></a>
    <a href="README_ko.md"><img src="https://img.shields.io/badge/%ED%95%9C%EA%B5%AD%EC%96%B4-485665?style=flat" alt="한국어"></a>
    <a href="README_ja.md"><img src="https://img.shields.io/badge/%E6%97%A5%E6%9C%AC%E8%AA%9E-2563a1?style=flat" alt="日本語"></a>
    <a href="README_zh-CN.md"><img src="https://img.shields.io/badge/%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-485665?style=flat" alt="简体中文"></a>
    <a href="README_es.md"><img src="https://img.shields.io/badge/Espa%C3%B1ol-485665?style=flat" alt="Español"></a>
    <a href="README_fr.md"><img src="https://img.shields.io/badge/Fran%C3%A7ais-485665?style=flat" alt="Français"></a>
    <a href="README_pt.md"><img src="https://img.shields.io/badge/Portugu%C3%AAs-485665?style=flat" alt="Português"></a>
    <a href="README_hi.md"><img src="https://img.shields.io/badge/Hindi-485665?style=flat" alt="Hindi"></a>
    <a href="README_ar.md"><img src="https://img.shields.io/badge/Arabic-485665?style=flat" alt="Arabic"></a>
    <br><br>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="UnfocusMute-windows-x64.zip をダウンロード"><img src="https://img.shields.io/github/downloads/ilsd7/UnfocusMute/UnfocusMute-windows-x64.zip?style=flat&amp;color=238636&amp;label=Downloads&amp;displayAssetName=false" alt="Windows x64版の最新ZIPをダウンロード"></a>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest"><img src="https://img.shields.io/github/v/release/ilsd7/UnfocusMute?style=flat&amp;label=Release&amp;color=0078D4" alt="最新リリース"></a>
    <a href="../LICENSE"><img src="https://img.shields.io/badge/License-Apache--2.0-7851a9?style=flat" alt="Apache-2.0 ライセンス"></a>
  </p>

  <br>
  <p>選んだゲームやアプリから別のウィンドウに切り替えると、自動でミュートします。元の画面に戻ると、また音が聞こえます。</p>

  <br>
  <p><sub>Fully local &nbsp;·&nbsp; Privacy-first &nbsp;·&nbsp; No installation required</sub></p>
  <p>
    <img src="images/screenshot_ja.png" width="700" alt="UnfocusMuteのメインウィンドウ">
  </p>
</div>

---

<br>

### UnfocusMuteとは？

UnfocusMuteは、Windowsのタスクトレイに常駐する軽量アプリです。選択したゲームやアプリがバックグラウンドに移ると自動でミュートし、前面に戻るとミュートを解除します。

バックグラウンドで音を消す設定がないゲームを起動したまま、`Alt`+`Tab` で別の作業に切り替えるときに特に便利です。ゲームだけでなく、ブラウザーなどのアプリにも使えます。

Rustで開発したWindows用のネイティブアプリで、実行ファイルのサイズは約500 KBです。インストールせずにそのまま使えます。別途ランタイムを用意する必要もありません。

<br>

## ダウンロード

Windows 10（バージョン1703以降）とWindows 11に対応しています。

<a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="UnfocusMute-windows-x64.zip をダウンロード"><img src="images/download-windows-x64-ja.svg" alt="Windows版をダウンロード（x64）"></a>

ダウンロードしたZIPファイルを展開し、`UnfocusMute-windows-x64` フォルダーを好きな場所に移動します。<br>
そのフォルダーにある `.exe` ファイル（たとえば `UnfocusMute-v2.0.1.exe`）を実行してください。

> **参考:** コード署名には高い費用がかかるため、Windows用の実行ファイルには署名していません。そのため、初めて起動するときにSmartScreenや「不明な発行元」の警告が表示される場合があります。ファイルの出所と整合性を確認するには、[透明性と配布ファイルの検証](#透明性と配布ファイルの検証)を参照してください。

<br>

## 使い方

1. UnfocusMuteを起動します。
2. 登録したいゲームやアプリを起動し、一度音を再生して `オーディオ検出` の一覧に表示させます。
3. UnfocusMuteに戻り、一覧からアプリを選ぶかファイル名を入力して、`登録` を押します。

これで準備完了です！

> **アプリが一覧に見当たらない場合**は、`オーディオ検出` から `すべてのアプリ` に切り替えると、実行中のアプリを確認できます。<br>
> ファイル名が分からない場合は、[調べ方](#アプリのファイル名を調べる)をご覧ください。

### アプリのファイル名を調べる

1. 登録したいゲームやアプリを起動してから、Windowsのタスク マネージャーを開きます。
2. `プロセス` で `CPU` 使用率の高い順に並べ替え、対象のアプリを右クリックして `プロパティ` を選びます。
3. プロパティで `game.exe` のように拡張子を含むファイル名を確認します。

### ヒント

- 検索欄にファイル名の候補が表示されたら、`Tab` キーまたは `Enter` キーで自動補完できます。
- 登録済みのアプリ一覧では、選択したアプリの監視だけを右クリックメニューから一時停止または再開できます。
- `Tab` キー、矢印キー（`←` `↑` `↓` `→`）、`Enter` キー、`Esc` キーを使えば、マウスなしで操作できます。
- 登録したアプリはドラッグで並べ替えられます。キーボードでは、`Ctrl+↑` または `Ctrl+↓` で選択中のアプリを上下に1行ずつ移動できます。
- `Ctrl` キーを押しながらクリックするとアプリを個別に選択でき、`Shift` キーを押しながらクリックすると範囲選択できます。
- 登録済みのアプリ一覧で、アプリをダブルクリックするか、右クリックメニューから `メモを編集` を選ぶと、メモを入力できます。
- 手動でアプリをミュートした場合、UnfocusMuteはその設定を維持します。これを利用すると、複数のオーディオセッションがあるアプリで、特定のセッションの音だけを聞くことができます。監視を一時停止し、Windowsの `音量ミキサー` で聞きたいセッション以外をミュートしてから、監視を再開してください。

<br>

## トラブルシューティング

**アプリの音が聞こえないとき：** UnfocusMuteが異常終了すると、アプリがミュートされたままになることがあります。Windowsの `音量ミキサー` を開き、そのアプリのミュートを解除してください。

**メインウィンドウの上部にエラーメッセージが表示されたら**、クリックして詳しい説明と診断情報を確認してください。

問題が解決しない場合は、[GitHub Issue](https://github.com/ilsd7/UnfocusMute/issues/new/choose)でお知らせください。

セキュリティ上の脆弱性が疑われる場合は、公開のIssueに詳細を書き込まず、[SECURITY.md](../SECURITY.md) の手順に従って非公開で報告してください。

<br>

## 知っておくと便利なこと

**アンチチートとの互換性:** UnfocusMuteはWindowsで前面のウィンドウを確認し、Core Audioでミュートを切り替えます。ゲームのプロセス外で動作するため、ほとんどのアンチチートシステムと互換性があると考えていますが、すべてのゲームでの互換性を保証するものではありません。

<details>
<summary><strong>PID登録</strong></summary>

通常の登録では、ファイル名が同じプロセスがすべてミュートの対象になります。そのうちの1つだけをミュートするには、`PID` にチェックを入れ、一覧から対象のプロセスを選んでください。アプリを起動し直してPIDが変わった場合は、新しいPIDを登録する必要があります。

Windowsでは、オーディオセッションと前面のウィンドウのPIDが異なることがあります。そのため、PIDだけではどのウィンドウから音が出ているかを特定できるとは限りません。UnfocusMuteは、ファイル名が同じ別のプロセスのウィンドウに切り替えた場合も、登録したアプリに戻ったと判断してミュートを解除します。

このため、同じ実行ファイルから開いた別のウィンドウを使っている間は、特定のプロセスだけをミュートしたままにはできません。一方、別のアプリで作業している間は、PIDで登録したプロセスだけをミュートして、ほかのプロセスの音を聞くことができます。

</details>

<br>

## 設定ファイル

設定ファイルを直接確認したりバックアップしたりする場合は、設定画面の `設定フォルダーを開く` をクリックしてください。設定ファイルが保存されている `%APPDATA%\UnfocusMute` フォルダーがエクスプローラーで開きます。

`config.json` は直接編集することもできます。UnfocusMuteが破損した設定ファイルを自動で復元する際は、元のファイルを `config.invalid-<timestamp>.json` としてバックアップし、使用中の設定または既定値をもとに新しい設定ファイルを作成します。

<br>

## セキュリティとプライバシー

UnfocusMuteは完全にローカルで動作するアプリです。インターネット接続がなくても通常どおり動作し、管理者権限を要求しません。自動的なネットワークリクエスト、テレメトリ、クラッシュレポート、リモートログ送信、データ収集も行いません。

オーディオセッションの検出とミュート制御にはWindows Core Audio APIだけを使用します。対象アプリにコードを注入したり、そのメモリを読み取ったり、そのアプリへの入力を横取りしたりすることはありません。

<details>
<summary><strong>保存する情報</strong></summary>

UnfocusMuteは動作に必要な設定だけを `%APPDATA%\UnfocusMute\config.json` に保存します。

- 登録したプロセスのファイル名と一覧での表示順
- 直接登録したPID
- アプリごとに監視を有効にしているかどうか
- 登録した各アプリをUnfocusMuteがミュートしたかどうか
- 入力したメモ
- 言語、テーマ、自動起動などの設定
- ウィンドウの位置とサイズ

`Windows サインイン時に自動起動` を有効にすると、`HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run` の `UnfocusMute` 値に実行ファイルのパスが保存されます。`タスクトレイで起動` も有効にすると、起動コマンドに `--minimized` が追加されます。

UnfocusMuteが保存するのは上記の情報のみで、これらの情報を外部に送信することはありません。

</details>

<details>
<summary><strong>完全に削除する</strong></summary>

1. `Windows サインイン時に自動起動` を有効にしている場合は、先に `設定` で無効にします。
2. トレイアイコンを右クリックし、`終了` を選びます。
3. `UnfocusMute-windows-x64` フォルダーと `%APPDATA%\UnfocusMute` フォルダーを削除します。

自動起動を無効にする前に実行ファイルを削除した場合は、`HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run` の `UnfocusMute` 値を削除してください。

</details>

<br>

## 透明性と配布ファイルの検証

私は透明性とプライバシーを大切にしています。そこで、配布ファイルの出所と整合性を誰でも自分で確認できるよう、検証方法をまとめました。

検証は任意ですが、なぜ検証するのかを知っておくと、ほかのオープンソースソフトウェアをダウンロードするときにも役立ちます。

### 配布ファイルを検証する理由

公開されているソースコードが安全でも、GitHubのリリースに添付された配布ファイルまで安全とは限りません。開発者のアカウントを乗っ取った第三者がマルウェアをアップロードしたり、悪意のある開発者が配布ファイルにだけ不正なコードを仕込んだりする可能性があるためです。

SHA-256ハッシュを照合すると、ダウンロードしたファイルが公開されたファイルと一致するかどうかを確認できます。リリースに [Immutable](https://docs.github.com/en/code-security/concepts/supply-chain-security/immutable-releases) と表示されていれば、公開後にファイルが差し替えられていないことも分かります。ただし、これだけでは、そのファイルが実際に公開されているソースコードからビルドされたかどうかまでは分かりません。

UnfocusMuteでは、配布ファイルがどのように作られたかをたどれるよう、**ビルドの来歴証明**を提供しています。この署名付きの記録には、ファイルのハッシュ、実行されたGitHub Actionsのワークフロー、その実行の基になったコミットが含まれています。

ただし、リリースの作成者が `github-actions` と表示され、来歴証明が有効でも、ワークフローで実際にどのコードをビルドし、どのファイルを配布しているかを確認してください。別の環境でビルドされたファイルを取得し、その来歴証明に署名してファイルをそのまま配布することもできるためです。

UnfocusMuteでは、[ビルドワークフロー](../.github/workflows/ci.yml)がWindows上で[ビルドとパッケージ作成用のスクリプト](../scripts/package-windows.ps1)を実行し、公開されているソースコードから配布用のZIPファイルを作成します。続いて、[リリースワークフロー](../.github/workflows/release.yml)がそのZIPファイルの来歴証明を生成して署名します。

<details>
<summary><strong>GitHub CLIでビルドの出所を確認する</strong></summary>

以下のPowerShellスクリプトは、リリースタグが現在指しているコミットをGitHubに問い合わせてから、ZIPファイルの来歴証明（SLSA）を検証します。

[GitHub CLI](https://cli.github.com/) をインストールし、ZIPファイルを保存したフォルダーでPowerShellを開いてください。ログインを求められたら、`gh auth login` を実行してください。

スクリプト全体を実行し、入力を求められたらリリースページに表示されているタグを入力してください。

```powershell
try {
    & {
        $ErrorActionPreference = "Stop"

        $files = @(Get-ChildItem -Path '*UnfocusMute*.zip' -File -Force | Sort-Object Name)
        if ($files.Count -eq 0) {
            throw "このフォルダーには、ファイル名に UnfocusMute を含む ZIP ファイルがありません。"
        }

        $number = 1
        if ($files.Count -gt 1) {
            for ($i = 0; $i -lt $files.Count; $i++) {
                Write-Host "$($i + 1). $($files[$i].Name)"
            }
            $choice = Read-Host "検証する ZIP ファイルの番号を入力してください"
            if (-not [int]::TryParse($choice, [ref]$number) -or
                $number -lt 1 -or $number -gt $files.Count) {
                throw "一覧にある番号を入力してください。"
            }
        }
        $zip = $files[$number - 1]

        $version = (Read-Host "リリースタグを入力してください（例: v2.0.1）").Trim()
        Write-Host
        if (-not $version) { throw "リリースタグが入力されていません。" }

        # バージョン番号の先頭の v は省略可能
        if ($version -match '^[0-9]') { $version = "v$version" }

        $repo = "ilsd7/UnfocusMute"
        $tagRef = "refs/tags/$version"
        $workflow = "$repo/.github/workflows/release.yml"

        $commitSha = gh api "repos/$repo/commits/$tagRef" --jq '.sha'  # コミットのSHAだけを取得
        if ($LASTEXITCODE -ne 0 -or
            $commitSha -isnot [string] -or
            $commitSha -notmatch '^[0-9a-f]{40}$') {
            throw "リリースタグが指すコミットのSHAを取得できませんでした。"
        }

        $verifyArgs = @(
            '-R', $repo                           # このリポジトリの証明のみを対象にする
            '--source-ref', $tagRef               # リリースタグと照合
            '--source-digest', $commitSha         # 取得したコミットのSHAと照合
            '--signer-workflow', $workflow        # 指定したワークフローが署名したか確認
            '--deny-self-hosted-runners'          # セルフホステッドランナーで生成された証明を除外
        )

        # gh は進捗も標準エラー出力に書き込むため、終了コードで成否を判定
        $details = & {
            $ErrorActionPreference = "Continue"
            gh attestation verify $zip.FullName @verifyArgs 2>&1
        }
        if ($LASTEXITCODE -ne 0) {
            throw "ビルドの来歴を検証できませんでした。 $details"
        }

        "ビルドの来歴を確認しました: $($zip.Name) ($version)"
        "検証済みのコミットSHA: $commitSha"
        "https://github.com/$repo/commit/$commitSha"
    }
} catch { Write-Error -Message $_.Exception.Message }
```

検証に成功すると、コミットのSHAとGitHubで変更内容を確認できるリンクが表示されます。リンク先で `Browse files` を選ぶと、そのコミット時点のソースコード全体と、上記の2つのワークフロー、ビルドスクリプトを確認できます。

そのソースコードとビルド手順を信頼できるなら、ダウンロードしたファイルも安心して使えます。

</details>

<details>
<summary><strong>GitHub CLIを使わずにチェックサムだけを照合する</strong></summary>

来歴証明の検証時にZIPファイルのハッシュも照合するため、検証に成功した場合はチェックサムを別途比較する必要はありません。

GitHub CLIを使わずにファイルの整合性だけを確認するには、同じリリースからZIPファイルと `UnfocusMute-windows-x64.zip.sha256` をダウンロードし、同じフォルダーに保存します。そのフォルダーでPowerShellを開き、以下のスクリプト全体を実行してください。

```powershell
try {
    & {
        $ErrorActionPreference = "Stop"

        function Select-ReleaseFile($extension) {
            $files = @(Get-ChildItem -Path "*UnfocusMute*.$extension" -File -Force | Sort-Object Name)
            if ($files.Count -eq 0) {
                throw "このフォルダーには、ファイル名に UnfocusMute を含む .$extension ファイルがありません。"
            }
            if ($files.Count -eq 1) { return $files[0] }

            for ($i = 0; $i -lt $files.Count; $i++) {
                Write-Host "$($i + 1). $($files[$i].Name)"
            }
            $choice = Read-Host "使用する .$extension ファイルの番号を入力してください"
            $number = 0
            if (-not [int]::TryParse($choice, [ref]$number) -or
                $number -lt 1 -or $number -gt $files.Count) {
                throw "一覧にある番号を入力してください。"
            }
            return $files[$number - 1]
        }

        $zip = Select-ReleaseFile "zip"
        $checksumFile = Select-ReleaseFile "sha256"

        $checksum = Get-Content -LiteralPath $checksumFile.FullName -Raw
        $actualHash = (Get-FileHash -LiteralPath $zip.FullName -Algorithm SHA256).Hash

        # ハッシュと元のZIPファイル名の区切りは半角スペース2つ
        $expected = "$actualHash  UnfocusMute-windows-x64.zip"
        if (-not $actualHash -or -not $checksum -or
            -not $checksum.TrimEnd().Equals($expected, [StringComparison]::OrdinalIgnoreCase)) {
            throw "SHA-256の検証に失敗しました。"
        }

        "SHA-256の検証に成功しました: $($zip.Name)"
        $actualHash
    }
} catch { Write-Error -Message $_.Exception.Message }
```

</details>

<br>

## 自分でビルドする

推奨リリースターゲットは `x86_64-pc-windows-msvc` です。リポジトリのルートでPowerShell 7を開き、以下のコマンドを実行してください。

必要なツール:

- Rust（[`rust-toolchain.toml`](../rust-toolchain.toml) で指定されているバージョン）
- x64/x86用のMicrosoft C++ビルドツール（MSVC）
- Windows 10 SDK（バージョン1703以降）またはWindows 11 SDK

<details>
<summary>ビルドとパッケージ作成のコマンドを表示</summary>

rustupを使っていてx64 MSVCターゲットが未導入の場合は、`rustup target add x86_64-pc-windows-msvc` で追加してください。

**実行ファイルだけをビルドする**

```powershell
cargo build --release --target x86_64-pc-windows-msvc --locked
```

実行ファイル:

```text
target\x86_64-pc-windows-msvc\release\unfocusmute.exe
```

**配布用のZIPファイルを作成する**

以下のスクリプトで、実行ファイルのビルドとZIPファイルの作成をまとめて行えます。先に `rustup component add rust-src` を実行しておくと、実験的なビルドオプションでRustの標準ライブラリも最適化され、x64版の実行ファイルが小さくなります。

```powershell
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts\package-windows.ps1
```

スクリプトを実行すると、`dist\UnfocusMute-windows-x64.zip` とSHA-256チェックサムファイル `dist\UnfocusMute-windows-x64.zip.sha256` が作成されます。ZIPファイルには `UnfocusMute-v<version>.exe`、`LICENSE`、`THIRD_PARTY_NOTICES.md` が含まれます。

**サードパーティのライセンス表記を更新する**

`cargo-about` が必要なのは、`THIRD_PARTY_NOTICES.md` を更新するときだけです。

```powershell
cargo about generate about.hbs -c about.toml --locked --offline -o THIRD_PARTY_NOTICES.md
```

</details>

<br>

## ライセンス

Apache License 2.0です。詳しくは[LICENSE](../LICENSE)を確認してください。

サードパーティのRustクレートのライセンス表記は[THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md)を確認してください。

<img align="left" src="../assets/app-icon.svg" width="160" height="160" alt="">

<ul type="none">
  <li>
    <summary><h1>UnfocusMute</h1></summary>
    選んだゲームやアプリから別のウィンドウに切り替えると、自動でミュートします。<br>
    元の画面に戻ると、また音が聞こえます。
  </li>
</ul>

<br clear="left">

<div align="center">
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
  </p>
  <p>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="UnfocusMute-windows-x64.zip をダウンロード"><img src="https://img.shields.io/github/downloads/ilsd7/UnfocusMute/UnfocusMute-windows-x64.zip?style=flat&amp;color=238636&amp;label=Downloads&amp;displayAssetName=false" alt="Windows x64版の最新ZIPをダウンロード"></a>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest"><img src="https://img.shields.io/github/v/release/ilsd7/UnfocusMute?style=flat&amp;label=Release&amp;color=0078D4" alt="最新リリース"></a>
    <a href="../LICENSE"><img src="https://img.shields.io/badge/License-Apache--2.0-7851a9?style=flat" alt="Apache-2.0 ライセンス"></a>
  </p>

  <br>
  <p><sub>Fully local &nbsp;·&nbsp; Privacy-first &nbsp;·&nbsp; No installation required</sub></p>
  <p>
    <img src="images/screenshot_ja.png" width="800" alt="UnfocusMuteのメインウィンドウ">
  </p>
</div>

---

<br>

## UnfocusMuteとは？

UnfocusMuteは、Windowsのタスクトレイに常駐する軽量アプリです。選択したゲームやアプリがバックグラウンドに移ると自動でミュートし、前面に戻るとミュートを解除します。

バックグラウンドで音を消す設定がないゲームを起動したまま、`Alt`+`Tab` で別の作業に切り替えるときに特に便利です。ゲームに限らず、ブラウザーを含めどんなアプリにも使えます。

Rustで開発したWindows用のネイティブアプリで、実行ファイルのサイズは約500 KBです。インストールせずにそのまま使えます。別途ランタイムを用意する必要もありません。

<br>

## ダウンロード

Windows 10（バージョン1703以降）とWindows 11に対応しています。

<a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="UnfocusMute-windows-x64.zip をダウンロード"><img src="images/download-windows-x64-ja.svg" alt="Windows版をダウンロード（x64）"></a>

ダウンロードしたZIPファイルを展開し、`UnfocusMute-windows-x64` フォルダーを好きな場所に移動します。<br>
そのフォルダーにある `.exe` ファイル（たとえば `UnfocusMute-v2.0.0.exe`）を実行してください。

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

- 検索欄にファイル名の続きが薄く表示されたら、`Tab` キーまたは `Enter` キーでファイル名を自動補完できます。
- 登録済みのアプリ一覧で右クリックすると、選択したアプリの監視だけを一時停止または再開できます。
- `Tab` キー、矢印キー（`←` `↑` `↓` `→`）、`Enter` キーを使えば、マウスなしで操作できます。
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

**PID登録:** 通常の登録では、ファイル名が同じプロセスがすべてミュートの対象になります。そのうちの1つだけをミュートするには、`PID` にチェックを入れ、一覧から対象のプロセスを選んでください。アプリを起動し直してPIDが変わった場合は、新しいPIDを登録する必要があります。

Windowsではオーディオセッションと前面のウィンドウのPIDが異なることがあり、PIDだけで音声とウィンドウを対応付けるには限界があります。そのため、ファイル名が同じ別のプロセスのウィンドウに切り替えても、UnfocusMuteは登録したアプリに戻ったと判断してミュートを解除します。同じ実行ファイルから開いた別のウィンドウを使いながら特定のPIDだけをミュートしたままにはできませんが、別のアプリで作業している間は、登録したPIDだけをミュートしてほかのインスタンスの音を聞くことができます。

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

- 登録したプロセス名と一覧での表示順
- 直接登録したPID
- 登録した各アプリをUnfocusMuteがミュートしたかどうか
- 入力したメモ
- 選択した言語と設定
- ウィンドウの位置とサイズ

ただし、Windows サインイン時の自動起動を有効にすると、現在の実行ファイルパスも `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run` の `UnfocusMute` 値に保存されます。

UnfocusMuteが保存するのは上記の情報のみで、これらの情報を外部に送信することはありません。

</details>

<details>
<summary><strong>完全に削除する</strong></summary>

1. `Windows サインイン時に自動起動` を有効にしている場合は、先に `設定` で無効にします。
2. トレイアイコンを右クリックし、`終了` を選んでUnfocusMuteを終了します。
3. `UnfocusMute-windows-x64` フォルダーと `%APPDATA%\UnfocusMute` フォルダーを削除します。

自動起動を無効にする前に実行ファイルを削除した場合は、`HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run` の `UnfocusMute` 値を削除してください。

</details>

<br>

## 透明性と配布ファイルの検証

UnfocusMuteは一般的な環境で安全に使用できるよう設計されているため、ほとんどのユーザーは以下の検証手順を別途実行する必要はありません。

ただし、開発者を信頼するだけでなく自分でも確かめたい場合や、ソフトウェアのサプライチェーンセキュリティを重視する場合は、公開されている手順でダウンロードしたファイルの出所と整合性を確認できます。

### 別途検証が必要な理由

リポジトリのソースコードを自分で確認して安全だと判断しても、GitHubリリースで公開されたファイルが実際にそのソースから作成されたとは限りません。開発者アカウントが侵害されたり、リリース権限が悪用されたりすると、公開されたソースコードとは無関係なファイルが配布される可能性があるためです。

SHA-256ハッシュの比較では、ダウンロードしたファイルが公開されたチェックサムと一致することは確認できますが、どのソースコードとビルド環境から生成されたかまでは証明できません。

こうしたリスクに備え、UnfocusMuteでは検証手順を公開しています。ダウンロードしたファイルが、リリースタグの指すコミットをもとにGitHub Actionsでビルドされた公式の配布ファイルかどうかをご自身で確認できます。

<details>
<summary><strong>配布ファイルの検証手順を表示</strong></summary>

### ビルドの出所を確認する

検証には、リリースページからダウンロードした `UnfocusMute-windows-x64.zip` をそのまま使います。[GitHub CLI](https://cli.github.com/) をインストールし、ファイルを保存したフォルダーで PowerShell を開いてください。ログインを求められたら、`gh auth login` を実行してください。

以下のコマンドの `vX.Y.Z` をリリースページに表示されているタグに置き換えてから実行してください。GitHub CLI は、配布ファイルの署名付きビルド記録（SLSA の来歴証明）を GitHub から取得します。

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

GitHub CLI はファイルの SHA-256 ハッシュを記録された値と照合し、選んだタグのリリースワークフローが GitHub ホステッドランナー上でこの証明に署名したことを確認します。検証に成功すると、ダウンロードしたファイルが、そのバージョンの公開ソースコードから GitHub Actions でビルドされた公式の配布ファイルだと分かります。そのソースコードとビルド手順を信頼していれば、このファイルも安心して使えます。

### チェックサムを比較する（任意）

同じリリースページから `UnfocusMute-windows-x64.zip.sha256` もダウンロードし、ZIP ファイルと同じフォルダーに保存してください。以下のコマンドで、圧縮ファイルの SHA-256 ハッシュをチェックサムファイルの値と比較できます。

```powershell
$expectedHash = ((Get-Content .\UnfocusMute-windows-x64.zip.sha256 -TotalCount 1) -split '\s+')[0]
$actualHash = (Get-FileHash .\UnfocusMute-windows-x64.zip -Algorithm SHA256).Hash

if ($actualHash -ne $expectedHash) {
  throw "SHA-256の検証に失敗しました。"
}

"SHA-256の検証に成功しました: $actualHash"
```

</details>

<br>

## 自分でビルドする

推奨リリースターゲットは `x86_64-pc-windows-msvc` です。リポジトリのルートで PowerShell 7 を開き、以下のコマンドを実行してください。

必要なツール:

- Rust（[`rust-toolchain.toml`](../rust-toolchain.toml) で指定されているバージョン）
- x64/x86 用の Microsoft C++ ビルドツール（MSVC）
- Windows 10 SDK（バージョン 1703 以降）または Windows 11 SDK

<details>
<summary>ビルドとパッケージ作成のコマンドを表示</summary>

rustup を使っていて x64 MSVC ターゲットが未導入の場合は、`rustup target add x86_64-pc-windows-msvc` で追加してください。

**実行ファイルだけをビルドする**

```powershell
cargo build --release --target x86_64-pc-windows-msvc --locked
```

実行ファイル:

```text
target\x86_64-pc-windows-msvc\release\unfocusmute.exe
```

**配布用の ZIP ファイルを作成する**

以下のスクリプトで、実行ファイルのビルドと ZIP ファイルの作成をまとめて行えます。先に `rustup component add rust-src` を実行しておくと、実験的なビルドオプションで Rust の標準ライブラリも最適化され、x64 版の実行ファイルが小さくなります。

```powershell
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts\package-windows.ps1
```

スクリプトを実行すると、`dist\UnfocusMute-windows-x64.zip` と SHA-256 チェックサムファイル `dist\UnfocusMute-windows-x64.zip.sha256` が作成されます。ZIP ファイルには `UnfocusMute-v<version>.exe`、`LICENSE`、`THIRD_PARTY_NOTICES.md` が含まれます。

**サードパーティのライセンス表記を更新する**

`cargo-about` が必要なのは、`THIRD_PARTY_NOTICES.md` を更新するときだけです。

```powershell
cargo about generate about.hbs -c about.toml --locked --offline -o THIRD_PARTY_NOTICES.md
```

</details>

<br>

## ライセンス

Apache License 2.0です。詳しくは[LICENSE](../LICENSE)を確認してください。

サードパーティの Rust crate のライセンス表記は[THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md)を確認してください。

<img align="left" src="../assets/app-icon.svg" width="160" height="160" alt="">

<ul type="none">
  <li>
    <summary><h1>UnfocusMute</h1></summary>
    선택한 게임이나 앱에서 다른 창으로 전환하면 자동으로 음소거하고,<br>
    돌아오면 소리를 다시 켜 줍니다.
  </li>
</ul>

<br clear="left">

<div align="center">
  <p>
    <a href="../README.md"><img src="https://img.shields.io/badge/English-485665?style=flat" alt="English"></a>
    <a href="README_ko.md"><img src="https://img.shields.io/badge/%ED%95%9C%EA%B5%AD%EC%96%B4-2563a1?style=flat" alt="한국어"></a>
    <a href="README_ja.md"><img src="https://img.shields.io/badge/%E6%97%A5%E6%9C%AC%E8%AA%9E-485665?style=flat" alt="日本語"></a>
    <a href="README_zh-CN.md"><img src="https://img.shields.io/badge/%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-485665?style=flat" alt="简体中文"></a>
    <a href="README_es.md"><img src="https://img.shields.io/badge/Espa%C3%B1ol-485665?style=flat" alt="Español"></a>
    <a href="README_fr.md"><img src="https://img.shields.io/badge/Fran%C3%A7ais-485665?style=flat" alt="Français"></a>
    <a href="README_pt.md"><img src="https://img.shields.io/badge/Portugu%C3%AAs-485665?style=flat" alt="Português"></a>
    <a href="README_hi.md"><img src="https://img.shields.io/badge/Hindi-485665?style=flat" alt="Hindi"></a>
    <a href="README_ar.md"><img src="https://img.shields.io/badge/Arabic-485665?style=flat" alt="Arabic"></a>
  </p>
  <p>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="UnfocusMute-windows-x64.zip 다운로드"><img src="https://img.shields.io/github/downloads/ilsd7/UnfocusMute/UnfocusMute-windows-x64.zip?style=flat&amp;color=238636&amp;label=Downloads&amp;displayAssetName=false" alt="최신 Windows x64 버전 다운로드"></a>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest"><img src="https://img.shields.io/github/v/release/ilsd7/UnfocusMute?style=flat&amp;label=Release&amp;color=0078D4" alt="최신 릴리스"></a>
    <a href="../LICENSE"><img src="https://img.shields.io/badge/License-Apache--2.0-7851a9?style=flat" alt="Apache-2.0 라이선스"></a>
  </p>

  <br>
  <p><sub>Fully local &nbsp;·&nbsp; Privacy-first &nbsp;·&nbsp; No installation required</sub></p>
  <p>
    <img src="images/screenshot_ko.png" width="800" alt="UnfocusMute 메인 창">
  </p>
</div>

---

<br>

## 어떤 앱인가요?

UnfocusMute는 선택한 게임이나 앱이 백그라운드로 전환되면 자동으로 음소거하고, 다시 전면으로 돌아오면 음소거를 해제하는 가벼운 Windows 트레이 앱입니다.

백그라운드 음소거 옵션이 없는 게임을 켜 둔 채 `Alt`+`Tab`으로 다른 작업을 할 때 특히 편리합니다. 게임뿐 아니라 브라우저를 비롯해 어떤 앱에든 사용할 수 있습니다.

Rust로 만든 Windows 네이티브 앱으로, 실행 파일 크기는 약 500KB입니다. 따로 설치할 필요 없이 바로 실행할 수 있고, 별도의 런타임도 필요하지 않습니다.

<br>

## 다운로드

Windows 10(버전 1703 이상)과 Windows 11을 지원합니다.

<a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="UnfocusMute-windows-x64.zip 다운로드"><img src="images/download-windows-x64-ko.svg" alt="Windows용 다운로드 (x64)"></a>

내려받은 ZIP 파일의 압축을 풀고 `UnfocusMute-windows-x64` 폴더를 원하는 위치로 옮기세요.<br>
그 폴더에서 `.exe` 파일(예를 들어 `UnfocusMute-v2.0.0.exe`)을 실행하세요.

> **참고:** 코드 서명 비용이 높아 Windows 실행 파일은 서명 없이 배포합니다. 따라서 처음 실행할 때 SmartScreen 또는 “알 수 없는 게시자” 경고가 표시될 수 있습니다. 파일의 출처와 무결성을 확인하려면 [투명성 및 배포 파일 검증](#투명성-및-배포-파일-검증)을 참고하세요.

<br>

## 사용 방법

1. UnfocusMute를 실행하세요.
2. 등록할 게임이나 앱을 실행하고 소리를 재생하면 `오디오 감지` 목록에 표시됩니다.
3. UnfocusMute로 돌아와 목록에서 앱을 고르거나 파일명을 입력한 뒤 `등록`을 누르세요.

끝입니다!

> **앱이 목록에 없나요?** `오디오 감지`에서 `모든 앱`으로 바꾸면 실행 중인 모든 앱을 확인할 수 있습니다.<br>
> 파일명을 모르겠다면 [앱의 파일명 찾기](#앱의-파일명-찾기)를 참고하세요.

### 앱의 파일명 찾기

1. 원하는 게임이나 앱을 실행한 뒤, Windows 작업 관리자를 여세요.
2. `프로세스` 목록에서 `CPU` 사용량이 높은 순으로 정렬한 뒤, 대상 앱을 마우스 오른쪽 버튼으로 클릭하고 `속성`을 선택하세요.
3. 속성 창에서 `game.exe`처럼 확장자를 포함한 파일명을 확인하세요.

### 팁

- 검색란에 파일명의 나머지 부분이 흐리게 보이면 `Tab`이나 `Enter`를 눌러 자동 완성할 수 있습니다.
- 등록 목록의 우클릭 메뉴에서 선택한 앱의 모니터링만 일시 중지하거나 재개할 수 있습니다.
- 마우스 없이도 `Tab`, `←` `↑` `↓` `→`, `Enter`로 앱을 조작할 수 있습니다.
- 등록한 앱을 드래그해 원하는 순서로 정리할 수 있습니다. 키보드로는 `Ctrl+↑` 또는 `Ctrl+↓`를 눌러 한 칸씩 옮길 수 있습니다.
- `Ctrl`을 누른 채 클릭하면 원하는 앱을 하나씩, `Shift`를 누른 채 클릭하면 연속된 앱을 선택할 수 있습니다.
- 등록된 앱 목록에서 원하는 앱을 더블 클릭하거나 우클릭 메뉴에서 `메모 편집`을 선택하면 메모를 남길 수 있습니다.
- 사용자가 앱을 직접 음소거한 경우, UnfocusMute는 그 상태를 그대로 유지합니다. 이를 활용하면 여러 오디오 세션이 있는 앱에서 원하는 세션만 들을 수 있습니다. 모니터링을 일시 중지하고 Windows `볼륨 믹서`에서 해당 세션을 제외한 나머지 세션을 음소거한 뒤 모니터링을 재개하면 됩니다.

<br>

## 문제 해결

**앱의 소리가 들리지 않음:** UnfocusMute가 비정상 종료되면 앱이 음소거 상태로 남을 수 있습니다. Windows `볼륨 믹서`를 열어 해당 앱의 음소거를 해제하세요.

**메인 창 상단에 오류 메시지가 뜨면** 클릭해 자세한 설명과 진단 정보를 확인하세요.

문제가 계속되면 [GitHub에 이슈를 남겨 주세요](https://github.com/ilsd7/UnfocusMute/issues/new/choose).

보안 취약점이 의심된다면 공개 이슈에 세부 정보를 올리지 말고, [SECURITY.md](../SECURITY.md)의 안내에 따라 비공개로 제보해 주세요.

<br>

## 알아두면 좋은 정보

**안티치트 호환성:** UnfocusMute는 Windows를 통해 전면 창을 확인하고 Core Audio로 음소거를 제어합니다. 게임 프로세스 밖에서 동작하므로 대부분의 안티치트 시스템과 호환될 것으로 예상하지만, 모든 게임에서의 호환성을 보장할 수는 없습니다.

**PID 등록:** 기본 등록은 파일명이 같은 모든 프로세스에 적용됩니다. 그중 하나만 음소거하려면 `PID`를 켜고 목록에서 해당 프로세스를 선택하세요. 앱을 다시 실행해 PID가 바뀌면 새 PID를 등록해야 합니다.

Windows에서는 오디오 세션과 전면 창의 PID가 다를 수 있어, PID만으로는 어느 창에서 소리가 나는지 구분하는 데 한계가 있습니다. 이 때문에 UnfocusMute는 같은 파일명으로 실행된 다른 프로세스의 창으로 전환해도 등록한 앱으로 돌아온 것으로 보고 음소거를 해제합니다. 따라서 같은 실행 파일로 연 다른 창을 쓰면서 특정 PID만 계속 음소거해 둘 수는 없지만, 다른 앱에서 작업하는 동안에는 등록한 PID의 소리만 끄고 나머지는 계속 들을 수 있습니다.

<br>

## 설정 파일

설정 파일을 직접 확인하거나 백업하려면 설정 화면의 `설정 폴더 열기` 버튼을 클릭하세요. 설정 파일이 저장되는 `%APPDATA%\UnfocusMute` 폴더가 파일 탐색기에서 열립니다.

`config.json`을 직접 편집할 수도 있습니다. UnfocusMute가 손상된 설정 파일을 자동으로 복구할 때는 원본을 `config.invalid-<timestamp>.json`으로 백업한 뒤, 사용 중인 설정이나 기본값으로 새 설정 파일을 만듭니다.

<br>

## 보안 및 개인정보

UnfocusMute는 완전히 로컬에서 동작하는 앱입니다. 인터넷 연결 없이도 정상적으로 작동하며, 관리자 권한을 요구하지 않습니다. 자동 네트워크 요청, 텔레메트리, 크래시 리포팅, 원격 로깅, 데이터 수집도 하지 않습니다.

오디오 세션 감지와 음소거 제어에는 Windows Core Audio API만 사용합니다. 대상 앱에 코드를 주입하거나 메모리를 읽지 않으며, 해당 앱에 전달되는 입력도 가로채지 않습니다.

<details>
<summary><strong>저장하는 정보</strong></summary>

UnfocusMute는 동작에 필요한 설정만 `%APPDATA%\UnfocusMute\config.json`에 저장합니다.

- 등록한 프로세스 이름과 목록에 표시되는 순서
- 직접 등록한 PID
- UnfocusMute가 해당 앱을 음소거했는지 여부
- 작성한 메모
- 선택한 언어 및 설정
- 창 위치 및 크기

단, `Windows 로그인 시 자동 실행`을 켜면 현재 실행 파일 경로가 `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`의 `UnfocusMute` 값에도 저장됩니다.

UnfocusMute는 위에 적은 정보만 저장하며, 이 정보를 외부로 전송하지 않습니다.

</details>

<details>
<summary><strong>완전히 삭제하기</strong></summary>

1. `Windows 로그인 시 자동 실행`을 켰다면 먼저 `설정`에서 끄세요.
2. 트레이 아이콘을 마우스 오른쪽 버튼으로 클릭하고 `종료`를 선택하세요.
3. `UnfocusMute-windows-x64` 폴더와 `%APPDATA%\UnfocusMute` 폴더를 삭제하세요.

실행 파일을 먼저 지워 자동 실행을 끌 수 없다면, `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`에서 `UnfocusMute` 값을 삭제하세요.

</details>

<br>

## 투명성 및 배포 파일 검증

UnfocusMute는 일반적인 환경에서 안전하게 사용할 수 있도록 설계되었으므로, 대부분의 사용자는 아래 검증 절차를 별도로 수행하지 않아도 됩니다.

하지만 개발자에 대한 신뢰에만 의존하고 싶지 않거나 소프트웨어 공급망 보안을 중요하게 고려한다면, 공개된 절차를 통해 다운로드한 파일의 출처와 무결성을 확인할 수 있습니다.

### 왜 별도 검증이 필요한가

저장소의 소스 코드를 직접 검토해 안전하다고 판단했더라도, GitHub 릴리스에 게시된 파일이 실제로 그 소스에서 만들어졌다고 단정할 수는 없습니다. 개발자 계정이 탈취되거나 릴리스 권한이 악용되면 공개된 소스 코드와 무관한 파일이 배포될 수 있기 때문입니다.

SHA-256 해시를 비교하면 내려받은 파일이 공개된 체크섬과 일치하는지 확인할 수 있습니다. 다만 그 파일을 어떤 소스 코드와 빌드 환경에서 만들었는지까지 증명할 수는 없습니다.

이러한 공급망 위험을 투명하게 다루기 위해 UnfocusMute는 GitHub 릴리스의 파일이 해당 릴리스 태그가 가리키는 커밋을 바탕으로 GitHub Actions에서 생성된 공식 빌드 산출물인지 직접 검증하는 방법을 공개합니다.

<details>
<summary><strong>배포 파일 검증 절차 보기</strong></summary>

### 빌드 출처 확인

검증에는 릴리스 페이지에서 내려받은 `UnfocusMute-windows-x64.zip`을 그대로 사용하세요. [GitHub CLI](https://cli.github.com/)를 설치한 뒤 파일을 저장한 폴더에서 PowerShell을 여세요. 로그인이 필요하면 `gh auth login`을 실행하세요.

아래 명령에서 `vX.Y.Z`를 릴리스 페이지에 표시된 태그로 바꾼 뒤 실행하세요. GitHub CLI가 GitHub에서 이 파일의 서명된 빌드 기록(SLSA 빌드 출처 증명)을 가져옵니다.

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

GitHub CLI는 압축 파일의 SHA-256 해시를 기록된 값과 대조하고, 선택한 태그의 릴리스 워크플로가 GitHub에서 호스팅하는 실행기에서 해당 증명에 서명했는지 확인합니다. 검증을 통과한 파일은 GitHub Actions가 해당 버전의 공개 소스 코드로 빌드한 공식 배포본입니다. 그 소스 코드와 빌드 절차를 신뢰한다면 이 파일도 안심하고 사용할 수 있습니다.

### 체크섬 비교(선택 사항)

같은 릴리스 페이지에서 `UnfocusMute-windows-x64.zip.sha256`도 내려받아 압축 파일과 같은 폴더에 저장하세요. 아래 명령은 압축 파일의 SHA-256 해시를 체크섬 파일에 적힌 값과 비교합니다.

```powershell
$expectedHash = ((Get-Content .\UnfocusMute-windows-x64.zip.sha256 -TotalCount 1) -split '\s+')[0]
$actualHash = (Get-FileHash .\UnfocusMute-windows-x64.zip -Algorithm SHA256).Hash

if ($actualHash -ne $expectedHash) {
  throw "SHA-256 검증에 실패했습니다."
}

"SHA-256 검증 성공: $actualHash"
```

</details>

<br>

## 직접 빌드하기

권장 릴리스 타깃은 `x86_64-pc-windows-msvc`입니다. 저장소 최상위 폴더에서 PowerShell 7을 열고 아래 명령을 실행하세요.

필요한 도구:

- Rust ([`rust-toolchain.toml`](../rust-toolchain.toml)에 지정된 버전)
- x64/x86용 Microsoft C++ 빌드 도구(MSVC)
- Windows 10 SDK(버전 1703 이상) 또는 Windows 11 SDK

<details>
<summary>빌드 및 패키징 명령어 보기</summary>

rustup을 사용하고 x64 MSVC 타깃이 없다면 `rustup target add x86_64-pc-windows-msvc`로 추가하세요.

**실행 파일만 빌드하기**

```powershell
cargo build --release --target x86_64-pc-windows-msvc --locked
```

실행 파일:

```text
target\x86_64-pc-windows-msvc\release\unfocusmute.exe
```

**배포용 ZIP 만들기**

아래 스크립트로 빌드와 패키징을 한 번에 할 수 있습니다. 먼저 `rustup component add rust-src`를 실행하면 실험적 빌드 옵션으로 Rust 표준 라이브러리까지 최적화해 x64 실행 파일의 크기를 줄일 수 있습니다.

```powershell
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts\package-windows.ps1
```

`dist\UnfocusMute-windows-x64.zip`과 SHA-256 체크섬 파일 `dist\UnfocusMute-windows-x64.zip.sha256`이 생성됩니다. ZIP 파일에는 `UnfocusMute-v<version>.exe`, `LICENSE`, `THIRD_PARTY_NOTICES.md`가 들어 있습니다.

**서드파티 라이선스 고지 갱신하기**

`cargo-about`은 `THIRD_PARTY_NOTICES.md`를 갱신할 때만 필요합니다.

```powershell
cargo about generate about.hbs -c about.toml --locked --offline -o THIRD_PARTY_NOTICES.md
```

</details>

<br>

## 라이선스

Apache License 2.0. 자세한 내용은 [LICENSE](../LICENSE)를 확인하세요.

서드파티 Rust crate 라이선스 고지는 [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md)를 확인하세요.

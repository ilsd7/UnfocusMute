<div align="center">
  <img src="images/app-icon.png" width="128" height="128" alt="">
  <h1>UnfocusMute</h1>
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
    <br><br>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="UnfocusMute-windows-x64.zip 다운로드"><img src="https://img.shields.io/github/downloads/ilsd7/UnfocusMute/UnfocusMute-windows-x64.zip?style=flat&amp;color=238636&amp;label=Downloads&amp;displayAssetName=false" alt="최신 Windows x64 버전 다운로드"></a>
    <a href="https://github.com/ilsd7/UnfocusMute/releases/latest"><img src="https://img.shields.io/github/v/release/ilsd7/UnfocusMute?style=flat&amp;label=Release&amp;color=0078D4" alt="최신 릴리스"></a>
    <a href="../LICENSE"><img src="https://img.shields.io/badge/License-Apache--2.0-7851a9?style=flat" alt="Apache-2.0 라이선스"></a>
  </p>

  <br>
  <p>선택한 게임이나 앱에서 다른 창으로 전환하면 자동으로 음소거하고, 돌아오면 소리를 다시 켜 줍니다.</p>

  <br>
  <p><sub>Fully local &nbsp;·&nbsp; Privacy-first &nbsp;·&nbsp; No installation required</sub></p>
  <p>
    <img src="images/screenshot_ko.png" width="700" alt="UnfocusMute 메인 창">
  </p>
</div>

---

<br>

### 어떤 앱인가요?

UnfocusMute는 선택한 게임이나 앱이 백그라운드로 전환되면 자동으로 음소거하고, 다시 전면으로 돌아오면 음소거를 해제하는 가벼운 Windows 트레이 앱입니다.

백그라운드 음소거 옵션이 없는 게임을 켜 둔 채 `Alt`+`Tab`으로 다른 작업을 할 때 특히 편리합니다. 게임은 물론 브라우저 등 다른 앱에도 사용할 수 있습니다.

Rust로 만든 Windows 네이티브 앱으로, 실행 파일 크기는 약 500KB입니다. 따로 설치할 필요 없이 바로 실행할 수 있고, 별도의 런타임도 필요하지 않습니다.

<br>

## 다운로드

Windows 10(버전 1703 이상)과 Windows 11을 지원합니다.

<a href="https://github.com/ilsd7/UnfocusMute/releases/latest/download/UnfocusMute-windows-x64.zip" title="UnfocusMute-windows-x64.zip 다운로드"><img src="images/download-windows-x64-ko.svg" alt="Windows용 다운로드 (x64)"></a>

내려받은 ZIP 파일의 압축을 풀고 `UnfocusMute-windows-x64` 폴더를 원하는 위치로 옮기세요.<br>
그 폴더에서 `.exe` 파일(예를 들어 `UnfocusMute-v2.0.1.exe`)을 실행하세요.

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

- 검색란에 파일명 제안이 보이면 `Tab`이나 `Enter`를 눌러 자동 완성할 수 있습니다.
- 등록 목록의 우클릭 메뉴에서 선택한 앱의 모니터링만 일시 중지하거나 재개할 수 있습니다.
- 마우스 없이도 `Tab`, 방향키(`←` `↑` `↓` `→`), `Enter`, `Esc`로 앱을 조작할 수 있습니다.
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

<details>
<summary><strong>PID 등록</strong></summary>

앱을 등록하면 기본적으로 파일명이 같은 모든 프로세스가 음소거 대상이 됩니다. 그중 하나만 음소거하려면 `PID`를 켜고 목록에서 해당 프로세스를 선택하세요. 앱을 다시 실행해 PID가 바뀌면 새 PID를 등록해야 합니다.

Windows에서는 오디오 세션과 전면 창의 PID가 다를 수 있어, PID만으로는 어느 창에서 소리가 나는지 구분하는 데 한계가 있습니다. 이 때문에 UnfocusMute는 같은 파일명으로 실행된 다른 프로세스의 창으로 전환해도 등록한 앱으로 돌아온 것으로 보고 음소거를 해제합니다.

따라서 같은 실행 파일로 연 다른 창을 사용하는 동안에는 특정 프로세스만 계속 음소거해 둘 수 없습니다. 하지만 다른 앱에서 작업할 때는 PID로 등록한 프로세스만 음소거하고 나머지 프로세스의 소리는 계속 들을 수 있습니다.

</details>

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

- 등록한 프로세스의 파일명과 목록에 표시되는 순서
- 직접 등록한 PID
- 앱별 모니터링 활성화 여부
- UnfocusMute가 해당 앱을 음소거했는지 여부
- 작성한 메모
- 언어, 테마, 자동 실행 등 앱 설정
- 창 위치 및 크기

`Windows 로그인 시 자동 실행`을 켜면 `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`의 `UnfocusMute` 값에 실행 파일 경로가 저장됩니다. `트레이에서 시작`도 켜면 실행 명령에 `--minimized`가 추가됩니다.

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

저는 투명성과 프라이버시를 중요하게 생각합니다. 그래서 제가 배포하는 파일의 출처와 무결성을 누구나 직접 확인할 수 있도록 검증 방법을 정리했습니다.

검증은 선택 사항이지만, 왜 이런 절차가 필요한지 알아 두면 다른 오픈소스 프로그램을 내려받을 때도 도움이 됩니다.

### 배포 파일을 검증하는 이유

공개된 소스 코드가 안전하다고 해서 GitHub 릴리스에 게시된 배포 파일까지 안전하다고 단정할 수는 없습니다. 개발자 계정을 탈취한 공격자가 악성 파일을 올리거나, 악의적인 개발자가 배포 파일에만 악성 코드를 심을 수 있기 때문입니다.

SHA-256 해시를 비교하면 내려받은 파일이 배포된 파일과 동일한지 확인할 수 있습니다. 릴리스에 [Immutable](https://docs.github.com/ko/code-security/concepts/supply-chain-security/immutable-releases) 표시가 있다면 게시 후 파일이 교체되지 않았다는 점도 알 수 있습니다. 하지만 이 두 가지만으로는 처음 게시된 파일이 실제로 공개된 소스 코드로 만들어졌는지 알 수 없습니다.

그래서 UnfocusMute는 배포 파일이 어떻게 만들어졌는지 확인할 수 있도록 **빌드 출처 증명**을 제공합니다. 이 증명에는 배포 파일의 해시, 실행된 GitHub Actions 워크플로, 해당 워크플로가 참조한 커밋이 기록됩니다.

다만 릴리스 작성자가 `github-actions`로 표시되고 빌드 출처 증명이 유효하더라도, 워크플로에서 실제로 어떤 코드를 빌드하고 어떤 파일을 배포하는지 살펴볼 필요가 있습니다. 외부에서 빌드한 파일을 가져와 증명을 발급한 뒤 그대로 배포하도록 워크플로를 구성할 수도 있기 때문입니다.

UnfocusMute의 [빌드 워크플로](../.github/workflows/ci.yml)는 Windows에서 [빌드 및 패키징 스크립트](../scripts/package-windows.ps1)를 실행해 공개된 소스 코드로 배포용 ZIP 파일을 만듭니다. 이어서 [릴리스 워크플로](../.github/workflows/release.yml)가 이 ZIP 파일의 빌드 출처 증명을 생성하고 서명합니다.

<details>
<summary><strong>GitHub CLI로 빌드 출처 검증하기</strong></summary>

아래 PowerShell 스크립트는 릴리스 태그가 현재 가리키는 커밋을 GitHub에서 조회한 뒤 ZIP 파일의 빌드 출처 증명(SLSA)을 검증합니다.

[GitHub CLI](https://cli.github.com/)를 설치한 뒤 ZIP 파일을 저장한 폴더에서 PowerShell을 여세요. 로그인이 필요하면 `gh auth login`을 실행하세요.

스크립트 전체를 실행한 뒤 안내에 따라 릴리스 페이지에 표시된 태그를 입력하세요.

```powershell
try {
    & {
        $ErrorActionPreference = "Stop"

        $files = @(Get-ChildItem -Path '*UnfocusMute*.zip' -File -Force | Sort-Object Name)
        if ($files.Count -eq 0) {
            throw "이름에 UnfocusMute가 들어간 ZIP 파일을 현재 폴더에서 찾지 못했습니다."
        }

        $number = 1
        if ($files.Count -gt 1) {
            for ($i = 0; $i -lt $files.Count; $i++) {
                Write-Host "$($i + 1). $($files[$i].Name)"
            }
            $choice = Read-Host "검증할 ZIP 파일의 번호를 입력하세요"
            if (-not [int]::TryParse($choice, [ref]$number) -or
                $number -lt 1 -or $number -gt $files.Count) {
                throw "목록에 있는 번호를 입력하세요."
            }
        }
        $zip = $files[$number - 1]

        $version = (Read-Host "릴리스 태그를 입력하세요 (예: v2.0.1)").Trim()
        Write-Host
        if (-not $version) { throw "릴리스 태그를 입력하지 않았습니다." }

        # 버전 번호 앞의 v는 생략 가능
        if ($version -match '^[0-9]') { $version = "v$version" }

        $repo = "ilsd7/UnfocusMute"
        $tagRef = "refs/tags/$version"
        $workflow = "$repo/.github/workflows/release.yml"

        $commitSha = gh api "repos/$repo/commits/$tagRef" --jq '.sha'  # 커밋 SHA만 추출
        if ($LASTEXITCODE -ne 0 -or
            $commitSha -isnot [string] -or
            $commitSha -notmatch '^[0-9a-f]{40}$') {
            throw "릴리스 태그에 해당하는 커밋 SHA를 가져오지 못했습니다."
        }

        $verifyArgs = @(
            '-R', $repo                           # 이 저장소의 증명만 허용
            '--source-ref', $tagRef               # 릴리스 태그와 일치하는지 확인
            '--source-digest', $commitSha         # 조회한 커밋 SHA와 일치하는지 확인
            '--signer-workflow', $workflow        # 지정한 워크플로가 서명했는지 확인
            '--deny-self-hosted-runners'          # 자체 호스팅 실행기에서 생성된 증명 제외
        )

        # gh는 진행 메시지도 표준 오류로 보내므로 종료 코드로 성공 여부 판단
        $details = & {
            $ErrorActionPreference = "Continue"
            gh attestation verify $zip.FullName @verifyArgs 2>&1
        }
        if ($LASTEXITCODE -ne 0) {
            throw "빌드 출처를 검증하지 못했습니다. $details"
        }

        "빌드 출처 검증 성공: $($zip.Name) ($version)"
        "검증된 커밋 SHA: $commitSha"
        "https://github.com/$repo/commit/$commitSha"
    }
} catch { Write-Error -Message $_.Exception.Message }
```

검증에 성공하면 커밋 SHA와 해당 커밋의 변경 내역을 볼 수 있는 GitHub 링크가 표시됩니다. 링크를 열고 `Browse files`를 선택하면 해당 시점의 전체 소스 코드와 두 워크플로, 빌드 스크립트를 확인할 수 있습니다.

그 소스 코드와 빌드 절차를 신뢰한다면 이 파일도 안심하고 사용할 수 있습니다.

</details>

<details>
<summary><strong>GitHub CLI 없이 체크섬만 비교하기</strong></summary>

빌드 출처를 검증할 때 ZIP 파일의 해시도 확인하므로, 검증에 성공했다면 체크섬을 따로 비교할 필요가 없습니다.

GitHub CLI 없이 파일의 무결성만 확인하려면 같은 릴리스에서 ZIP 파일과 `UnfocusMute-windows-x64.zip.sha256`을 내려받아 한 폴더에 저장하세요. 그 폴더에서 PowerShell을 열고 아래 스크립트 전체를 실행하세요.

```powershell
try {
    & {
        $ErrorActionPreference = "Stop"

        function Select-ReleaseFile($extension) {
            $files = @(Get-ChildItem -Path "*UnfocusMute*.$extension" -File -Force | Sort-Object Name)
            if ($files.Count -eq 0) {
                throw "이름에 UnfocusMute가 들어간 .$extension 파일을 현재 폴더에서 찾지 못했습니다."
            }
            if ($files.Count -eq 1) { return $files[0] }

            for ($i = 0; $i -lt $files.Count; $i++) {
                Write-Host "$($i + 1). $($files[$i].Name)"
            }
            $choice = Read-Host "사용할 .$extension 파일의 번호를 입력하세요"
            $number = 0
            if (-not [int]::TryParse($choice, [ref]$number) -or
                $number -lt 1 -or $number -gt $files.Count) {
                throw "목록에 있는 번호를 입력하세요."
            }
            return $files[$number - 1]
        }

        $zip = Select-ReleaseFile "zip"
        $checksumFile = Select-ReleaseFile "sha256"

        $checksum = Get-Content -LiteralPath $checksumFile.FullName -Raw
        $actualHash = (Get-FileHash -LiteralPath $zip.FullName -Algorithm SHA256).Hash

        # 해시와 원래 ZIP 파일명은 공백 두 칸으로 구분
        $expected = "$actualHash  UnfocusMute-windows-x64.zip"
        if (-not $actualHash -or -not $checksum -or
            -not $checksum.TrimEnd().Equals($expected, [StringComparison]::OrdinalIgnoreCase)) {
            throw "SHA-256 검증에 실패했습니다."
        }

        "SHA-256 검증 성공: $($zip.Name)"
        $actualHash
    }
} catch { Write-Error -Message $_.Exception.Message }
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

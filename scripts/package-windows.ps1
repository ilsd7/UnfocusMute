param(
    [string]$Target = "x86_64-pc-windows-msvc",
    [string]$ReleaseTag = ""
)

$ErrorActionPreference = "Stop"

$RepoRoot = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot "..")).ProviderPath
$CargoToml = Join-Path $RepoRoot "Cargo.toml"
$PackageSuffixByTarget = [System.Collections.Generic.Dictionary[string, string]]::new([System.StringComparer]::Ordinal)
$PackageSuffixByTarget.Add("x86_64-pc-windows-msvc", "windows-x64")
$PackageSuffixByTarget.Add("aarch64-pc-windows-msvc", "windows-arm64")
$PackageSuffixByTarget.Add("i686-pc-windows-msvc", "windows-x86")
if (-not $PackageSuffixByTarget.ContainsKey($Target)) {
    $SupportedTargets = ($PackageSuffixByTarget.Keys | Sort-Object) -join ", "
    throw "Unsupported package target $Target. Supported targets: $SupportedTargets."
}
$PackageSuffix = $PackageSuffixByTarget[$Target]

$Dist = Join-Path $RepoRoot "dist"
$PackageName = "UnfocusMute-$PackageSuffix"
$Zip = Join-Path $Dist "$PackageName.zip"
$ZipFileName = [System.IO.Path]::GetFileName($Zip)
$Checksum = Join-Path $Dist "$PackageName.zip.sha256"
$Utf8NoBom = [System.Text.UTF8Encoding]::new($false)

function Replace-PackageOutputs([string]$SourceZip, [string]$SourceChecksum) {
    $BackupId = [System.Guid]::NewGuid().ToString('N')
    $Outputs = @(
        @{ Name = 'ZIP'; Source = $SourceZip; Destination = $Zip },
        @{ Name = 'checksum'; Source = $SourceChecksum; Destination = $Checksum }
    )
    try {
        foreach ($Item in $Outputs) {
            if ([IO.File]::Exists($Item.Destination)) {
                $Backup = "$($Item.Destination).$BackupId.backup"
                [IO.File]::Move($Item.Destination, $Backup)
                $Item.Backup = $Backup
            }
        }
        foreach ($Item in $Outputs) {
            [IO.File]::Move($Item.Source, $Item.Destination)
            $Item.Installed = $true
        }
        # ReadAllText는 BOM을 건너뛰므로 체크섬 파일은 원본 바이트로 읽기
        $Actual = $Utf8NoBom.GetString([IO.File]::ReadAllBytes($Checksum))
        if (-not [string]::Equals($Actual, (Get-ZipChecksumLine $Zip), [StringComparison]::Ordinal)) {
            throw "Package checksum file does not match $ZipFileName"
        }
    }
    catch {
        $ReplaceError = $_
        $RollbackErrors = foreach ($Item in $Outputs) {
            try {
                if ($Item.Installed) {
                    [IO.File]::Delete($Item.Destination)
                }
                if ($Item.Backup) {
                    [IO.File]::Move($Item.Backup, $Item.Destination)
                }
            }
            catch {
                "$($Item.Name): $($_.Exception.Message)"
            }
        }
        if ($RollbackErrors) {
            throw "Package replacement failed: $($ReplaceError.Exception.Message). Rollback also failed: $($RollbackErrors -join '; ')"
        }
        throw $ReplaceError
    }

    foreach ($Item in $Outputs) {
        if ($Item.Backup) {
            Remove-Item -LiteralPath $Item.Backup -Force -ErrorAction SilentlyContinue
        }
    }
}

function Get-ZipChecksumLine([string]$SourceZip) {
    $Hash = (Get-FileHash -LiteralPath $SourceZip -Algorithm SHA256 -ErrorAction Stop).Hash.ToLowerInvariant()
    return "$Hash  $ZipFileName`n"
}

function New-PackageZip([System.Collections.IDictionary]$Files, [string]$DestinationPath) {
    # ZIP 내부 경로를 /로 통일하고 압축 수준을 직접 지정하려고 ZipArchive 사용
    Add-Type -AssemblyName System.IO.Compression
    Add-Type -AssemblyName System.IO.Compression.FileSystem

    $Compression = [System.IO.Compression.CompressionLevel]::Optimal
    if ([Enum]::IsDefined([System.IO.Compression.CompressionLevel], 'SmallestSize')) {
        $Compression = [System.IO.Compression.CompressionLevel]::SmallestSize
    }
    $Archive = [System.IO.Compression.ZipFile]::Open(
        $DestinationPath, [System.IO.Compression.ZipArchiveMode]::Create
    )
    try {
        foreach ($EntryName in $Files.Keys | Sort-Object) {
            $null = [System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile(
                $Archive, $Files[$EntryName], $EntryName, $Compression
            )
        }
    }
    finally {
        $Archive.Dispose()
    }
    $Archive = [System.IO.Compression.ZipFile]::OpenRead($DestinationPath)
    try {
        if ($Archive.Entries.Count -ne $Files.Count) {
            throw "Package ZIP contains an unexpected number of entries"
        }
        foreach ($EntryName in $Files.Keys) {
            $Entry = $Archive.GetEntry($EntryName)
            if (-not $Entry -or $Entry.Length -eq 0) {
                throw "Package ZIP entry $EntryName is missing or empty"
            }
        }
    }
    finally {
        $Archive.Dispose()
    }
}

function Build-PackageExecutable {
    param([string]$OutputDir, [string]$Cache)
    $BuildConfig = "build.build-dir='target'"
    $CacheConfig = $null
    try {
        $DefaultCache = Join-Path $RepoRoot 'target'
        if (-not [string]::Equals($Cache.TrimEnd('\'), $DefaultCache, [StringComparison]::OrdinalIgnoreCase)) {
            # 상대 경로는 설정 파일을 담은 폴더의 부모가 기준이라 캐시 경로의 중괄호가 Cargo 변수로 해석되지 않음
            $PackageCache = [IO.Directory]::CreateDirectory((Join-Path $Cache 'unfocusmute-package'))
            $CacheConfig = Join-Path $PackageCache.FullName ([IO.Path]::GetFileName($OutputDir) + '.toml')
            [IO.File]::WriteAllText($CacheConfig, "[build]`nbuild-dir = '$($PackageCache.Name)/{workspace-path-hash}'`n", $Utf8NoBom)
            $BuildConfig = $CacheConfig
        }
        # x64 배포본의 EXE 크기를 줄이기 위한 LLVM 패스 조합
        $Codegen = @()
        if ($Target -ceq 'x86_64-pc-windows-msvc') {
            $Codegen = @('--', '-C', 'passes=hotcoldsplit,iroutliner,mergefunc')
        }
        cargo rustc --bin unfocusmute --release --target $Target --locked --config $BuildConfig --target-dir $OutputDir @Codegen
        if ($LASTEXITCODE -ne 0) {
            throw "cargo rustc failed with exit code $LASTEXITCODE"
        }
    }
    finally {
        if ($CacheConfig) {
            [IO.File]::Delete($CacheConfig)
        }
    }
}

function Enter-PackageMutex {
    $Sha256 = [System.Security.Cryptography.SHA256]::Create()
    try {
        $Key = [BitConverter]::ToString($Sha256.ComputeHash($Utf8NoBom.GetBytes($Zip.ToUpperInvariant())))
    }
    finally {
        $Sha256.Dispose()
    }
    $Mutex = [System.Threading.Mutex]::new($false, "Global\UnfocusMute.Package.$Key")
    try {
        $null = $Mutex.WaitOne()
    }
    catch [System.Threading.AbandonedMutexException] {
        # 이 예외가 발생해도 뮤텍스는 이미 현재 스레드 소유
    }
    catch {
        $Mutex.Dispose()
        throw
    }
    return $Mutex
}

$Stage = $null
$PreviousEncoding = [Console]::OutputEncoding
Push-Location -LiteralPath $RepoRoot
try {
    [Console]::OutputEncoding = $Utf8NoBom
    $MetadataJson = cargo metadata --format-version 1 --no-deps --locked
    if ($LASTEXITCODE -ne 0) {
        throw "cargo metadata failed with exit code $LASTEXITCODE"
    }
    $Metadata = ConvertFrom-Json -InputObject $MetadataJson
    $Package = $Metadata.packages | Where-Object { [IO.Path]::GetFullPath($_.manifest_path) -eq $CargoToml }
    if (-not $Package) { throw "No Cargo package found for $CargoToml" }
    $Version = $Package.version
    $ExeFileName = "UnfocusMute-v$Version.exe"
    $ResolvedReleaseTag = $ReleaseTag
    if (-not $ResolvedReleaseTag -and $env:GITHUB_REF_TYPE -eq "tag") {
        $ResolvedReleaseTag = $env:GITHUB_REF_NAME
    }
    if ($ResolvedReleaseTag) {
        $ExpectedTag = "v$Version"
        if ($ResolvedReleaseTag -cne $ExpectedTag) {
            throw "Release tag $ResolvedReleaseTag does not match Cargo.toml version $Version. Expected $ExpectedTag."
        }
    }

    New-Item -ItemType Directory -Force -Path $Dist | Out-Null
    $Stage = New-Item -ItemType Directory -Path (Join-Path $Dist ".package-$([Guid]::NewGuid().ToString('N'))")
    Build-PackageExecutable $Stage.FullName ([IO.Path]::GetFullPath($Metadata.build_directory))
    $TempZip = Join-Path $Stage.FullName $ZipFileName
    $TempChecksum = "$TempZip.sha256"
    $Files = @{
        "$PackageName/$ExeFileName" = Join-Path $Stage.FullName "$Target\release\unfocusmute.exe"
        "$PackageName/LICENSE" = Join-Path $RepoRoot "LICENSE"
        "$PackageName/THIRD_PARTY_NOTICES.md" = Join-Path $RepoRoot "THIRD_PARTY_NOTICES.md"
    }
    New-PackageZip $Files $TempZip
    [System.IO.File]::WriteAllText($TempChecksum, (Get-ZipChecksumLine $TempZip), $Utf8NoBom)

    $PackageMutex = Enter-PackageMutex
    try {
        Replace-PackageOutputs $TempZip $TempChecksum
    }
    catch {
        throw "Could not replace package outputs. Close File Explorer preview, archive tools, or any process using the existing ZIP/checksum, then try again. Original error: $($_.Exception.Message)"
    }
    finally {
        $PackageMutex.ReleaseMutex()
        $PackageMutex.Dispose()
    }

    Write-Host "Created $Zip"
    Write-Host "Created $Checksum"
}
finally {
    [Console]::OutputEncoding = $PreviousEncoding
    Pop-Location
    if ($Stage -and $Stage.Parent.FullName -eq $Dist -and -not ($Stage.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        Remove-Item -LiteralPath $Stage.FullName -Recurse -Force
    }
}

# Dock Pulse 一键本地打包脚本（编译静态 CRT 单文件 + 校验体积 + 生成绿色便携 ZIP 与 SHA256）
param(
    [string]$Version = "v0.1.0"
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root

try {
    # 兼容新装 Rust 尚未刷新系统 PATH 的终端会话
    if (Test-Path "$env:USERPROFILE\.cargo\bin") {
        $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
    }

    Write-Host "[1/4] 运行全量单元测试..." -ForegroundColor Cyan
    cargo test
    if ($LASTEXITCODE -ne 0) { throw "单元测试未通过" }

    Write-Host "[2/4] 编译静态 CRT 零运行库单文件 Release..." -ForegroundColor Cyan
    cargo build --release --target x86_64-pc-windows-msvc
    if ($LASTEXITCODE -ne 0) { throw "Release 编译失败" }

    $exe = Join-Path $root "target\x86_64-pc-windows-msvc\release\dock-pulse.exe"
    $kb = [math]::Round((Get-Item $exe).Length / 1KB, 1)
    $mb = [math]::Round((Get-Item $exe).Length / 1MB, 3)
    Write-Host "[3/4] 单文件体积核验: $kb KB ($mb MB)" -ForegroundColor Green
    if ($mb -ge 2.0) { throw "体积超出 2 MB 阈值: $mb MB" }

    $outDir = Join-Path $root "dist"
    New-Item -ItemType Directory -Force $outDir | Out-Null

    $zipName = "dock-pulse-$Version-win64-portable.zip"
    $zipPath = Join-Path $outDir $zipName
    Compress-Archive -Force -Path $exe, (Join-Path $root "README.md"), (Join-Path $root "LICENSE") -DestinationPath $zipPath

    $hash = (Get-FileHash $zipPath -Algorithm SHA256).Hash
    "$hash  $zipName" | Out-File -Encoding utf8 "$zipPath.sha256"

    Write-Host "[4/4] 打包完成: $zipPath" -ForegroundColor Green
    Write-Host "      SHA256 : $hash"
}
finally {
    Pop-Location
}

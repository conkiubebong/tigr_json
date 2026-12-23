# tigr_json tests. Needs the DaoMai compiler and tigr_bytesutil (hexcodec) for the test kit.
#   powershell -ExecutionPolicy Bypass -File tests\run_tests.ps1 [-Daomai PATH] [-BytesUtil DIR]
# Build output goes to a temporary folder; the exit code is 0 only when every test passes.
param(
    [string]$Daomai = "daomai",
    [string]$BytesUtil = ""
)
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$root = Split-Path -Parent $here
if ($BytesUtil -eq "") { $BytesUtil = Join-Path (Split-Path -Parent $root) "tigr_bytesutil" }
# Only the tests need tigr_bytesutil, so it is not a module dependency: fetch it when it is not beside the checkout.
if (-not (Test-Path $BytesUtil)) {
    $BytesUtil = Join-Path ([IO.Path]::GetTempPath()) "tigr_json-testdep-bytesutil"
    if (-not (Test-Path $BytesUtil)) {
        git clone --quiet --depth 1 --branch v0.2.0 https://github.com/conkiubebong/tigr_bytesutil.git $BytesUtil
        if ($LASTEXITCODE -ne 0) { Write-Host "cannot fetch tigr_bytesutil"; exit 1 }
    }
}
$out = Join-Path ([IO.Path]::GetTempPath()) "tigr_json-tests"
New-Item -ItemType Directory -Force $out | Out-Null
$paths = @("--path", $root, "--path", $here)
if ($BytesUtil -ne "") { $paths += @("--path", $BytesUtil) }
$failed = $false
foreach ($t in @("test_json_value", "test_f32")) {
    $exe = Join-Path $out "$t.exe"
    & $Daomai build (Join-Path $here "$t.tg") -o $exe @paths
    if ($LASTEXITCODE -ne 0) { $failed = $true; continue }
    & $exe $here
    if ($LASTEXITCODE -ne 0) { $failed = $true }
}
if ($failed) { Write-Host "RESULT: FAIL"; exit 1 }
Write-Host "RESULT: PASS"
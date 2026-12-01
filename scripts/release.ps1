param(
    [string]$Root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
)

$resource = Join-Path $Root 'resources/gp_net35.exe'
$hashFile = "$resource.sha256"

if (-not (Test-Path $resource)) {
    Write-Error "缺少资源文件：$resource"
    exit 1
}
if (-not (Test-Path $hashFile)) {
    Write-Error "缺少哈希文件：$hashFile；请用 (Get-FileHash -Algorithm SHA256 -Path '$resource').Hash 生成后写入"
    exit 1
}

$expected = (Get-Content -Path $hashFile -TotalCount 1).Trim()
if ($expected -notmatch '^[0-9A-Fa-f]{64}$') {
    Write-Error "哈希文件格式不正确（需要 64 位十六进制）：$hashFile"
    exit 1
}

$actual = (Get-FileHash -Algorithm SHA256 -Path $resource).Hash
if ($actual -ne $expected) {
    Write-Error "资源哈希不匹配：期望 $expected，实际 $actual"
    exit 1
}

Write-Output 'release: ok'
exit 0

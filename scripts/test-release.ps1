$ErrorActionPreference = 'Stop'
$root = Join-Path $env:TEMP ("os-easy-release-test-" + [guid]::NewGuid().ToString('N'))
$resourceDir = Join-Path $root 'resources'
New-Item -ItemType Directory -Path $resourceDir -Force | Out-Null
$resource = Join-Path $resourceDir 'gp_net35.exe'
$hashFile = "$resource.sha256"
[System.IO.File]::WriteAllBytes($resource, [System.Text.Encoding]::ASCII.GetBytes('fake-resource'))
$hash = (Get-FileHash -Algorithm SHA256 -Path $resource).Hash
$release = Join-Path $PSScriptRoot 'release.ps1'

function Invoke-Release {
    $previous = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        & $release -Root $root 2>&1 | Out-Null
        return $LASTEXITCODE
    }
    finally {
        $ErrorActionPreference = $previous
    }
}

[System.IO.File]::WriteAllText($hashFile, $hash)
$good = Invoke-Release
if ($good -ne 0) { throw "expected exit 0 for matching hash, got $good" }

[System.IO.File]::WriteAllText($hashFile, '0000000000000000000000000000000000000000000000000000000000000000')
$bad = Invoke-Release
if ($bad -ne 1) { throw "expected exit 1 for mismatched hash, got $bad" }

Remove-Item $hashFile
$missing = Invoke-Release
if ($missing -ne 1) { throw "expected exit 1 for missing hash file, got $missing" }

Remove-Item -Recurse -Force $root
Write-Output 'test-release: ok'
exit 0

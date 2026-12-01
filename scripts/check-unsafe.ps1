# 守门脚本：unsafe 只允许出现在 crates/toolbox-sys/ 下。
$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$violations = @()

Get-ChildItem -Path $root -Recurse -File -Filter '*.rs' | ForEach-Object {
    $full = $_.FullName
    if ($full -match '\\(target|\.git|\.superpowers)\\') { return }

    $rel = $full.Substring($root.Length + 1).Replace('\', '/')
    if ($rel -like 'crates/toolbox-sys/*') { return }

    $text = [System.IO.File]::ReadAllText($full)
    # 注释与 crate 级属性（forbid/deny 中会提到 unsafe）不算代码里的 unsafe。
    $text = [regex]::Replace($text, '(?m)^\s*//.*$', '')
    $text = [regex]::Replace($text, '(?m)^\s*#!\[.*$', '')

    if ($text -match '\bunsafe\b') { $violations += $rel }
}

if ($violations.Count -gt 0) {
    Write-Error "unsafe 出现在 toolbox-sys 之外：$($violations -join ', ')"
    exit 1
}

Write-Output 'check-unsafe: ok'
exit 0

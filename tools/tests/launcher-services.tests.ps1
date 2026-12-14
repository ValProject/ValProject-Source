param([string]$Launcher=(Join-Path $PSScriptRoot '../../release/jaxe.ps1'))
$ErrorActionPreference='Stop'
. $Launcher -CoreOnly -NoGui
. (Join-Path (Split-Path $Launcher) 'launcher-services.ps1')
function Assert($condition,$text){if(-not $condition){throw $text}}
$testRoot=Join-Path $env:TEMP ('valmod-services-test-'+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force $testRoot | Out-Null
try {
    $Root=$testRoot;$Bin=Join-Path $Root 'bin';$Exe=Join-Path $Bin 'jaxe.exe';$Cache=Join-Path $Root 'cache';$Ini=Join-Path $Root 'jaxe.ini'
    Set-Content (Join-Path $Root 'version.txt') 'test'
    $s=[ordered]@{};foreach($key in $Defaults.Keys){$s[$key]=$Defaults[$key]};$s.RendererMode='Performance';$s.AntiLag='On'
    foreach($case in @(@{Gpu='AMD Radeon RX 9070 XT';Gen='RDNA4';Expected='AMD'},@{Gpu='NVIDIA GeForce RTX 5080';Gen='Other';Expected='NVIDIA'},@{Gpu='NVIDIA GeForce GTX 1660';Gen='Other';Expected='NVIDIA'},@{Gpu='Intel Arc A770';Gen='Other';Expected='Intel'})){
        $hw=[pscustomobject]@{Gpu=$case.Gpu;Gen=$case.Gen;VramGB=16;RamGB=32;Threads=16}
        Assert ((Get-GpuVendor $hw) -eq $case.Expected) 'Vendor classification'
        $launch=Get-Launch $hw $s;$auto=Get-AutoSettings $hw
        if($case.Expected -eq 'AMD'){Assert ($launch.Env.JAXE_ANTILAG2 -eq 1) 'AMD Anti-Lag'}else{Assert (-not $launch.Env.Contains('JAXE_ANTILAG2')) 'Non-AMD must not load Anti-Lag';Assert ($auto.Set.AntiLag -eq 'Off') 'Safe non-AMD automatic profile'}
        Assert ($launch.Env.JAXE_UPSCALER -eq 'fsr') 'Common upscaler path'
    }
    'PASS: AMD, RTX, GTX and Intel profiles use the common renderer and only AMD enables Anti-Lag.'
    $complete=Join-Path $testRoot 'games/complete';$missing=Join-Path $testRoot 'games/missing'
    foreach($dir in $complete,$missing){New-Item -ItemType Directory -Force $dir|Out-Null;Set-Content (Join-Path $dir 'MicrosoftGame.Config') '<Game><Executable Name="test.exe"/><TitleId>ABCD</TitleId></Game>'}
    Set-Content (Join-Path $complete 'test.exe') 'test'
    $scan=Find-LocalInstallations (Join-Path $testRoot 'games')
    Assert ($scan.candidates.Count -eq 2) 'All local candidates'
    Assert (@($scan.candidates|Where-Object complete).Count -eq 1) 'Missing executable classification'
    Assert ($scan.scanned -le 800 -and $scan.elapsedSeconds -lt 7) 'Bounded discovery'
    'PASS: bounded local discovery detects both complete and incomplete folders without downloading or copying files.'
    $s.GameDir=$complete;$hw=[pscustomobject]@{Gpu='NVIDIA GeForce RTX 5080';Gen='Other';VramGB=16;RamGB=32;Threads=16}
    $before=Get-ChildItem -LiteralPath $testRoot -Recurse -File | Measure-Object
    $report=Get-InstallationDiagnostic $hw $s
    Assert ($report.checks.Count -eq 8) 'Eight diagnostic checks'
    Assert (-not $report.ready) 'Missing engine and DirectX are reported'
    Assert ($report.vendor -eq 'NVIDIA') 'Diagnostic vendor'
    Assert (-not $report.environment.Contains('JAXE_ANTILAG2')) 'Diagnostic reflects effective configuration'
    Assert ((Get-ChildItem -LiteralPath $testRoot -Recurse -File | Measure-Object).Count -eq $before.Count) 'Read-only diagnostic'
    'PASS: diagnostics report missing components and effective GPU settings without altering the installation.'
} finally {
    $resolved=[IO.Path]::GetFullPath($testRoot)
    if($resolved.StartsWith([IO.Path]::GetFullPath($env:TEMP)+'\',[StringComparison]::OrdinalIgnoreCase) -and (Split-Path $resolved -Leaf) -like 'valmod-services-test-*'){Remove-Item -LiteralPath $resolved -Recurse -Force}
}

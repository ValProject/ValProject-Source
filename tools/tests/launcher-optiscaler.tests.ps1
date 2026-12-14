param([string]$Launcher = (Join-Path $PSScriptRoot '../../release/jaxe.ps1'))
$ErrorActionPreference = 'Stop'
Import-Module Microsoft.PowerShell.Utility
$tokens = $null; $parseErrors = $null
$ast = [System.Management.Automation.Language.Parser]::ParseFile((Resolve-Path $Launcher), [ref]$tokens, [ref]$parseErrors)
if ($parseErrors.Count) { throw ($parseErrors | Out-String) }
$names = 'Get-Sha256', 'Set-OptiScaler', 'Disable-LayerFrameGeneration', 'Set-FrameGenKey'
foreach ($fn in $ast.FindAll({ param($n) $n -is [System.Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -in $names }, $true)) {
    . ([scriptblock]::Create($fn.Extent.Text))
}
function Assert-True($ok, $message) { if (-not $ok) { throw $message } }
function Show-Msg { 'OK' }  
$testRoot = Join-Path ([IO.Path]::GetTempPath()) ('jaxe-opti-test-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $testRoot | Out-Null
try {
    $Root = $testRoot; $Bin = Join-Path $Root 'bin'; $src = Join-Path $Root 'optiscaler'
    New-Item -ItemType Directory -Path $Bin, $src | Out-Null
    $dll = Join-Path $Bin 'winmm.dll'; $ini = Join-Path $Bin 'OptiScaler.ini'; $mark = Join-Path $Bin 'OptiScaler.jaxe'
    Set-Content -LiteralPath (Join-Path $src 'OptiScaler.dll') 'managed-library-sentinel'
    Set-Content -LiteralPath (Join-Path $src 'OptiScaler.ini') @('[FrameGen]', 'Enabled=false', 'FGInput=auto', 'FGOutput=auto')
    Copy-Item -LiteralPath (Join-Path $src 'OptiScaler.dll') $dll
    Set-Content -LiteralPath $ini '[FrameGen]'
    Set-Content -LiteralPath $mark (Get-Sha256 $ini)
    Add-Content -LiteralPath $ini 'FGInput=external-custom-setup'
    $beforeIni = Get-Sha256 $ini; $beforeDll = Get-Sha256 $dll; $beforeMark = Get-Sha256 $mark
    $opti = [pscustomobject]@{ Count = 4; Mode = 'xefg'; Upscaler = 'fsr'; Fsr31 = $false }
    Assert-True (-not (Set-OptiScaler $opti)) 'an edited configuration must be refused'
    Assert-True $script:OwnOpti 'edited config must be recognized as external'
    Assert-True ((Get-Sha256 $ini) -eq $beforeIni -and (Get-Sha256 $dll) -eq $beforeDll -and (Get-Sha256 $mark) -eq $beforeMark) 'edited files and marker must stay unchanged'
    Assert-True (-not (Set-OptiScaler $null)) 'Off must also preserve external files'
    Assert-True ((Get-Sha256 $ini) -eq $beforeIni -and (Get-Sha256 $dll) -eq $beforeDll) 'Off must preserve external pair'
    Write-Output 'PASS: edited INI is protected even with a stale marker, with frame generation On and Off.'

    Set-Content -LiteralPath $mark (Get-Sha256 $ini)
    Set-Content -LiteralPath $dll 'external-replacement-library'
    $beforeDll = Get-Sha256 $dll
    [void](Set-OptiScaler $opti)
    Assert-True ($script:OwnOpti -and (Get-Sha256 $dll) -eq $beforeDll) 'replacement library must not be overwritten'
    [void](Set-OptiScaler $null)
    Assert-True ((Test-Path -LiteralPath $dll) -and (Test-Path -LiteralPath $ini)) 'replacement library must not be deleted'
    Write-Output 'PASS: an external DLL is protected even if the managed INI hash still matches.'

    Copy-Item -LiteralPath (Join-Path $src 'OptiScaler.dll') $dll -Force
    Set-Content -LiteralPath $mark (Get-Sha256 $ini)
    [void](Set-OptiScaler $null)
    Assert-True (-not (Test-Path -LiteralPath $dll) -and -not (Test-Path -LiteralPath $ini) -and -not (Test-Path -LiteralPath $mark)) 'unchanged managed files may be removed when Off'
    Write-Output 'PASS: Off still removes the unchanged pair owned by the launcher.'

    foreach ($generator in 'fsr', 'dlss', 'xess') {
        $launch = [pscustomobject]@{ Env = [ordered]@{ JAXE_FRAME_GENERATION = '2x'; JAXE_FRAME_GENERATOR = $generator; JAXE_XESS_FG = '4'; JAXE_XESS_FG_UNCAPPED = '1'; JAXE_UPSCALER = 'fsr' }; Game = @{ frame_generation = '2x'; frame_gen = 'xess 2x' }; Opti = $opti }
        Disable-LayerFrameGeneration $launch
        Set-FrameGenKey $launch
        Assert-True ($launch.Game.frame_generation -eq 'off' -and $launch.Game.frame_gen -eq 'off' -and $null -eq $launch.Opti) 'both frame generation settings must be Off'
        Assert-True ($launch.Env.Count -eq 1 -and $launch.Env.JAXE_UPSCALER -eq 'fsr') 'all layer generation variables must be removed while keeping the upscaler'
    }
    Write-Output 'PASS: external OptiScaler disables conflicting layer FSR/DLSS/XeSS generation and keeps upscaling.'
} finally {
    $resolvedTest = [IO.Path]::GetFullPath($testRoot)
    $tempBase = [IO.Path]::GetFullPath([IO.Path]::GetTempPath()).TrimEnd('\') + '\'
    if (-not $resolvedTest.StartsWith($tempBase, [StringComparison]::OrdinalIgnoreCase) -or (Split-Path $resolvedTest -Leaf) -notlike 'jaxe-opti-test-*') { throw 'Unexpected test cleanup path' }
    Remove-Item -LiteralPath $resolvedTest -Recurse -Force
}

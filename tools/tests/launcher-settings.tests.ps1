param([string]$Launcher = (Join-Path $PSScriptRoot '../../release/jaxe.ps1'))
$ErrorActionPreference = 'Stop'

$tokens = $null; $parseErrors = $null
$ast = [System.Management.Automation.Language.Parser]::ParseFile((Resolve-Path $Launcher), [ref]$tokens, [ref]$parseErrors)
if ($parseErrors.Count) { throw ($parseErrors | Out-String) }
$names = @('Get-GpuVendor', 'Get-SessionSettings', 'Get-StateRoot', 'Get-DataRoot', 'Remove-Star', 'Get-DetailPick', 'Get-Profile', 'Get-ThemeHex', 'Get-Launch', 'Get-UltrawideSize',
    'Get-GameDisplay', 'Get-GameResolution', 'Get-GameUltrawide', 'Get-GameQuality', 'Get-GameFsrVersion',
    'Set-FrameGenKey', 'Sync-FromGameNow', 'Set-GameSettings', 'Save-Settings')
$functions = $ast.FindAll({ param($n) $n -is [System.Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -in $names }, $true)
foreach ($fn in $functions) { . ([scriptblock]::Create($fn.Extent.Text)) }
$variables = @('Defaults', 'Star', 'DetailChoices', 'GameKeys', 'HighGame', 'LowGame', 'UltraGame',
    'LinkedQuality', 'LinkedFsr', 'LinkedFrameGen', 'LinkedRes', 'LinkedUw', 'LinkedDisplay', 'LinkedRate', 'LinkedAntiLag')
foreach ($stmt in $ast.EndBlock.Statements) {
    if ($stmt -is [System.Management.Automation.Language.AssignmentStatementAst] -and $stmt.Left.Extent.Text.TrimStart('$') -in $variables) {
        . ([scriptblock]::Create($stmt.Extent.Text))
    }
}
function Assert-Equal($actual, $expected, $message) {
    if ($actual -cne $expected) { throw "$message : expected '$expected', got '$actual'" }
}

$testRoot = Join-Path ([IO.Path]::GetTempPath()) ('jaxe-settings-test-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $testRoot | Out-Null
try {
    $Root = $testRoot; $Ini = Join-Path $Root 'jaxe.ini'; $TitleId = 'TEST'
    $hw = [pscustomobject]@{ Gen = 'RDNA2'; VramGB = 12; RamGB = 32; Threads = 12 }
    $boxes = $null; $choices = $null  
    $s = [ordered]@{}; foreach ($k in $Defaults.Keys) { $s[$k] = $Defaults[$k] }
    $s.Profile = 'Low end'
    [IO.File]::WriteAllText((Join-Path $Root 'version.txt'), 'test')
    $dir = Join-Path $Root "save-slots\Story\1\$TitleId"
    $file = Join-Path $dir 'settings.ini'
    function Change-InGame($key, $value) {
        $text = [IO.File]::ReadAllText($file)
        $text = [regex]::Replace($text, "(?m)^$key\s*=.*$", "$key = $value")
        [IO.File]::WriteAllText($file, $text)
    }

    Set-GameSettings (Get-Launch $hw $s).Game
    Change-InGame 'reflection_quality' 'medium'
    Change-InGame 'texture_streaming_quality' 'ultra'
    Change-InGame 'upscaler_mode' 'ultra quality'
    Assert-Equal (Sync-FromGameNow) $true 'imports changes when the launcher regains focus'
    Assert-Equal (Remove-Star $s.D_reflection_quality) 'medium' 'reflection pick'
    Assert-Equal (Remove-Star $s.D_texture_streaming_quality) 'ultra' 'starred texture pick'
    Assert-Equal $s.UpscaleQuality 'Ultra Quality' 'existing shared quality setting'
    $launch = Get-Launch $hw $s
    Set-GameSettings $launch.Game
    Assert-Equal $launch.Game.reflection_quality 'medium' 'next Play retains reflections'
    Assert-Equal $launch.Game.texture_streaming_quality 'ultra' 'next Play retains textures'
    Assert-Equal (Sync-FromGameNow) $false 'unchanged settings do not resave'
    Write-Output 'PASS: F10 Detail and graphics changes synchronize and survive the next Play without GUI registries.'

    Change-InGame 'reflection_quality' 'high'
    $s.D_reflection_quality = 'low'  
    [void](Sync-FromGameNow)
    $launch = Get-Launch $hw $s; Set-GameSettings $launch.Game
    Assert-Equal $launch.Game.reflection_quality 'low' 'launcher conflict precedence'
    Write-Output 'PASS: a new launcher pick wins over an older in-game change.'

    Change-InGame 'reflection_quality' 'ultra'
    $launch = Get-Launch $hw $s
    Set-GameSettings $launch.Game  
    Assert-Equal $launch.Game.reflection_quality 'ultra' 'headless preservation at write'
    Assert-Equal (Remove-Star $s.D_reflection_quality) 'ultra' 'headless stored pick'
    Change-InGame 'reflection_quality' 'default ; use the title default'
    Assert-Equal (Sync-FromGameNow) $true 'imports default with inline comment'
    Assert-Equal $s.D_reflection_quality 'Game' 'default maps to Game, independently of the profile'
    Set-GameSettings (Get-Launch $hw $s).Game
    Assert-Equal (Get-Launch $hw $s).Game.reflection_quality 'default' 'title default survives Low end profile'
    Write-Output 'PASS: direct headless writes preserve changes; default and comments parse correctly.'

    Change-InGame 'reflection_quality' 'invalid-quality'
    Assert-Equal (Sync-FromGameNow) $false 'invalid values are ignored'
    Assert-Equal $s.D_reflection_quality 'Game' 'invalid value does not change the pick'
    Write-Output 'PASS: unsupported values do not enter launcher settings.'

    Change-InGame 'upscaler_sharpening' '1'
    Change-InGame 'exposure' '+0.5'
    Assert-Equal (Sync-FromGameNow) $true 'numeric Detail changes'
    Assert-Equal $s.D_upscaler_sharpening '1.0' '1 matches the existing 1.0 slider choice'
    Assert-Equal $s.D_exposure '+0.5' 'exposure synchronizes before it has been set in the launcher'
    Set-GameSettings (Get-Launch $hw $s).Game
    $s.D_exposure = 'Profile'
    $launch = Get-Launch $hw $s; Set-GameSettings $launch.Game
    Assert-Equal $launch.Game.exposure 'default' 'Profile clears an explicit exposure override'
    Assert-Equal (Get-DetailPick 'D_upscaler_sharpening' '999999999999999999999999999999999999999') $null 'out of range numbers are ignored'
    Write-Output 'PASS: numeric serialization round-trips and exposure can return to the profile default.'

    $rows = $ast.FindAll({ param($n) $n -is [System.Management.Automation.Language.CommandAst] -and $n.GetCommandName() -in 'Add-Choice', 'Add-Slider' }, $true)
    foreach ($key in $DetailChoices.Keys) {
        $row = @($rows | Where-Object { $_.CommandElements.Count -ge 5 -and $_.CommandElements[3].Extent.Text -eq "'$key'" })
        Assert-Equal $row.Count 1 "one GUI row for $key"
        Assert-Equal $row[0].CommandElements[4].Extent.Text "`$DetailChoices['$key']" "shared catalog for $key"
    }
    Write-Output "PASS: all $($DetailChoices.Count) Detail controls share the GUI/headless catalog; launcher parses successfully."
} finally {
    $resolvedTest = [IO.Path]::GetFullPath($testRoot)
    $tempBase = [IO.Path]::GetFullPath([IO.Path]::GetTempPath()).TrimEnd('\') + '\'
    if (-not $resolvedTest.StartsWith($tempBase, [StringComparison]::OrdinalIgnoreCase) -or
        (Split-Path $resolvedTest -Leaf) -notlike 'jaxe-settings-test-*') { throw 'Unexpected test cleanup path' }
    Remove-Item -LiteralPath $resolvedTest -Recurse -Force
}

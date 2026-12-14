param([string]$Launcher=(Join-Path $PSScriptRoot '../../release/jaxe.ps1'))
$ErrorActionPreference='Stop'
. $Launcher -CoreOnly -NoGui
$testRoot=Join-Path $env:TEMP ('valproject-sessions-test-'+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory $testRoot | Out-Null
function Assert($condition,$text){if(-not $condition){throw $text}}
try {
    $Root=$testRoot;$Ini=Join-Path $Root 'jaxe.ini';$Bin=Join-Path $Root 'bin';$Exe=Join-Path $Bin 'jaxe.exe';$Cache=Join-Path $Root 'cache';$TitleId='TEST';$GameExeName='fake.exe'
    Set-Content (Join-Path $Root 'version.txt') 'test'
    $s=[ordered]@{};foreach($key in $Defaults.Keys){$s[$key]=$Defaults[$key]}
    $s.GameDir=Join-Path $Root 'game';$hw=[pscustomobject]@{Gpu='Test GPU';Gen='RDNA4';VramGB=16;RamGB=32;Threads=16}
    $s.Extra='JAXE_DATA_DIR=story-override;JAXE_NO_MODS=0'
    $s.Mods='On';$s.ModMenu='On';$s.Kerosene='On';$s.Multiplayer='On'
    $l=Get-Launch $hw $s
    Assert ($l.Env.JAXE_NO_MODS -eq '1') 'Story must disable mod DLLs even with stale toggles/Extra'
    Assert ($l.Env.VALPROJECT_MONEY -eq '0') 'Story money must be off'
    Assert ($l.Env.JAXE_DATA_DIR -eq (Join-Path $Root 'save-slots/Story/1')) 'Story data ownership'
    Assert ($s.ModMenu -eq 'On') 'Read-only preview must not mutate settings'
    'PASS: story session overrides stale mod toggles and Extra; preview has no side effects.'
    $script:imports=0
    function Import-SaveFrom { $script:imports++ }
    New-Item -ItemType Directory -Force (Join-Path $Root 'saves') | Out-Null
    Set-Content (Join-Path $Root 'saves/fixture.zip') 'not imported in story'
    Install-BundledSave
    Assert ($script:imports -eq 0) 'Story must never import a bundled save'
    $s.SessionMode='Modded';Install-BundledSave
    Assert ($script:imports -eq 1) 'Bundled save is reserved for modded sessions'
    'PASS: Story refuses bundled advanced saves even with no existing progress; Modded retains opt-in preset compatibility.'
    $s.SessionMode='Modded';$s.SandboxGod='On';$s.SandboxAmmo='On';$l=Get-Launch $hw $s
    Assert (-not $l.Env.Contains('JAXE_NO_MODS')) 'Modded must load mods'
    Assert ($l.Env.JAXE_DATA_DIR -eq (Join-Path $Root 'save-slots/Modded/1')) 'Modded data ownership'
    foreach($key in 'VALPROJECT_MODDED','VALPROJECT_MONEY','VALPROJECT_GOD','VALPROJECT_AMMO'){Assert ($l.Env[$key] -eq '1') $key}
    Assert ((Get-SessionSettings $s).Multiplayer -eq 'Off') 'Sandbox must stay solo'
    $s.SandboxMoney='Off';Assert ((Get-Launch $hw $s).Env.VALPROJECT_MONEY -eq '0') 'Money toggle must work';$s.SandboxMoney='On'
    'PASS: modded session enables the real menu/presets, forces solo, and owns its data directory.'
    $story=Join-Path $Root 'save-slots/Story/1/TEST';$progress=Join-Path $story 'saves/SARC0000~test/Player'
    New-Item -ItemType Directory -Force $progress,(Join-Path $story 'storage') | Out-Null
    Set-Content (Join-Path $progress 'save.bin') 'original-story'
    Set-Content (Join-Path $story 'storage/profile.bin') 'profile'
    Set-Content (Join-Path $story 'settings.ini') '[untested]'
    $hash=(Get-FileHash (Join-Path $progress 'save.bin')).Hash
    Initialize-SaveProfile $s
    $modded=Join-Path (Get-DataRoot) $TitleId
    $moddedSave=Join-Path $modded 'saves/SARC0000~test/Player/save.bin'
    Assert (-not (Test-Path -LiteralPath $moddedSave)) 'New Modded slot must not clone Story progress';New-Item -ItemType Directory -Force (Split-Path $moddedSave)|Out-Null
    Set-Content $moddedSave 'modded-progress';Initialize-SaveProfile $s
    Assert ((Get-Content $moddedSave -Raw).Trim() -eq 'modded-progress') 'Relaunch must retain modded progress'
    Assert ((Get-FileHash (Join-Path $progress 'save.bin')).Hash -eq $hash) 'Original story must be unchanged'
    Set-GameSettings (Get-Launch $hw $s).Game
    Assert ((Get-Content (Join-Path $story 'settings.ini') -Raw).Trim() -eq '[untested]') 'Modded settings must not write story'
    'PASS: new modded slot starts empty; repeated launches and settings writes preserve story and modded saves.'
    function Test-Ready { $true };function Remove-OldMods {};function Get-Agility { $true };function Initialize-Cache {};function Install-BundledSave {};function Sync-FromGame { $false }
    function Get-PnpDevice { @() };function Set-OptiScaler { $true };function Set-FrameGenKey {};function Set-Sixm { $script:sixm=$args[0] };function Set-Kerosene { $script:kero=$args[0];$true }
    function Get-ViseInfo { 'VISE test' };function Set-Vise { $script:vise=$args[0];$true }
    function Start-Process { [pscustomobject]@{Id=-1;Data=$env:JAXE_DATA_DIR;Money=$env:VALPROJECT_MONEY;Mods=$env:JAXE_NO_MODS} }
    $s.Kerosene='Off';$launch=Start-Game $s $hw
    Assert ($launch.Data -eq (Join-Path $Root 'save-slots/Modded/1')) 'Spawn must receive modded data'
    Assert ($launch.Money -eq '1' -and $vise -and -not $sixm) 'Spawn must receive sandbox preset and solo menu'
    $s.SessionMode='Story';$launch=Start-Game $s $hw
    Assert ($launch.Data -eq (Join-Path $Root 'save-slots/Story/1')) 'Story spawn must receive story data'
    Assert ($launch.Money -eq '0' -and $launch.Mods -eq '1' -and -not $vise -and -not $kero -and -not $sixm) 'Story must unload every managed mod'
    Assert ((Get-FileHash (Join-Path $progress 'save.bin')).Hash -eq $hash) 'Story launch must preserve original progress'
    'PASS: real Start-Game routing forwards separate roots/presets and disables all managed mods on return to story (spawn mocked).'
    function Set-Vise { $false };$s.SessionMode='Modded';$failed=$false
    try { Start-Game $s $hw | Out-Null } catch { $failed=$true }
    Assert $failed 'A missing mod menu must fail explicitly instead of pretending sandbox started'
    'PASS: missing VISE stops a modded launch before starting the game.'
} finally {
    $resolved=[IO.Path]::GetFullPath($testRoot)
    if($resolved.StartsWith([IO.Path]::GetFullPath($env:TEMP)+'\',[StringComparison]::OrdinalIgnoreCase) -and (Split-Path $resolved -Leaf) -like 'valproject-sessions-test-*'){Remove-Item -LiteralPath $resolved -Recurse -Force}
}

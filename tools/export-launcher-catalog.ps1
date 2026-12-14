param([string]$Release=(Join-Path $PSScriptRoot '../release'))
$ErrorActionPreference='Stop'
. (Join-Path $Release 'jaxe.ps1') -CoreOnly -NoGui
$tokens=$null;$errors=$null
$ast=[System.Management.Automation.Language.Parser]::ParseFile((Join-Path $Release 'jaxe.ps1'),[ref]$tokens,[ref]$errors)
if($errors.Count){throw 'Invalid launcher source.'}
$translations=Get-Content -LiteralPath (Join-Path $PSScriptRoot '../launcher/src/catalog.json') -Raw -Encoding UTF8|ConvertFrom-Json
$copy=@{};$valueLabels=@{}
foreach($entry in $translations){$copy[$entry.key]=@($entry.label,$entry.description);foreach($option in $entry.options){$valueLabels[(Remove-Star $option.value)]=$option.label}}
function Get-UiValueLabel($value){$plain=Remove-Star $value;if($valueLabels.ContainsKey($plain)){return $valueLabels[$plain]};return $plain}
$catalog=@()
foreach($command in $ast.FindAll({param($n) $n -is [System.Management.Automation.Language.CommandAst] -and $n.GetCommandName() -in 'Add-Choice','Add-Slider'},$true)) {
    $parts=$command.CommandElements;$key=$parts[3].Value
    if($key -in 'Language','UiScale','AutoHideHelp','ShowUltraPill'){continue}
    $values=@(. ([scriptblock]::Create($parts[4].Extent.Text)))
    $page=switch($parts[1].Extent.Text){'$pGr'{'graphics'} '$pDe'{'detail'} '$pSy'{'system'}}
    if($key -in 'Controls','Prompts','FirstPerson'){$page='controls'}
    if($key -in 'ModMenu','Kerosene','Multiplayer','Mods','Ultimate'){$page='mods'}
    $catalog+=@{key=$key;label=$copy[$key][0];description=$copy[$key][1];page=$page;default=$Defaults[$key];options=@($values|ForEach-Object{@{value=[string]$_;label=Get-UiValueLabel $_}})}
}
foreach($entry in $translations){
    $generated=@($catalog|Where-Object key -eq $entry.key)|Select-Object -First 1
    if(-not $generated -and $entry.key -eq 'RendererMode'){$catalog+=@($entry);continue}
    if($generated -and $entry.benchmarkGroup){$generated['benchmarkGroup']=[string]$entry.benchmarkGroup}
}
$json=ConvertTo-Json -InputObject $catalog -Depth 6
$utf8=New-Object Text.UTF8Encoding($false)
[IO.File]::WriteAllText((Join-Path $Release 'launcher-catalog.json'),$json,$utf8)
$src=Join-Path $PSScriptRoot '../launcher/src';New-Item -ItemType Directory -Force $src|Out-Null
[IO.File]::WriteAllText((Join-Path $src 'catalog.json'),$json,$utf8)
Write-Output "Exported $($catalog.Count) engine options."

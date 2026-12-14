$ErrorActionPreference='Stop'
Import-Module Microsoft.PowerShell.Utility
function Read-Function($file,$name){
    $tokens=$null;$errors=$null
    $ast=[System.Management.Automation.Language.Parser]::ParseFile($file,[ref]$tokens,[ref]$errors)
    if($errors.Count){throw ($errors|Out-String)}
    $fn=$ast.FindAll({param($n) $n -is [System.Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq $name},$true)[0]
    $fn.Extent.Text
}
$release=Join-Path $PSScriptRoot '../../release'
. ([scriptblock]::Create((Read-Function (Join-Path $release 'jaxe.ps1') 'Measure-RunFps')))
. ([scriptblock]::Create((Read-Function (Join-Path $release 'launcher-bridge.ps1') 'Invoke-ConfirmedTune')))
function Assert($condition,$text){if(-not $condition){throw $text}}
$file=Join-Path ([IO.Path]::GetTempPath()) ('jaxe-tune-test-'+[guid]::NewGuid().ToString('N')+'.log')
try{
    $start=[DateTimeOffset]::Parse('2026-12-11T23:59:15Z')
    $lines=0..15|ForEach-Object{
        $at=$start.AddSeconds($_*5).ToString('yyyy-MM-ddTHH:mm:ss.ffffffZ')
        "$([char]27)[32m$at INFO jaxe_gpu::host: $(32+$_).0 fps, 25.0 ms/frame (1.0 ms preparing: copies 0 ms), 1100 draws/frame$([char]27)[0m"
    }
    [IO.File]::WriteAllLines($file,[string[]]$lines)
    Assert ((Measure-RunFps $file $null) -eq 44) 'Valid world frames crossing midnight were not measured.'
    Write-Output 'PASS: ANSI logs with 1100 draws/frame yield a measurement across midnight after warm-up.'
    [IO.File]::WriteAllLines($file,[string[]]($lines -replace '1100 draws/frame','25 draws/frame'))
    Assert ($null -eq (Measure-RunFps $file $null)) 'Menu-only frames must not count as gameplay.'
    Write-Output 'PASS: menu frames cannot create a fake gameplay result.'
    $script:Tune=0;$script:called=0
    function Invoke-Tune($target){$script:called++;Assert ($script:Tune -eq $target) 'The confirmed action would be cancelled by the legacy dialog.';"measured $target"}
    Assert ((Invoke-ConfirmedTune 60) -eq 'measured 60') 'Confirmed calibration did not run.'
    Assert ($script:Tune -eq 0 -and $script:called -eq 1) 'CLI flag was not restored.'
    Write-Output 'PASS: HTML-confirmed calibration runs exactly once and restores the CLI flag.'
    function Invoke-Tune($target){throw 'simulated failure'}
    try{Invoke-ConfirmedTune 60;throw 'Expected failure'}catch{Assert ($_.Exception.Message -eq 'simulated failure') 'Unexpected error'}
    Assert ($script:Tune -eq 0) 'CLI flag leaked after failure.'
    Write-Output 'PASS: failure restores the flag and leaves no automated input state behind.'
}finally{Remove-Item -LiteralPath $file -Force -ErrorAction SilentlyContinue}

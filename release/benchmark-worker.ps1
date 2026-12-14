param([Parameter(Mandatory=$true)][string]$JobPath)
$ErrorActionPreference='Stop';$ProgressPreference='SilentlyContinue'
$JobPath=[IO.Path]::GetFullPath($JobPath)
$config=Get-Content -LiteralPath (Join-Path $JobPath 'job.json') -Raw -Encoding UTF8|ConvertFrom-Json
if((Split-Path $JobPath -Leaf) -cne $config.id -or $config.id -notmatch '^[a-f0-9]{32}$'){throw 'Dossier de benchmark invalide.'}
$core=Join-Path $config.runtime 'valproject.ps1';if(-not(Test-Path -LiteralPath $core)){$core=Join-Path $config.runtime 'jaxe.ps1'}
. $core -CoreOnly -NoGui
. (Join-Path $config.runtime 'launcher-benchmark.ps1')
function Show-Msg($text,$buttons='OK',$icon='Information'){if($buttons -eq 'YesNo'){'No'}else{'OK'}}
$clock=[Diagnostics.Stopwatch]::StartNew();$owned=$null;$ownedStart=$null;$runs=New-Object 'Collections.Generic.List[object]';$allRows=New-Object 'Collections.Generic.List[object]';$finalStatus='failed';$failure=$null
function State($status,$pass,$fraction,$message,$samples=0){
    $progress=[math]::Min(99,[math]::Floor(100*(($pass-1)+$fraction)/$config.passes))
    Write-BenchmarkJson (Join-Path $JobPath 'state.json') @{id=$config.id;status=$status;pass=$pass;passes=$config.passes;progress=[math]::Max(0,$progress);duration=$config.duration;message=$message;elapsedSeconds=[int]$clock.Elapsed.TotalSeconds;samples=$samples}
}
function Cancelled { Test-Path -LiteralPath (Join-Path $JobPath 'cancel.flag') }
function Close-OwnedEngine {
    if(-not $script:owned){return}
    $current=Get-Process -Id $script:owned.Id -ErrorAction SilentlyContinue
    if($current -and $current.Path -ieq [IO.Path]::GetFullPath($Exe) -and $current.StartTime.ToUniversalTime().Ticks -eq $script:ownedStart){
        [void]$current.CloseMainWindow()
        if(-not $current.WaitForExit(5000)){
            Stop-Process -Id $current.Id -Force -ErrorAction Stop
            if(-not $current.WaitForExit(10000)){throw 'Le moteur de cette passe ne se ferme pas. Aucune autre instance ne sera lancée.'}
        }
    }
    if(-not $script:owned.WaitForExit(10000)){throw 'La fermeture du moteur de cette passe est incomplète.'}
    $script:owned=$null
}
function Get-EngineFailure($passRoot) {
    $log=Get-ChildItem -LiteralPath (Join-Path $passRoot 'logs') -Filter '*.log.err' -File -ErrorAction SilentlyContinue|Sort-Object LastWriteTimeUtc -Descending|Select-Object -First 1
    if(-not $log){return $null}
    $lines=Get-Content -LiteralPath $log.FullName -Tail 160 -ErrorAction SilentlyContinue
    $gpu=@($lines|Where-Object {$_ -match '^jaxe: host GPU failure:'})|Select-Object -Last 1
    if($gpu){
        $code=if($gpu -match '0x887A0006'){'0x887A0006'}elseif($gpu -match '0x887A0005'){'0x887A0005'}else{'DXGI'}
        return [pscustomobject]@{code=$code;message=('Plantage DirectX 12 du moteur ('+$code+'). Consulter le journal de cette passe.')}
    }
    if(@($lines|Where-Object {$_ -match 'panicked at|^jaxe: .*error|^jaxe: .*failure'}).Count){return [pscustomobject]@{code='ENGINE_FAILURE';message='Le moteur a signalé une erreur fatale. Consulter le journal de cette passe.'}}
    return $null
}
Add-Type -TypeDefinition @'
using System;using System.IO;using System.Collections.Generic;using System.Text;
public sealed class ValBenchmarkTail : IDisposable {
 FileStream stream;string pending="";bool header=true;
 public string[] Read(string path){
  if(stream==null){if(!File.Exists(path))return new string[0];stream=new FileStream(path,FileMode.Open,FileAccess.Read,FileShare.ReadWrite);}
  var remaining=stream.Length-stream.Position;if(remaining<=0)return new string[0];
  var bytes=new byte[(int)Math.Min(remaining,4*1024*1024)];var count=stream.Read(bytes,0,bytes.Length);
  var text=pending+Encoding.UTF8.GetString(bytes,0,count);var lines=text.Split('\n');pending=lines[lines.Length-1];var result=new List<string>();
  for(int i=0;i<lines.Length-1;i++){if(header){header=false;continue;}if(lines[i].Length>0)result.Add(lines[i].TrimEnd('\r'));}return result.ToArray();
 }
 public void Dispose(){if(stream!=null)stream.Dispose();}
}
public static class ValBenchmarkWindow {
 [System.Runtime.InteropServices.DllImport("user32.dll")]static extern bool SetForegroundWindow(IntPtr window);
 [System.Runtime.InteropServices.DllImport("user32.dll")]static extern bool ShowWindow(IntPtr window,int command);
 public static bool Show(IntPtr window){if(window==IntPtr.Zero)return false;ShowWindow(window,9);return SetForegroundWindow(window);}
}
'@
try{
    if(Get-GameProcesses){throw 'Une partie est déjà active. Aucun processus externe ne sera arrêté.'}
    State 'preparing' 1 0 'Copie de la sauvegarde et préparation du moteur'
    $baseline=Join-Path $JobPath 'baseline';$source=Join-Path $config.source $config.titleId
    Assert-SaveTree $source
    New-Item -ItemType Directory -Force $baseline|Out-Null
    foreach($part in 'saves','storage'){$from=Join-Path $source $part;if(Test-Path -LiteralPath $from){Copy-Item -LiteralPath $from -Destination (Join-Path $baseline $part) -Recurse}}
    $runtime=Join-Path $JobPath 'runtime';$runtimeBin=Join-Path $runtime 'bin'
    New-Item -ItemType Directory -Force $runtimeBin|Out-Null
    foreach($file in @('valproject.ps1','launcher-saves.ps1','version.txt')){
        $from=Join-Path $config.runtime $file
        if($file -eq 'valproject.ps1' -and -not(Test-Path -LiteralPath $from)){$from=Join-Path $config.runtime 'jaxe.ps1'}
        Copy-Item -LiteralPath $from -Destination (Join-Path $runtime $file)
    }
    $sourceBin=Join-Path $config.runtime 'bin'
    $files=@(Get-ChildItem -LiteralPath $sourceBin -File|Where-Object Name -in 'ValProject.Engine.exe','SDL3.dll','msvcp140.dll','vcruntime140.dll','vcruntime140_1.dll')
    foreach($folder in 'D3D12','fsr','xess','dlss','shader-replace'){
        $from=Join-Path $sourceBin $folder
        if(Test-Path -LiteralPath $from){$files+=@(Get-ChildItem -LiteralPath $from -File -Recurse)}
    }
    foreach($file in $files){
        $relative=$file.FullName.Substring($sourceBin.TrimEnd('\').Length+1);$destination=Join-Path $runtimeBin $relative
        New-Item -ItemType Directory -Force (Split-Path $destination)|Out-Null
        Copy-Item -LiteralPath $file.FullName -Destination $destination
    }
    $optiSource=Join-Path $config.runtime 'optiscaler'
    if(Test-Path -LiteralPath $optiSource){Copy-Item -LiteralPath $optiSource -Destination (Join-Path $runtime 'optiscaler') -Recurse}
    foreach($folder in 'OptiScaler','ultrawide'){
        $optional=Join-Path $sourceBin $folder
        if(Test-Path -LiteralPath $optional){Copy-Item -LiteralPath $optional -Destination (Join-Path $runtimeBin $folder) -Recurse}
    }
    $uwSource=Join-Path $config.runtime 'ultrawide'
    if(Test-Path -LiteralPath $uwSource){Copy-Item -LiteralPath $uwSource -Destination (Join-Path $runtime 'ultrawide') -Recurse}
    $Root=$runtime;$Bin=$runtimeBin;$Exe=Join-Path $Bin 'ValProject.Engine.exe';$Cache=[string]$config.cache;$TitleId=[string]$config.titleId;$UwDir=Join-Path $runtime 'ultrawide';$UwDll=Join-Path $UwDir 'ultrawide-mod.dll'
    for($pass=1;$pass -le $config.passes;$pass++){
        if(Cancelled){$finalStatus='cancelled';break}
        if(Get-GameProcesses){throw 'Un autre moteur est actif entre les passes. Le benchmark est arrêté.'}
        $passRoot=Join-Path $JobPath ('pass-'+$pass);$data=Join-Path $passRoot "save-slots\Story\1\$TitleId"
        New-Item -ItemType Directory -Force $data|Out-Null
        foreach($part in 'saves','storage'){if(Test-Path -LiteralPath (Join-Path $baseline $part)){Copy-Item -LiteralPath (Join-Path $baseline $part) -Destination (Join-Path $data $part) -Recurse}}
        Set-Content -LiteralPath (Join-Path $Root 'state-root.txt') -Value $passRoot -Encoding UTF8
        $s=[ordered]@{_Bench='1'};foreach($property in $config.settings.PSObject.Properties){$s[$property.Name]=[string]$property.Value}
        $s.SessionMode='Story';$s.StorySlot='1';$s.Mods='Off';$s.ModMenu='Off';$s.Kerosene='Off';$s.Multiplayer='Off'
        $s.Extra=@(($s.Extra -split ';')|Where-Object {$_ -and $_ -notmatch '(?i)^\s*(JAXE|VALPROJECT)_(INPUT_SCRIPT|INPUT_LIVE|FRAME_GENERATION|FRAME_GENERATOR|XESS_FG)'}) -join ';'
        $Ini=Join-Path $passRoot 'ValProject.ini';$hw=$config.hardware;[void](Set-Title $s.GameDir)
        $csv=Join-Path $passRoot 'frames.csv';$resources=Join-Path $passRoot 'resources.csv';$input=Join-Path $passRoot 'input.txt'
        Set-Content -LiteralPath $input -Value '' -Encoding ASCII
        $script:BenchmarkEnvironment=@{VALPROJECT_BENCHMARK_CSV=$csv;VALPROJECT_PERF_CSV=$resources;JAXE_PERF_LOG='1';JAXE_LOG='warn,jaxe_hle::modules::gameinput::script=info';JAXE_INPUT_LIVE=$input;JAXE_INPUT_SCRIPT=''}
        $tail=New-Object ValBenchmarkTail;$rows=New-Object 'Collections.Generic.List[object]';$warmUs=0.0;$measuredUs=0.0;$world=0;$nextPress=30.0;$start=[Diagnostics.Stopwatch]::StartNew();$phase='loading';$runStatus='failed';$exitCode=$null;$lastUpdate=-1;$windowShown=$false;$pipelineIndex=-1
        State 'loading' $pass 0 'Chargement du jeu ; menus exclus des mesures'
        $script:owned=Start-Game $s $hw
        if(-not $owned){throw 'Le jeu ne démarre pas.'}
        $script:ownedStart=$owned.StartTime.ToUniversalTime().Ticks
        [void]$owned.Handle  
        $finishedEngine=$owned
        try{
            while(-not $owned.HasExited){
                if(Cancelled){$runStatus='cancelled';break}
                if(-not $windowShown -and $owned.MainWindowHandle -ne [IntPtr]::Zero){$windowShown=[ValBenchmarkWindow]::Show($owned.MainWindowHandle)}
                foreach($line in $tail.Read($csv)){
                    $parts=$line.Split(',');if($parts.Count -ne 4){continue}
                    $us=[double]$parts[2];$draws=[uint64]$parts[3]
                    if($us -le 0 -or [double]::IsInfinity($us) -or [double]::IsNaN($us)){continue}
                    if($phase -eq 'loading'){
                        if($draws -lt 1000){$world=0;continue}
                        $world++
                        if($world -lt 20){continue}
                        $phase='warmup';Add-Content -LiteralPath $input -Value 'stick r 0.4 0' -Encoding ASCII
                    }elseif($draws -lt 100){
                        continue
                    }
                    if($phase -eq 'warmup'){
                        $warmUs+=$us
                        if($warmUs -ge $config.warmup*1000000){$phase='measuring'}
                        continue
                    }
                    $row=[pscustomobject]@{pass=$pass;elapsed_ms=[double]$parts[0];unix_ms=[double]$parts[1];frame_us=$us;draws=$draws}
                    $rows.Add($row);$measuredUs+=$us
                    if($measuredUs -ge $config.duration*1000000){$runStatus='completed';break}
                }
                if($runStatus -eq 'completed'){break}
                if($phase -eq 'loading' -and $start.Elapsed.TotalSeconds -ge $nextPress -and $nextPress -le $config.loadTimeout){
                    $confirm=if(([int]($nextPress/15)%2) -eq 0){'press A 150'}else{'key enter'}
                    Add-Content -LiteralPath $input -Value $confirm -Encoding ASCII;$nextPress+=15
                }
                if(($phase -eq 'loading' -and $start.Elapsed.TotalSeconds -gt $config.loadTimeout) -or $start.Elapsed.TotalSeconds -gt $config.loadTimeout+$config.warmup+$config.duration+30){break}
                $second=[int]$start.Elapsed.TotalSeconds
                if($second -ne $lastUpdate){
                    $fraction=if($phase -eq 'measuring'){[math]::Min(.99,$measuredUs/($config.duration*1000000))}else{0}
                    $message=if($phase -eq 'loading'){'Chargement du jeu ; menus exclus'}elseif($phase -eq 'warmup'){'Préchauffage de la scène 3D'}else{'Mesure image par image'}
                    if($phase -eq 'loading' -and (Test-Path -LiteralPath $resources)){
                        if($pipelineIndex -lt 0){$header=(Get-Content -LiteralPath $resources -TotalCount 1).Split(',');$pipelineIndex=[Array]::IndexOf($header,'pipelines_making')}
                        $lastResource=(Get-Content -LiteralPath $resources -Tail 1).Split(',')
                        if($pipelineIndex -ge 0 -and $lastResource.Length -gt $pipelineIndex -and $lastResource[$pipelineIndex] -match '^\d+$' -and [int]$lastResource[$pipelineIndex] -gt 0){$message='Préparation des shaders : '+$lastResource[$pipelineIndex]+' pipelines en attente'}
                    }
                    State $phase $pass $fraction $message $rows.Count;$lastUpdate=$second
                }
                Start-Sleep -Milliseconds 200;$owned.Refresh()
            }
            if($owned.HasExited){$exitCode=$owned.ExitCode}
        }finally{$tail.Dispose();State 'closing' $pass 1 'Fermeture de cette passe' $rows.Count;Close-OwnedEngine}
        if($null -eq $exitCode -and $finishedEngine.HasExited){$exitCode=$finishedEngine.ExitCode}
        $engineFailure=if($runStatus -eq 'failed'){Get-EngineFailure $passRoot}else{$null}
        foreach($row in $rows){$allRows.Add($row)}
        $stats=Get-BenchmarkStatistics $rows
        $resourceSummary=$null
        if((Test-Path -LiteralPath $resources) -and $rows.Count){
            $first=$rows[0].unix_ms;$last=$rows[$rows.Count-1].unix_ms
            $samples=@(Import-Csv -LiteralPath $resources|Where-Object {[double]$_.unix_ms -ge $first -and [double]$_.unix_ms -le $last})
            if($samples.Count){
                $resourceSummary=@{samples=$samples.Count;cpuPercent=[math]::Round(($samples|ForEach-Object {[double]::Parse($_.process_cpu_pct,[Globalization.CultureInfo]::InvariantCulture)}|Measure-Object -Average).Average,1);preparingMs=[math]::Round(($samples|ForEach-Object {[double]::Parse($_.preparing_ms,[Globalization.CultureInfo]::InvariantCulture)}|Measure-Object -Average).Average,2);ramPeakMB=($samples|ForEach-Object {[double]$_.ram_private_mb}|Measure-Object -Maximum).Maximum;vramPeakMB=($samples|ForEach-Object {[double]$_.vram_used_mb}|Measure-Object -Maximum).Maximum}
            }
        }
        $reason=if($runStatus -eq 'completed'){'Mesure terminée'}elseif($runStatus -eq 'cancelled'){'Arrêt demandé'}elseif($phase -eq 'loading'){'Aucune scène 3D mesurable avant la fermeture du moteur ou la limite de chargement.'}else{'Le moteur a quitté ou la durée active demandée nʼa pas été atteinte.'}
        if($engineFailure){$reason=$engineFailure.message}
        $runs.Add([pscustomobject]@{number=$pass;status=$runStatus;reason=$reason;failureCode=$(if($engineFailure){$engineFailure.code}else{$null});exitCode=$exitCode;effectiveLaunch=$script:BenchmarkEffectiveLaunch;elapsedSeconds=[int]$start.Elapsed.TotalSeconds;metrics=$stats;resources=$resourceSummary;visualReview='unrated'})
        $interim=New-BenchmarkReport $config $runs $allRows 'running';Write-BenchmarkJson (Join-Path $JobPath 'report.json') $interim
        if($runStatus -eq 'cancelled'){$finalStatus='cancelled';break}
        if($pass -eq $config.passes){$finalStatus=if(@($runs|Where-Object status -eq 'completed').Count -eq $config.passes){'completed'}else{'failed'}}
    }
}catch{$failure=$_.Exception.Message;$finalStatus=if(Cancelled){'cancelled'}else{'failed'}}
finally{
    Close-OwnedEngine
    if(-not $failure -and $finalStatus -eq 'failed' -and $runs.Count){$failure=($runs|Where-Object status -eq 'failed'|Select-Object -Last 1).reason}
    $report=New-BenchmarkReport $config $runs $allRows $finalStatus
    if($failure){$report|Add-Member -NotePropertyName error -NotePropertyValue $failure}
    Write-BenchmarkJson (Join-Path $JobPath 'report.json') $report
    if($allRows.Count){$allRows|Export-Csv -LiteralPath (Join-Path $JobPath 'measured-frames.csv') -NoTypeInformation -Encoding UTF8}
    $measuredSeconds=($runs|Where-Object metrics|ForEach-Object {$_.metrics.seconds}|Measure-Object -Sum).Sum
    $achieved=[math]::Min([double]100,[double][math]::Floor(100*$measuredSeconds/($config.duration*$config.passes)))
    Write-BenchmarkJson (Join-Path $JobPath 'state.json') @{id=$config.id;status=$finalStatus;progress=$(if($finalStatus -eq 'completed'){100}else{$achieved});pass=$runs.Count;passes=$config.passes;elapsedSeconds=[int]$clock.Elapsed.TotalSeconds;message=$(if($failure){$failure}elseif($finalStatus -eq 'completed'){'Benchmark terminé'}else{'Benchmark interrompu'});error=$failure}
}

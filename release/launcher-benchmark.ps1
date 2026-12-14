function Write-BenchmarkJson($file,$value) {
    $parent=Split-Path $file;New-Item -ItemType Directory -Force $parent|Out-Null
    $temporary=$file+'.'+[guid]::NewGuid().ToString('N')+'.tmp'
    $value|ConvertTo-Json -Depth 14|Set-Content -LiteralPath $temporary -Encoding UTF8
    for($attempt=0;$attempt -lt 10;$attempt++){
        try{
            if(Test-Path -LiteralPath $file){[IO.File]::Replace($temporary,$file,[System.Management.Automation.Language.NullString]::Value)}else{[IO.File]::Move($temporary,$file)}
            return
        }catch [IO.IOException]{if($attempt -eq 9){throw};Start-Sleep -Milliseconds 20}
    }
}
function Read-BenchmarkJson($file) {
    $stream=[IO.File]::Open($file,[IO.FileMode]::Open,[IO.FileAccess]::Read,([IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete))
    $reader=New-Object IO.StreamReader($stream,[Text.Encoding]::UTF8,$true)
    try{$reader.ReadToEnd()|ConvertFrom-Json}finally{$reader.Dispose()}
}
function Get-BenchmarkRoot { Join-Path (Get-StateRoot) 'benchmarks' }
function Get-BenchmarkJob($id) {
    if($id -notmatch '^[a-f0-9]{32}$'){throw 'Identifiant de benchmark invalide.'}
    Join-Path (Get-BenchmarkRoot) $id
}
function Test-BenchmarkOwner($pidValue,$started) {
    $p=Get-Process -Id $pidValue -ErrorAction SilentlyContinue
    if(-not $p){return $false}
    try { [math]::Abs(($p.StartTime.ToUniversalTime()-([datetime]$started).ToUniversalTime()).TotalSeconds) -lt 1 } catch {$false}
}
function Get-BenchmarkState {
    $current=Join-Path (Get-BenchmarkRoot) 'current.json'
    if(-not(Test-Path -LiteralPath $current)){return [pscustomobject]@{status='idle';progress=0;report=$null}}
    $owner=Read-BenchmarkJson $current
    $job=Get-BenchmarkJob $owner.id;$file=Join-Path $job 'state.json'
    $state=if(Test-Path -LiteralPath $file){Read-BenchmarkJson $file}else{[pscustomobject]@{id=$owner.id;status='preparing';progress=0}}
    if($state.status -notin 'completed','failed','cancelled' -and $owner.pid -and -not(Test-BenchmarkOwner $owner.pid $owner.started)){
        $state.status='failed';$state|Add-Member -NotePropertyName error -NotePropertyValue 'Le processus de benchmark est arrêté. Les mesures déjà enregistrées sont conservées.' -Force
    }
    $reportFile=Join-Path $job 'report.json'
    $state|Add-Member -NotePropertyName report -NotePropertyValue $(if(Test-Path -LiteralPath $reportFile){Read-BenchmarkJson $reportFile}else{$null}) -Force
    $state
}
function Test-BenchmarkActive { (Get-BenchmarkState).status -in 'preparing','loading','warmup','measuring','closing' }
function Find-LegacyBenchmarkSource($settings) {
    $parent=Split-Path $settings.GameDir
    foreach($relative in 'Launcher/data','Launcher/data-modded'){
        $candidate=Join-Path $parent $relative
        if(Get-GameProgress $candidate){return $candidate}
    }
    throw 'Aucune sauvegarde de lʼancien Launcher trouvée à côté du dossier du jeu.'
}
function Resolve-BenchmarkSettings($settings,$overrides) {
    $copy=[ordered]@{};foreach($key in $settings.Keys){$copy[$key]=$settings[$key]}
    if($null -ne $overrides){
        $benchmarkCatalog=Get-Content -LiteralPath (Join-Path $Root 'launcher-catalog.json') -Raw -Encoding UTF8|ConvertFrom-Json
        foreach($property in $overrides.PSObject.Properties){
            $key=[string]$property.Name;$value=[string]$property.Value
            if($key -ceq 'Profile'){
                if($value -cnotin 'Auto','Low end','High end','Ultra'){throw 'Profil de benchmark invalide.'}
            }else{
                $item=@($benchmarkCatalog|Where-Object {$_.key -ceq $key -and $_.benchmarkGroup})|Select-Object -First 1
                if(-not $item -or $value -cnotin $item.options.value){throw "Paramètre de benchmark invalide : $key"}
            }
            $copy[$key]=$value
        }
    }else{
        $copy.FrameGen='Off';$copy.FrameRate='Uncapped';$copy.AntiLag='Off';$copy.Intro='Skip'
    }
    $copy.SessionMode='Story';$copy.StorySlot='1';$copy.Mods='Off';$copy.ModMenu='Off';$copy.Kerosene='Off';$copy.Multiplayer='Off'
    $copy.Extra=''
    $copy
}
function Start-BenchmarkJob($request,$settings,$hardware) {
    if(Get-GameProcesses){throw 'Fermez le jeu avant de lancer un benchmark.'}
    $lock=Enter-SaveProfilesLock
    try{
        if(Test-BenchmarkActive){throw 'Un benchmark est déjà en cours.'}
        if(-not(Test-Path -LiteralPath $Exe)){throw 'Moteur ValProject introuvable.'}
        if(-not(Set-Title $settings.GameDir)){throw 'Sélectionnez le dossier du jeu.'}
        $passes=[int]$request.passes;$duration=[int]$request.duration;$target=[int]$request.target;$slot=[int]$request.number;$mode=[string]$request.mode
        if($passes -notin 2,3,4,5 -or $duration -notin 30,60,120,180 -or $target -notin 30,40,45,60,75,90,120 -or $slot -notin 1,2){throw 'Paramètres de benchmark invalides.'}
        if($mode -eq 'Legacy'){$source=Find-LegacyBenchmarkSource $settings}else{Assert-SaveMode $mode;$source=Get-ReadableProfileRoot $mode $slot}
        if(-not(Get-GameProgress $source)){throw 'Cet emplacement ne contient pas encore de sauvegarde du jeu. Enregistrez une partie ou importez une sauvegarde dans cet emplacement avant le benchmark.'}
        Assert-SaveTree (Join-Path $source $TitleId)
        $id=[guid]::NewGuid().ToString('N');$job=Get-BenchmarkJob $id
        New-Item -ItemType Directory -Force $job|Out-Null
        $copy=Resolve-BenchmarkSettings $settings $request.settings
        $requested=[ordered]@{};foreach($key in $copy.Keys){$requested[$key]=$copy[$key]}
        $copy=Get-SessionSettings $copy
        $config=@{id=$id;passes=$passes;duration=$duration;target=$target;warmup=15;loadTimeout=1800;source=$source;sourceMode=$mode;sourceSlot=$slot;titleId=$TitleId;settings=$copy;requestedSettings=$requested;hardware=$hardware;runtime=$Root;cache=$Cache;version=$Version;created=(Get-Date -Format o)}
        Write-BenchmarkJson (Join-Path $job 'job.json') $config
        Write-BenchmarkJson (Join-Path $job 'state.json') @{id=$id;status='preparing';progress=0;pass=0;passes=$passes;duration=$duration;message='Préparation de la copie de test';elapsedSeconds=0}
        Set-Content -LiteralPath (Join-Path $job 'worker.err') -Value '' -Encoding UTF8
        $worker=Join-Path $Root 'benchmark-worker.ps1'
        $engine=Start-Process -FilePath (Join-Path $PSHOME 'powershell.exe') -ArgumentList '-NoProfile','-NonInteractive','-ExecutionPolicy','Bypass','-File',('"'+$worker+'"'),'-JobPath',('"'+$job+'"') -WindowStyle Hidden -PassThru
        Write-BenchmarkJson (Join-Path (Get-BenchmarkRoot) 'current.json') @{id=$id;pid=$engine.Id;started=$engine.StartTime.ToUniversalTime().ToString('o')}
        Get-BenchmarkState
    }finally{$lock.Dispose()}
}
function Get-BenchmarkStatistics($rows) {
    $times=@($rows|ForEach-Object {[double]$_.frame_us/1000}|Where-Object {$_ -gt 0 -and -not [double]::IsInfinity($_) -and -not [double]::IsNaN($_)}|Sort-Object)
    if(-not $times.Count){return $null}
    $sum=($times|Measure-Object -Sum).Sum;$n=$times.Count
    function Quantile($q){$times[[math]::Max(0,[math]::Ceiling($q*$n)-1)]}
    $slow50=@($times|Where-Object {$_ -gt 50}).Count;$slow100=@($times|Where-Object {$_ -gt 100}).Count
    $tail=@($times|Select-Object -Last ([math]::Max(1,[math]::Ceiling($n/100))))
    [pscustomobject]@{frames=$n;seconds=[math]::Round($sum/1000,2);avgFps=[math]::Round(1000*$n/$sum,2);low1Fps=[math]::Round(1000/(($tail|Measure-Object -Average).Average),2);medianMs=[math]::Round((Quantile .5),2);p90Ms=[math]::Round((Quantile .90),2);p95Ms=[math]::Round((Quantile .95),2);p99Ms=[math]::Round((Quantile .99),2);longestMs=[math]::Round($times[-1],2);over50=$slow50;over100=$slow100;under50Percent=[math]::Round(100*($n-$slow50)/$n,2);between50And100Percent=[math]::Round(100*($slow50-$slow100)/$n,2);over100Percent=[math]::Round(100*$slow100/$n,2)}
}
function New-BenchmarkReport($config,$runs,$rows,$status) {
    $stats=Get-BenchmarkStatistics $rows
    $successful=@($runs|Where-Object status -eq 'completed').Count
    $reliability=[math]::Round(100*$successful/$config.passes,1)
    $performance=if($stats){[math]::Round([math]::Min([double]100,[double](100*$stats.avgFps/$config.target)),1)}else{$null}
    $stability=if($stats){$stats.under50Percent}else{$null}
    $score=if($stats){[math]::Round(.5*$performance+.3*$stability+.2*$reliability,1)}else{$null}
    [pscustomobject]@{id=$config.id;version=$config.version;created=$config.created;finished=(Get-Date -Format o);status=$status;hardware=$config.hardware;settings=$config.settings;requestedSettings=$config.requestedSettings;sourceMode=$config.sourceMode;sourceSlot=$config.sourceSlot;target=$config.target;plannedPasses=$config.passes;completedPasses=$successful;reliabilityPercent=$reliability;performancePercent=$performance;stabilityPercent=$stability;score=$score;graphicsPercent=$null;visualReview='unrated';metrics=$stats;runs=@($runs|ForEach-Object{$_});method=@{score='50 % objectif FPS + 30 % images <=50 ms + 20 % passes terminées';filter='Entrée en scène : 20 images consécutives avec au moins 1000 dessins. Ensuite, images avec au moins 100 dessins retenues, hors préchauffage ; menus/chargements filtrés par ce seuil heuristique. AFK non détecté.';frameGeneration=$config.settings.FrameGen;fps='Images du jeu uniquement ; images générées exclues. Aucune estimation du débit affiché.';statistics='Mesures image par image. FPS moyens = nombre dʼimages / somme des temps. Percentiles : rang supérieur. 1 % bas : inverse du temps moyen des images les plus lentes.';graphics='Contrôle visuel manuel requis. Aucun score graphique automatique.'}}
}
function Update-BenchmarkReview($id,[int]$number,$review) {
    if($review -notin 'clean','minor','major','unrated'){throw 'Évaluation visuelle invalide.'}
    $file=Join-Path (Get-BenchmarkJob $id) 'report.json'
    if(-not(Test-Path -LiteralPath $file)){throw 'Rapport introuvable.'}
    $report=Read-BenchmarkJson $file
    if($report.status -eq 'running'){throw 'Attendez la fin du benchmark avant le contrôle visuel.'}
    $run=@($report.runs|Where-Object number -eq $number)|Select-Object -First 1
    if(-not $run -or -not $run.metrics){throw 'Passe mesurée introuvable.'}
    $run.visualReview=$review
    $rated=@($report.runs|Where-Object {$_.visualReview -in 'clean','minor','major'})
    $clean=@($rated|Where-Object visualReview -eq 'clean').Count
    $report.visualReview=if($rated.Count){'manual'}else{'unrated'}
    $report|Add-Member -NotePropertyName visualRatedPasses -NotePropertyValue $rated.Count -Force
    $report.graphicsPercent=if($rated.Count){[math]::Round(100*$clean/$rated.Count,1)}else{$null}
    Write-BenchmarkJson $file $report
    Get-BenchmarkState
}
function Invoke-BenchmarkRequest($request,$settings,$hardware) {
    switch([string]$request.action){
        'start' { Start-BenchmarkJob $request $settings $hardware }
        'status' { Get-BenchmarkState }
        'cancel' {
            $state=Get-BenchmarkState
            if($state.id -and $state.status -in 'preparing','loading','warmup','measuring','closing'){Set-Content -LiteralPath (Join-Path (Get-BenchmarkJob $state.id) 'cancel.flag') -Value 'cancel' -Encoding ASCII}
            Get-BenchmarkState
        }
        'review' { Update-BenchmarkReview ([string]$request.id) ([int]$request.number) ([string]$request.review) }
        'export' {
            $job=Get-BenchmarkJob ([string]$request.id);$file=Join-Path $job 'report.json'
            if(-not(Test-Path -LiteralPath $file)){throw 'Rapport introuvable.'}
            if($request.format -eq 'csv'){
                $csv=Join-Path $job 'measured-frames.csv';if(-not(Test-Path -LiteralPath $csv)){throw 'Aucune image mesurée à exporter.'};Copy-Item -LiteralPath $csv -Destination ([string]$request.path) -Force
            }else{Copy-Item -LiteralPath $file -Destination ([string]$request.path) -Force}
            Get-BenchmarkState
        }
        default { throw 'Action de benchmark invalide.' }
    }
}

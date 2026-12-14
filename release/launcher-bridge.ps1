param([ValidateSet('snapshot','save','profile','slot','action','session','discover','diagnostic','savegame','benchmark','downloads','modscenario')][string]$Operation='snapshot')
$ErrorActionPreference='Stop'
[Console]::InputEncoding=New-Object Text.UTF8Encoding($false)
[Console]::OutputEncoding=New-Object Text.UTF8Encoding($false)
$ProgressPreference='SilentlyContinue'
$messages=New-Object Collections.Generic.List[string]
function Invoke-ConfirmedTune([int]$target) {
    if($target -notin 30,40,45,50,60,75,90,120){throw 'Invalid target.'}
    $previous=$script:Tune
    try { $script:Tune=$target; Invoke-Tune $target }
    finally { $script:Tune=$previous }
}
try {
    $body=[Console]::In.ReadToEnd();$request=if($body){$body|ConvertFrom-Json}else{[pscustomobject]@{}}
    $core = Join-Path $PSScriptRoot 'valproject.ps1'; if(-not(Test-Path -LiteralPath $core)){$core=Join-Path $PSScriptRoot 'jaxe.ps1'}
    . $core -CoreOnly -NoGui
    function Show-Msg($text,$buttons='OK',$icon='Information'){
        $messages.Add([string]$text)
        if($buttons -eq 'YesNo'){return 'No'};return 'OK'
    }
    $catalog=Get-Content -LiteralPath (Join-Path $Root 'launcher-catalog.json') -Raw -Encoding UTF8|ConvertFrom-Json
    $allowed=@{};foreach($item in $catalog){$allowed[$item.key]=$item}
    . (Join-Path $PSScriptRoot 'launcher-services.ps1')
    . (Join-Path $PSScriptRoot 'launcher-benchmark.ps1')
    . (Join-Path $PSScriptRoot 'launcher-session.ps1')
    . (Join-Path $PSScriptRoot 'launcher-downloads.ps1')
    $s=Load-Settings
    if($s.CacheDir){$Cache=$s.CacheDir}
    $hw=if($request.hardware){$request.hardware}else{Get-Hardware}
    function Set-Patch($patch){
        foreach($property in $patch.PSObject.Properties){
            $key=$property.Name;$value=[string]$property.Value
            if($key -in 'GameDir','Extra'){
                if($value -match '[\r\n\x00]'){throw "Invalid value: $key"};$s[$key]=$value
            }elseif($key -in 'SandboxMoney','SandboxGod','SandboxAmmo'){
                if($value -notin 'On','Off'){throw 'Invalid sandbox option.'};$s[$key]=$value
            }elseif($allowed.ContainsKey($key)){
                $pick=@($allowed[$key].options|Where-Object{(Remove-Star $_.value) -ceq (Remove-Star $value)})|Select-Object -First 1
                if(-not $pick){throw "Unsupported choice: $key"};$s[$key]=[string]$pick.value
            }else{throw "Unsupported setting: $key"}
        }
    }
    switch($Operation){
        'modscenario' {
            if($request.action -eq 'prepare'){$service=New-ModScenario $request}
            elseif($request.action -eq 'list'){$service=@{choices=@(Get-ModScenarioCatalog);scenario=$(if($TitleId){Get-ModScenario ([int]$request.number)}else{$null})}}
            else{throw 'Action de scénario invalide.'}
        }
        'benchmark' { $service=Invoke-BenchmarkRequest $request $s $hw }
        'savegame' {
            $mode=[string]$request.mode;Assert-SaveMode $mode
            if($request.action -in 'rename','reset'){
                if(Get-GameProcesses){throw 'Fermez le jeu avant de modifier une sauvegarde.'}
                if(-not(Set-Title $s.GameDir)){throw 'Sélectionnez le dossier du jeu.'}
                $number=[int]$request.number
                if($number -notin 1,2){throw 'Emplacement invalide.'}
                $lock=Enter-SaveProfilesLock
                try {
                    if($request.action -eq 'rename'){
                        $copy=[ordered]@{};foreach($key in $s.Keys){$copy[$key]=$s[$key]};$copy.SessionMode=$mode;$copy[$mode+'Slot']=[string]$number
                        Initialize-SaveProfile $copy;Set-ProfileMetadata $mode $number ([string]$request.name)
                    }else{Reset-SaveProfile $mode $number}
                }finally{$lock.Dispose()}
            }elseif($request.action -ne 'list'){throw 'Opération de sauvegarde invalide.'}
            $service=Get-SaveProfiles $mode
        }
        'discover' { $service=Find-LocalInstallations ([string]$request.root) }
        'diagnostic' { $service=Get-InstallationDiagnostic $hw $s }
        'session' {
            if(Get-GameProcesses){throw 'Fermez le jeu avant de changer de partie.'}
            if($request.mode -notin 'Story','Modded'){throw 'Mode de partie invalide.'}
            $s.SessionMode=[string]$request.mode
            $s=Get-SessionSettings $s
            Save-Settings $s
        }
        'snapshot' { [void](Sync-FromGameNow) }
        'save' { Set-Patch $request.patch;Save-Settings $s }
        'profile' {
            if($request.profile -eq 'Detect'){
                $auto=Get-AutoSettings $hw
                foreach($key in $s.Keys){if($key -like 'D_*'){$s[$key]='Profile'}}
                foreach($key in $auto.Set.Keys){$s[$key]=$auto.Set[$key]}
                $messages.Add(($auto.Why -join ' · '))
            }else{
                if($request.profile -notin 'Auto','Low end','High end','Ultra'){throw 'Invalid profile.'}
                $s.Profile=[string]$request.profile
                foreach($item in $catalog){if($item.options.value -contains 'Profile'){$s[$item.key]='Profile'}}
            }
            Save-Settings $s
        }
        'slot' {
            $number=[int]$request.number;if($number -lt 1 -or $number -gt 4){throw 'Invalid slot.'}
            $file=Join-Path (Get-StateRoot) 'profiles.json';$slots=@{}
            if(Test-Path -LiteralPath $file){$data=Get-Content -LiteralPath $file -Raw|ConvertFrom-Json;foreach($property in $data.PSObject.Properties){$slots[$property.Name]=$property.Value}}
            if($request.mode -eq 'save'){
                $settings=[ordered]@{};foreach($item in $catalog){$settings[$item.key]=$s[$item.key]}
                $slots["Slot$number"]=@{Profile=$s.Profile;Extra=$s.Extra;SessionMode=$s.SessionMode;SandboxMoney=$s.SandboxMoney;SandboxGod=$s.SandboxGod;SandboxAmmo=$s.SandboxAmmo;Settings=$settings;Saved=(Get-Date -Format s)}
                $slots|ConvertTo-Json -Depth 7|Set-Content -LiteralPath $file -Encoding UTF8
                $messages.Add("Configuration enregistrée dans le slot $number.")
            }elseif($request.mode -eq 'load'){
                $slot=$slots["Slot$number"];if(-not $slot){throw "Le slot $number est vide."}
                foreach($property in $slot.Settings.PSObject.Properties){if($allowed.ContainsKey($property.Name)){Set-Patch ([pscustomobject]@{$property.Name=$property.Value})}}
                if($slot.Profile -in 'Auto','Low end','High end','Ultra'){$s.Profile=[string]$slot.Profile}
                if(Get-GameProcesses){throw 'Fermez le jeu avant de charger une configuration.'}
                $s.SessionMode=if($slot.SessionMode -eq 'Modded'){'Modded'}else{'Story'}
                foreach($key in 'SandboxMoney','SandboxGod','SandboxAmmo'){if($slot.$key -in 'On','Off'){$s[$key]=[string]$slot.$key}}
                $s=Get-SessionSettings $s
                $s.Extra=@(("$($slot.Extra)" -split ';')|Where-Object{$_ -notmatch '^\s*JAXE_INPUT_SCRIPT='}) -join ';'
                Save-Settings $s
            }else{throw 'Invalid slot action.'}
        }
        'downloads' {$service=Invoke-QbitSetup $request}
        'action' {
            $action=[string]$request.action
            switch($action){
                'NewStory' {
                    if(Get-GameProcesses){throw 'Fermez le jeu avant de commencer une nouvelle histoire.'}
                    if(-not(Set-Title $s.GameDir)){throw 'Sélectionnez le dossier du jeu.'}
                    $lock=Enter-SaveProfilesLock
                    try{Reset-SaveProfile 'Story' ([int]$s.StorySlot);$s.SessionMode='Story';$s.Intro='Play';$s=Get-SessionSettings $s;Save-Settings $s}finally{$lock.Dispose()}
                    $messages.Add('Nouvelle histoire prête dans cet emplacement. La progression précédente est archivée à part.')
                }
                'Launch' {
                    if(Test-BenchmarkActive){throw 'Un benchmark est en cours. Arrêtez-le avant de lancer une partie.'}
                    if(-not(Test-Path -LiteralPath $Exe)){throw 'Moteur ValProject introuvable.'}
                    if(-not(Set-Title $s.GameDir)){throw 'Sélectionnez le dossier du jeu.'}
                    if(Get-GameProcesses){throw 'Le moteur est déjà en cours.'}
                    $number=[int]$request.argument;if($number -notin 1,2){throw 'Choisissez une sauvegarde avant de jouer.'}
                    $lock=Enter-SaveProfilesLock
                    try {
                        if(Get-GameProcesses){throw 'Le moteur est déjà en cours.'}
                        $mode=if($s.SessionMode -eq 'Modded'){'Modded'}else{'Story'};$s[$mode+'Slot']=[string]$number
                        Initialize-SaveProfile $s;Save-Settings $s
                        $session=New-LaunchSession $s;$script:SessionDirectory=$session.directory
                        try {$engine=Start-Game $s $hw;if(-not $engine){throw ($messages -join ' ')};Register-LaunchSession $session $engine}finally{$script:SessionDirectory=$null}
                    }finally{$lock.Dispose()}
                }
                'Stop' {
                    $service=Stop-SavedSession ([string]$request.sessionId) ([int]$request.processId)
                    $messages.Add('Partie sauvegardée. Jeu fermé.')
                }
                'Benchmark' { if(-not(Test-Path -LiteralPath $Exe)){throw 'Moteur introuvable.'};if(Get-GameProcesses){throw 'Le moteur est déjà en cours.'};$engine=Start-Benchmark $s $hw;if(-not $engine){throw ($messages -join ' ')} }
                'Compile' {
                    if(Get-GameProcesses){throw 'Fermez le jeu avant de compiler.'}
                    if(-not(Test-Path -LiteralPath $Exe)){throw 'Moteur ValProject introuvable.'}
                    Initialize-Cache;$launch=Get-Launch $hw $s
                    Get-ChildItem env:|Where-Object Name -match '^JAXE_'|ForEach-Object{Remove-Item "env:$($_.Name)"}
                    foreach($key in $launch.Env.Keys){Set-Item "env:$key" ([string]$launch.Env[$key])}
                    $env:JAXE_CACHE_DIR=$Cache;$env:JAXE_DATA_DIR=Get-DataRoot $s;$env:JAXE_GAME_DIR=$s.GameDir
                    New-Item -ItemType Directory -Force (Join-Path (Get-StateRoot) 'logs')|Out-Null
                    $log=Join-Path (Get-StateRoot) 'logs/compile.log'
                    $process=Start-Process -FilePath $Exe -ArgumentList 'precompile' -WorkingDirectory $Root -WindowStyle Hidden -RedirectStandardOutput $log -RedirectStandardError "$log.err" -Wait -PassThru
                    if($process.ExitCode -eq 3){$messages.Add('Aucun pipeline à compiler. Lancez une session de jeu auparavant.')}elseif($process.ExitCode -ne 0){throw "Compilation interrompue (code $($process.ExitCode))."}else{$messages.Add('Shaders compilés.')}
                }
                'Tune' { if(Get-GameProcesses){throw 'Fermez le jeu avant de lancer le calibrage.'};$report=Invoke-ConfirmedTune ([int]$request.argument);if(-not $report){throw 'Le calibrage nʼa produit aucune mesure.'};$messages.Add([string]$report) }
                'FixShaders' { Reset-Shaders }
                'ResetGame' { Reset-GameSettings }
                'SaveLogs' { $archive=New-LogBundle;if(-not $archive){throw 'Aucun journal disponible.'};Copy-Item -LiteralPath $archive -Destination ([string]$request.argument) -Force;$messages.Add('Rapport exporté.') }
                'ImportSave' { if(Get-GameProcesses){throw 'Fermez le jeu avant de remplacer une sauvegarde.'};if(-not(Set-Title $s.GameDir)){throw 'Sélectionnez le dossier du jeu.'};Import-SaveFrom ([string]$request.argument) $false }
                'UpdateDirectX' { Update-Agility }
                'UpdateVise' { Update-Vise }
                'UpdateSixm' { Update-Sixm }
                'UpdateKerosene' { Update-Kerosene }
                'GetXess' { if(-not(Get-Xess)){throw 'Téléchargement de XeSS impossible.'} }
                'GetAnr' { if(-not(Get-Anr)){throw 'Téléchargement ANR impossible.'} }
                'AMD' { $software=Join-Path $env:ProgramFiles 'AMD/CNext/CNext/RadeonSoftware.exe';if(-not(Test-Path -LiteralPath $software)){throw 'AMD Software est introuvable.'};Start-Process -FilePath $software }
                'CheckUpdate' { $messages.Add('Les versions ValProject sont installées après validation. Consultez le numéro affiché dans le lanceur.') }
                'Reset' { foreach($item in $catalog){$s[$item.key]=$Defaults[$item.key]};$s.Profile='Auto';$s.Extra='';Save-Settings $s }
                'ExportDiagnostic' { Get-InstallationDiagnostic $hw $s | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath ([string]$request.argument) -Encoding UTF8;$messages.Add('Diagnostic exporté.') }
                'Export' { $s.GetEnumerator()|Where-Object{$allowed.ContainsKey($_.Key)}|ForEach-Object{"$($_.Key)=$($_.Value)"}|Set-Content -LiteralPath ([string]$request.argument) -Encoding UTF8 }
                'Import' { foreach($entry in Get-Content -LiteralPath ([string]$request.argument)){if($entry -match '^(\w+)=(.*)$' -and $allowed.ContainsKey($Matches[1])){$key=$Matches[1];$value=$Matches[2];$pick=@($allowed[$key].options|Where-Object{(Remove-Star $_.value) -ceq (Remove-Star $value)})|Select-Object -First 1;if($pick){$s[$key]=[string]$pick.value}}};Save-Settings $s }
                'CacheFolder' {
                    if(Get-GameProcesses){throw 'Fermez le jeu avant de déplacer le cache.'}
                    $new=Join-Path ([string]$request.argument) 'ValProject-cache'
                    $source=[IO.Path]::GetFullPath($Cache).TrimEnd('\');$target=[IO.Path]::GetFullPath($new).TrimEnd('\')
                    if($source -ine $target){if($target.StartsWith($source+'\',[StringComparison]::OrdinalIgnoreCase) -or $source.StartsWith($target+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'Les dossiers doivent être indépendants.'};if(Test-Path -LiteralPath $source){if(-not(Merge-Tree $source $target $true)){throw 'Déplacement du cache incomplet.'}}else{New-Item -ItemType Directory -Force $target|Out-Null};$s.CacheDir=$target;$Cache=$target;Save-Settings $s}
                }
                default { throw 'Unsupported action.' }
            }
        }
    }
    $title=Read-TitleInfo $s.GameDir
    $gameReady=$null -ne $title -and (Test-Path -LiteralPath (Join-Path $s.GameDir $title.Exe))
    $launch=Get-Launch $hw $s
    $info=[ordered]@{success=$true;settings=$s;hardware=$hw;version=$Version;root=$Root;stateRoot=(Get-StateRoot);service=$service;dataRoot=(Get-DataRoot $s);cache=$Cache;engineReady=(Test-Path -LiteralPath $Exe);gameReady=[bool]$gameReady;titleId=$TitleId;summary=$launch.Summary;environment=$launch.Env;messages=@($messages.ToArray())}
    [Console]::WriteLine((ConvertTo-Json -InputObject $info -Depth 8 -Compress))
} catch {
    [Console]::WriteLine((ConvertTo-Json -InputObject @{success=$false;error=$_.Exception.Message} -Compress))
    exit 1
}

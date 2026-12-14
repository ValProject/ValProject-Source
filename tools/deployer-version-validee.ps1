param(
    [string]$Candidat,
    [string]$Version,
    [string]$Destination,
    [switch]$Validee,
    [switch]$Verifier,
    [switch]$Plan,
    [switch]$NonInteractif,
    [switch]$SansIntegrationWindows,
    [string[]]$RacinesRecherche
)
$ErrorActionPreference='Stop'
[Console]::OutputEncoding=New-Object Text.UTF8Encoding($false)
function Get-FullInstallerPath([string]$Path) {
    $full=[IO.Path]::GetFullPath([Environment]::ExpandEnvironmentVariables($Path))
    if($full -ieq [IO.Path]::GetPathRoot($full)){return $full}
    $full.TrimEnd('\')
}
function Test-Within([string]$Path,[string]$Parent) {
    $Path -ieq $Parent -or $Path.StartsWith($Parent+'\',[StringComparison]::OrdinalIgnoreCase)
}
function Assert-PlainAncestors($folder) {
    $at=Get-FullInstallerPath $folder
    while($at){
        if(Test-Path -LiteralPath $at){if((Get-Item -LiteralPath $at -Force).Attributes -band [IO.FileAttributes]::ReparsePoint){throw 'Un lien est présent dans le chemin. Choisissez le chemin réel de lʼinstallation.'}}
        $parent=[IO.Directory]::GetParent($at);if(-not $parent){break};$at=$parent.FullName
    }
}
function Get-InstallerHash($file) {
    $stream=[IO.File]::OpenRead($file);$algorithm=[Security.Cryptography.SHA256]::Create()
    try {([BitConverter]::ToString($algorithm.ComputeHash($stream))).Replace('-','')}
    finally {$algorithm.Dispose();$stream.Dispose()}
}
function Assert-NoLinks($folder) {
    $items=@(Get-Item -LiteralPath $folder -Force)+@(Get-ChildItem -LiteralPath $folder -Recurse -Force)
    if(@($items|Where-Object {$_.Attributes -band [IO.FileAttributes]::ReparsePoint}).Count){throw 'Un lien est présent dans le produit. Aucun remplacement effectué.'}
}
function Read-Product($folder) {
    try {
        $folder=Get-FullInstallerPath $folder
        $file=Join-Path $folder 'manifest.json'
        if(-not(Test-Path -LiteralPath $file -PathType Leaf)){return $null}
        if((Get-Item -LiteralPath $file).Length -gt 4MB){return $null}
        if((Get-Item -LiteralPath $folder -Force).Attributes -band [IO.FileAttributes]::ReparsePoint){return $null}
        $m=Get-Content -LiteralPath $file -Raw -Encoding UTF8|ConvertFrom-Json
        if($m.product -cne 'ValProject' -or $m.version -notmatch '^\d+\.\d+\.\d+$'){return $null}
        foreach($required in 'ValProject.exe','logo.ico','runtime/bin/ValProject.Engine.exe','runtime/state-root.txt') {
            if(-not(Test-Path -LiteralPath (Join-Path $folder $required) -PathType Leaf)){return $null}
        }
        $m
    }catch{return $null}
}
function Assert-SafeProductDestination($folder) {
    $folder=Get-FullInstallerPath $folder
    $root=[IO.Path]::GetPathRoot($folder)
    Assert-PlainAncestors $folder
    if($folder -ieq $root){throw 'La racine dʼun disque ne peut pas être remplacée.'}
    foreach($special in @($env:WINDIR,$env:USERPROFILE,$env:LOCALAPPDATA,[Environment]::GetFolderPath('Desktop'),[Environment]::GetFolderPath('MyDocuments'),$env:ProgramFiles,${env:ProgramFiles(x86)})) {
        if($special -and $folder -ieq (Get-FullInstallerPath $special)){throw 'Ce dossier système ou personnel ne peut pas être remplacé.'}
    }
    if(Test-Path -LiteralPath $folder) {
        if(-not(Test-Path -LiteralPath $folder -PathType Container)){throw 'La destination est un fichier.'}
        if((Test-Path -LiteralPath (Join-Path $folder 'MicrosoftGame.Config')) -or (Test-Path -LiteralPath (Join-Path $folder 'game_scarlett_master.exe')) -or @(Get-ChildItem -LiteralPath $folder -File -Filter '*.rpf').Count) {
            throw 'La destination contient le jeu. Choisissez uniquement le dossier du lanceur ValProject.'
        }
        foreach($relative in 'saves','save-slots','data','data-story','data-modded','runtime/data','runtime/save-slots','runtime/data-story','runtime/data-modded') {
            if(Test-Path -LiteralPath (Join-Path $folder $relative)){throw 'Des sauvegardes se trouvent dans ce dossier. Aucun déplacement de données effectué.'}
        }
        if(-not(Read-Product $folder) -and @(Get-ChildItem -LiteralPath $folder -Force).Count){throw 'Le dossier existant nʼest pas une installation ValProject reconnue.'}
        Assert-NoLinks $folder
    }
    if((Test-Within $folder $script:source) -or (Test-Within $script:source $folder)){throw 'Lʼarchive extraite et lʼinstallation doivent être dans des dossiers indépendants.'}
    if((Test-Within $folder $script:state) -or (Test-Within $script:state $folder)){throw 'Le produit et les données personnelles doivent être dans des dossiers indépendants.'}
}
function Test-Candidate($folder,$m) {
    Assert-PlainAncestors $folder
    Assert-NoLinks $folder
    if(-not $m.files -or @($m.files.PSObject.Properties).Count -lt 4){throw 'La liste des fichiers du manifeste est invalide.'}
    foreach($required in 'ValProject.exe','logo.ico','runtime/bin/ValProject.Engine.exe','runtime/state-root.txt') {
        if(-not $m.files.PSObject.Properties[$required]){throw "Fichier essentiel absent du manifeste : $required"}
    }
    foreach($entry in $m.files.PSObject.Properties) {
        $path=Get-FullInstallerPath (Join-Path $folder $entry.Name)
        if($path -ieq $folder -or -not(Test-Within $path $folder)){throw 'Chemin de manifeste hors du candidat.'}
        if([string]$entry.Value -notmatch '^[a-fA-F0-9]{64}$' -or -not(Test-Path -LiteralPath $path -PathType Leaf) -or (Get-InstallerHash $path) -ine $entry.Value){throw "Fichier absent ou modifié : $($entry.Name)"}
    }
    if(@(Get-ChildItem -LiteralPath $folder -Recurse -Force -File).Count -ne @($m.files.PSObject.Properties).Count+1){throw 'Le candidat contient des fichiers non déclarés.'}
}
function Find-Installations {
    $found=@{}
    $add={param($folder,$origin,[int]$priority)
        if(-not $folder){return}
        try {
            $folder=Get-FullInstallerPath $folder
            if((Test-Within $folder $script:source) -or (Test-Within $folder $script:state)){return}
            if($folder -match '(?i)[\\/](Sources|\.ValProject-stage-[^\\/]+|\.ValProject-before-[^\\/]+)[\\/]'){return}
            $m=Read-Product $folder
            if($m -and (-not $found.ContainsKey($folder) -or $found[$folder].priority -lt $priority)) {
                $found[$folder]=[pscustomobject]@{path=$folder;version=[string]$m.version;origin=$origin;priority=$priority;label=($folder+' — '+$m.version)}
            }
        }catch{}
    }
    $record=Join-Path $script:state 'version-installee.json'
    if(Test-Path -LiteralPath $record){try{$r=Get-Content -LiteralPath $record -Raw -Encoding UTF8|ConvertFrom-Json;& $add $r.path 'Dernière installation' 100}catch{}}
    if(-not $SansIntegrationWindows) {
        try{& $add (Get-ItemProperty -LiteralPath 'HKCU:\Software\ValProject' -Name InstallDir -ErrorAction Stop).InstallDir 'Registre Windows' 100}catch{}
        foreach($process in @(Get-Process ValProject -ErrorAction SilentlyContinue)){try{if($process.Path){& $add (Split-Path $process.Path) 'Lanceur ouvert' 110}}catch{}}
        try {
            $shell=New-Object -ComObject WScript.Shell
            foreach($where in @([Environment]::GetFolderPath('Desktop'),[Environment]::GetFolderPath('StartMenu'))) {
                if(-not $where -or -not(Test-Path -LiteralPath $where)){continue}
                foreach($link in @(Get-ChildItem -LiteralPath $where -Filter '*.lnk' -File -Recurse -ErrorAction SilentlyContinue|Select-Object -First 500)) {
                    $target=$shell.CreateShortcut($link.FullName).TargetPath
                    if($target -and [IO.Path]::GetFileName($target) -ieq 'ValProject.exe'){& $add (Split-Path $target) 'Raccourci Windows' 90}
                }
            }
        }catch{}
    }
    if($found.Count){return @($found.Values|Sort-Object path)}
    $seeds=New-Object 'Collections.Generic.List[string]'
    if($RacinesRecherche){foreach($path in $RacinesRecherche){$seeds.Add($path)}}
    else {
        foreach($path in @((Join-Path ([Environment]::GetFolderPath('Desktop')) 'Gta6'),[Environment]::GetFolderPath('Desktop'),(Join-Path $env:LOCALAPPDATA 'Programs'),$env:ProgramFiles,${env:ProgramFiles(x86)})){if($path){$seeds.Add($path)}}
        foreach($drive in [IO.DriveInfo]::GetDrives()) {
            if($drive.IsReady -and $drive.DriveType -in [IO.DriveType]::Fixed,[IO.DriveType]::Removable) {
                foreach($suffix in 'ValProject','Gta6','Games','Jeux','Apps','Applications','Launchers','Program Files'){$seeds.Add((Join-Path $drive.RootDirectory.FullName $suffix))}
            }
        }
    }
    $clock=[Diagnostics.Stopwatch]::StartNew();$seen=@{};$queue=New-Object 'Collections.Generic.Queue[object]'
    foreach($seed in $seeds){if($seed){$queue.Enqueue(@{path=$seed;depth=0})}}
    while($queue.Count -and $seen.Count -lt 2500 -and $clock.Elapsed.TotalSeconds -lt 6) {
        $next=$queue.Dequeue()
        try {
            $path=Get-FullInstallerPath $next.path
            if($seen.ContainsKey($path)){continue};$seen[$path]=$true
            if(-not(Test-Path -LiteralPath $path -PathType Container)){continue}
            if((Get-Item -LiteralPath $path -Force).Attributes -band [IO.FileAttributes]::ReparsePoint){continue}
            if((Test-Within $path $script:source) -or (Test-Within $path $script:state)){continue}
            & $add $path 'Recherche locale' 20
            if($next.depth -lt 3 -and -not(Read-Product $path)) {
                foreach($dir in @(Get-ChildItem -LiteralPath $path -Directory -ErrorAction SilentlyContinue)) {
                    if($dir.Name -notmatch '^(Sources|archives|backups|node_modules|target|cache|Windows|AppData|\.git|\.ValProject.*)$'){$queue.Enqueue(@{path=$dir.FullName;depth=$next.depth+1})}
                }
            }
        }catch{}
    }
    @($found.Values|Sort-Object path)
}
function Select-InstallDirectory($choices) {
    if($NonInteractif){throw 'Précisez -Destination : installation introuvable ou plusieurs installations détectées.'}
    Add-Type -AssemblyName System.Windows.Forms,System.Drawing
    if($choices.Count -gt 1) {
        $form=New-Object Windows.Forms.Form -Property @{Text='Mettre à jour ValProject';Width=800;Height=360;StartPosition='CenterScreen'}
        $label=New-Object Windows.Forms.Label -Property @{Left=16;Top=16;Width=750;Height=40;Text='Plusieurs installations ont été trouvées. Choisissez celle à mettre à jour.'}
        $list=New-Object Windows.Forms.ListBox -Property @{Left=16;Top=60;Width=750;Height=190;DisplayMember='label'}
        foreach($item in $choices){[void]$list.Items.Add($item)};$list.SelectedIndex=0
        $ok=New-Object Windows.Forms.Button -Property @{Text='Mettre à jour';Left=620;Top=265;Width=145;DialogResult=[Windows.Forms.DialogResult]::OK}
        $cancel=New-Object Windows.Forms.Button -Property @{Text='Annuler';Left=490;Top=265;Width=115;DialogResult=[Windows.Forms.DialogResult]::Cancel}
        $form.Controls.AddRange(@($label,$list,$ok,$cancel));$form.AcceptButton=$ok;$form.CancelButton=$cancel
        try {if($form.ShowDialog() -ne [Windows.Forms.DialogResult]::OK){throw [OperationCanceledException]::new('Mise à jour annulée.')};return [string]$list.SelectedItem.path}finally{$form.Dispose()}
    }
    $picker=New-Object Windows.Forms.FolderBrowserDialog -Property @{Description='Choisissez le dossier ValProject existant, ou le dossier parent pour une nouvelle installation.';SelectedPath=(Join-Path $env:LOCALAPPDATA 'Programs');ShowNewFolderButton=$true}
    try {
        if($picker.ShowDialog() -ne [Windows.Forms.DialogResult]::OK){throw [OperationCanceledException]::new('Installation annulée.')}
        if(Read-Product $picker.SelectedPath){return $picker.SelectedPath}
        Join-Path $picker.SelectedPath 'ValProject'
    }finally{$picker.Dispose()}
}
function Write-InstallRecord($file,$value) {
    $temporary=$file+'.'+[guid]::NewGuid().ToString('N')+'.tmp'
    $value|ConvertTo-Json -Depth 10|Set-Content -LiteralPath $temporary -Encoding UTF8
    if(Test-Path -LiteralPath $file){[IO.File]::Replace($temporary,$file,[System.Management.Automation.Language.NullString]::Value)}else{[IO.File]::Move($temporary,$file)}
}
$stage=$null;$old=$null;$registration=$null;$committed=$false
try {
    $packaged=[string]::IsNullOrWhiteSpace($Candidat)
    if($packaged){$Candidat=Join-Path $PSScriptRoot 'ValProject'}
    if(-not $Validee -and -not $packaged -and -not $Verifier -and -not $Plan){throw 'Ajoutez -Validee après validation de la version avant un déploiement en ligne de commande.'}
    $script:source=Get-FullInstallerPath $Candidat
    $script:state=Get-FullInstallerPath (Join-Path $env:LOCALAPPDATA 'ValProject')
    $manifest=Read-Product $source
    if(-not $manifest){throw 'Dossier ValProject incomplet. Extrayez tout le ZIP à côté du fichier INSTALLER ValProject.cmd.'}
    if(-not $Version){$Version=[string]$manifest.version}
    if($Version -cne [string]$manifest.version){throw 'Le numéro de version ne correspond pas au candidat.'}
    Test-Candidate $source $manifest
    $sourceHash=Get-InstallerHash (Join-Path $source 'manifest.json')
    $choices=@()
    if($Destination){$target=Get-FullInstallerPath $Destination}
    else {
        $choices=@(Find-Installations)
        if($choices.Count -eq 1){$target=[string]$choices[0].path}
        elseif($Plan -or $Verifier){$target=$null}
        else{$target=Get-FullInstallerPath (Select-InstallDirectory $choices)}
    }
    if($target){Assert-SafeProductDestination $target}
    if($Plan){[pscustomobject]@{version=$Version;source=$source;destination=$target;dataRoot=$state;choices=$choices;needsSelection=(-not $target)}|ConvertTo-Json -Depth 6 -Compress;exit 0}
    if($Verifier){Write-Output "Vérification réussie : ValProject $Version. Destination : $(if($target){$target}else{'à sélectionner'}). Aucun fichier installé ou remplacé.";exit 0}
    $current=Read-Product $target
    if($current -and [version]$current.version -gt [version]$Version){throw 'Une version plus récente est installée. Mise à jour vers une ancienne version refusée.'}
    foreach($process in @(Get-Process -Name 'ValProject.Engine','jaxe' -ErrorAction SilentlyContinue)) {
        if(-not $process.Path -or (Test-Within $process.Path $target)){throw 'Fermez le jeu avant de mettre à jour cette installation.'}
    }
    foreach($process in @(Get-Process ValProject -ErrorAction SilentlyContinue|Where-Object {$_.Path -ieq (Join-Path $target 'ValProject.exe')})) {
        if(-not $process.CloseMainWindow() -or -not $process.WaitForExit(10000)){throw 'Fermez le lanceur ValProject avant la mise à jour.'}
    }
    $parent=Split-Path $target
    New-Item -ItemType Directory -Force $parent,$state|Out-Null
    $stage=Join-Path $parent ('.ValProject-stage-'+[guid]::NewGuid().ToString('N'));New-Item -ItemType Directory $stage|Out-Null
    Get-ChildItem -LiteralPath $source -Force|Copy-Item -Destination $stage -Recurse
    Test-Candidate $stage $manifest
    Set-Content -LiteralPath (Join-Path $stage 'runtime/state-root.txt') -Value $state -Encoding UTF8
    $localManifest=Get-Content -LiteralPath (Join-Path $stage 'manifest.json') -Raw -Encoding UTF8|ConvertFrom-Json
    $localManifest.files.PSObject.Properties['runtime/state-root.txt'].Value=Get-InstallerHash (Join-Path $stage 'runtime/state-root.txt')
    $localManifest|ConvertTo-Json -Depth 10|Set-Content -LiteralPath (Join-Path $stage 'manifest.json') -Encoding UTF8
    Test-Candidate $stage $localManifest
    $registration=Join-Path $state ('installation-'+[guid]::NewGuid().ToString('N')+'.tmp')
    @{version=$Version;installed=(Get-Date -Format o);path=$target;dataRoot=$state;sourceManifestHash=$sourceHash;manifestHash=(Get-InstallerHash (Join-Path $stage 'manifest.json'))}|ConvertTo-Json|Set-Content -LiteralPath $registration -Encoding UTF8
    if(Test-Path -LiteralPath $target) {
        if($current) {
            $old=Join-Path $parent ('.ValProject-before-'+$Version+'-'+[guid]::NewGuid().ToString('N'))
            [IO.Directory]::Move($target,$old)
        }else{[IO.Directory]::Delete($target,$false)}
    }
    try{[IO.Directory]::Move($stage,$target);$stage=$null}
    catch{if($old -and -not(Test-Path -LiteralPath $target)){[IO.Directory]::Move($old,$target);$old=$null};throw}
    $committed=$true
    $record=Get-Content -LiteralPath $registration -Raw -Encoding UTF8|ConvertFrom-Json
    $record|Add-Member -NotePropertyName archive -NotePropertyValue $old -Force
    Write-InstallRecord (Join-Path $state 'version-installee.json') $record
    Remove-Item -LiteralPath $registration -Force
    if(-not $SansIntegrationWindows) {
        try {
            New-Item -Path 'HKCU:\Software\ValProject' -Force|Out-Null
            New-ItemProperty -LiteralPath 'HKCU:\Software\ValProject' -Name InstallDir -Value $target -PropertyType String -Force|Out-Null
            New-ItemProperty -LiteralPath 'HKCU:\Software\ValProject' -Name Version -Value $Version -PropertyType String -Force|Out-Null
            $shell=New-Object -ComObject WScript.Shell
            $shortcut=$shell.CreateShortcut((Join-Path ([Environment]::GetFolderPath('Desktop')) 'ValProject.lnk'))
            $shortcut.TargetPath=Join-Path $target 'ValProject.exe';$shortcut.WorkingDirectory=$target;$shortcut.IconLocation=(Join-Path $target 'logo.ico')+',0';$shortcut.Description='ValProject '+$Version+' by Squirr';$shortcut.Save()
        }catch{Write-Warning 'La version est installée, mais Windows nʼa pas permis de mettre à jour le raccourci ou le registre. Son emplacement reste mémorisé dans les données locales.'}
    }
    Write-Output "ValProject $Version installé : $target"
    if($old){Write-Output "Ancienne version conservée : $old"}
}catch {
    $failure=$_.Exception.Message
    if($_.Exception -is [OperationCanceledException]){Write-Host $failure;exit 1}
    $logPath=$null
    if(-not $Verifier -and -not $Plan) {
        try {
            $logs=Join-Path $env:LOCALAPPDATA 'ValProject/logs';New-Item -ItemType Directory -Force $logs|Out-Null
            $logPath=Join-Path $logs ('installation-'+(Get-Date -Format 'yyyyMMdd-HHmmss')+'.log')
            @('Installation ValProject interrompue',('Candidat : '+$Candidat),('Destination : '+$target),$failure,$_.ScriptStackTrace)|Set-Content -LiteralPath $logPath -Encoding UTF8
        }catch{}
    }
    Write-Host ('Installation interrompue : '+$failure) -ForegroundColor Yellow
    if($committed){Write-Host "La version a été copiée dans $target ; vérifiez lʼenregistrement de son emplacement."}
    if($old){Write-Host "Ancienne version conservée : $old"}
    if($logPath){Write-Host "Détails : $logPath"}
    exit 1
}finally {
    if($registration -and (Test-Path -LiteralPath $registration)) {
        $checkedRecord=Get-FullInstallerPath $registration
        if((Split-Path $checkedRecord) -ieq $state -and (Split-Path $checkedRecord -Leaf) -match '^installation-[a-f0-9]{32}\.tmp$'){Remove-Item -LiteralPath $checkedRecord -Force}
    }
    if($stage -and (Test-Path -LiteralPath $stage)) {
        $checked=Get-FullInstallerPath $stage;$parentChecked=Get-FullInstallerPath (Split-Path $target)
        if((Split-Path $checked) -ieq $parentChecked -and (Split-Path $checked -Leaf) -match '^\.ValProject-stage-[a-f0-9]{32}$'){Remove-Item -LiteralPath $checked -Recurse -Force}
    }
}

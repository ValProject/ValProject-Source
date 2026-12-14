function Get-ModScenarioCatalog {
    $file=Join-Path $Root 'scenarios/catalog.json'
    if(-not(Test-Path -LiteralPath $file)){return @()}
    foreach($entry in (Get-Content -LiteralPath $file -Raw -Encoding UTF8|ConvertFrom-Json)) { $entry }
}
function Get-ModScenario($number) {
    if(-not $TitleId){return $null}
    $file=Join-Path (Get-SaveProfileRoot 'Modded' $number) "$TitleId/valproject-scenario.json"
    if(Test-Path -LiteralPath $file){Get-Content -LiteralPath $file -Raw -Encoding UTF8|ConvertFrom-Json}
}
function New-ModScenario($request) {
    if($request.mode -cne 'Modded'){throw 'Les scénarios sont réservés aux sauvegardes moddées.'}
    $number=[int]$request.number
    if($number -notin 1,2){throw 'Emplacement invalide.'}
    if(Get-GameProcesses){throw 'Fermez le jeu avant de préparer une partie.'}
    if(Test-BenchmarkActive){throw 'Arrêtez le benchmark avant de préparer une partie.'}
    if(-not(Set-Title $s.GameDir)){throw 'Sélectionnez le dossier du jeu.'}
    if($TitleId -cne '7952987A'){throw 'Ces points de reprise nécessitent le titre 7952987A.'}
    if($request.wealth -notin 'Normal','Billion'){throw 'Montant de départ invalide.'}
    if($request.loadout -notin 'None','Street','Tactical','Heavy','Stealth'){throw 'Équipement invalide.'}
    $choices=@(Get-ModScenarioCatalog|Where-Object id -CEQ ([string]$request.checkpoint))
    if($choices.Count -ne 1){throw 'Point de reprise inconnu.'};$choice=$choices[0]
    if($choice.unlockAll){$request.wealth='Billion';$request.loadout='None'}
    $lock=Enter-SaveProfilesLock
    $stage=$null;$archive=$null;$target=$null;$moved=$false;$installed=$false
    try {
        if(Get-GameProcesses){throw 'Une partie vient de démarrer. Préparation annulée.'}
        $profile=Get-SaveProfileRoot 'Modded' $number;Assert-SaveTree $profile
        New-Item -ItemType Directory -Force $profile|Out-Null
        $target=Join-Path $profile $TitleId
        $stage=Join-Path $profile ('.scenario-'+[guid]::NewGuid().ToString('N'))
        New-Item -ItemType Directory $stage|Out-Null
        if($choice.id -ne 'new'){
            if($choice.file -notmatch '^[a-z0-9-]+\.zip$'){throw 'Archive de scénario invalide.'}
            $zip=Join-Path $Root ('scenarios/'+$choice.file)
            $hash=[Security.Cryptography.SHA256]::Create();$inputFile=[IO.File]::OpenRead($zip)
            try{$digest=[BitConverter]::ToString($hash.ComputeHash($inputFile)).Replace('-','')}finally{$inputFile.Dispose();$hash.Dispose()}
            if($digest -ine $choice.sha256){throw 'Archive du scénario endommagée.'}
            Add-Type -AssemblyName System.IO.Compression.FileSystem
            $reader=[IO.Compression.ZipFile]::OpenRead($zip)
            try {
                $total=0
                foreach($entry in $reader.Entries){
                    $relative=$entry.FullName.Replace('\','/')
                    if($relative -notmatch '^saves/0009000000000001/00000000-0000-0000-0000-00007952987a/SARC\d{4}~[a-f0-9]+/v\d+/(manifest|\d+)$'){throw 'Contenu inattendu dans le scénario.'}
                    $total+=$entry.Length;if($total -gt 16MB){throw 'Scénario trop volumineux.'}
                    $to=Join-Path $stage $relative
                    New-Item -ItemType Directory -Force (Split-Path $to)|Out-Null
                    [IO.Compression.ZipFileExtensions]::ExtractToFile($entry,$to,$false)
                }
            }finally{$reader.Dispose()}
            $data=Get-ChildItem -LiteralPath (Join-Path $stage 'saves') -Recurse -File|Where-Object Name -EQ '0'|Select-Object -First 1
            if(-not $data){throw 'Données de progression absentes.'}
            $bytes=[IO.File]::ReadAllBytes($data.FullName)
            if($bytes.Length -lt 368 -or [Text.Encoding]::ASCII.GetString($bytes,0,4) -cne 'ASAV'){throw 'Sauvegarde de scénario invalide.'}
        }
        $meta=@{checkpoint=$choice.id;label=$choice.label;progress=$choice.progress;wealth=[string]$request.wealth;loadout=[string]$request.loadout;created=(Get-Date -Format o);complete=[bool]$choice.unlockAll;experimental=[bool]$choice.experimental}
        $meta|ConvertTo-Json|Set-Content -LiteralPath (Join-Path $stage 'valproject-scenario.json') -Encoding UTF8
        @{name=[string]$choice.label;mode='Modded';number=$number;created=(Get-Date -Format o)}|ConvertTo-Json|Set-Content -LiteralPath (Join-Path $stage 'valproject-slot.json') -Encoding UTF8
        if(Test-Path -LiteralPath $target){
            $archiveRoot=Join-Path (Get-StateRoot) 'archives/Modded';New-Item -ItemType Directory -Force $archiveRoot|Out-Null
            $archive=Join-Path $archiveRoot ('scenario-slot'+$number+'-'+[guid]::NewGuid().ToString('N'))
            [IO.Directory]::Move($target,$archive);$moved=$true
        }
        [IO.Directory]::Move($stage,$target);$stage=$null;$installed=$true
        [pscustomobject]@{prepared=$true;mode='Modded';number=$number;scenario=$meta;archive=$archive;note='Point de reprise préparé. Les profils expérimentaux peuvent conserver certaines activités secondaires.'}
    }catch{
        if($moved -and -not $installed -and -not(Test-Path -LiteralPath $target)){[IO.Directory]::Move($archive,$target)}
        throw
    }finally{
        if($stage -and (Test-Path -LiteralPath $stage)){
            $resolved=[IO.Path]::GetFullPath($stage)
            $expected=[IO.Path]::GetFullPath((Get-SaveProfileRoot 'Modded' $number))+'\'
            if($resolved.StartsWith($expected,[StringComparison]::OrdinalIgnoreCase) -and (Split-Path $resolved -Leaf) -like '.scenario-*'){Remove-Item -LiteralPath $resolved -Recurse -Force}
        }
        $lock.Dispose()
    }
}

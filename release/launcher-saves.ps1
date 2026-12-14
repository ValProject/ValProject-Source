function Assert-SaveMode($mode) {
    if ($mode -notin 'Story','Modded') { throw 'Mode de sauvegarde invalide.' }
}
function Get-SaveProfileRoot($mode, [int]$number) {
    Assert-SaveMode $mode
    if ($number -notin 1,2) { throw 'Choisissez un emplacement 1 ou 2.' }
    Join-Path (Get-StateRoot) "save-slots\$mode\$number"
}
function Assert-SaveTree($path) {
    if (-not (Test-Path -LiteralPath $path)) { return }
    $items = @(Get-Item -LiteralPath $path -Force) + @(Get-ChildItem -LiteralPath $path -Recurse -Force -ErrorAction Stop)
    if (@($items | Where-Object { $_.Attributes -band [IO.FileAttributes]::ReparsePoint }).Count) { throw 'Un lien est présent dans la sauvegarde ; opération interrompue.' }
}
function Get-LegacyProfile($mode) {
    Join-Path (Get-StateRoot) $(if ($mode -eq 'Modded') { 'data-modded' } else { 'data-story' })
}
function Get-ReadableProfileRoot($mode,[int]$number) {
    $target = Get-SaveProfileRoot $mode $number
    if ($number -eq 1 -and $TitleId -and -not (Test-Path -LiteralPath (Join-Path $target $TitleId))) {
        $legacy = Get-LegacyProfile $mode
        if (Test-Path -LiteralPath (Join-Path $legacy $TitleId)) { return $legacy }
    }
    $target
}
function Get-ProfileMetadata($mode,[int]$number) {
    if (-not $TitleId) { return $null }
    $file = Join-Path (Get-SaveProfileRoot $mode $number) "$TitleId\valproject-slot.json"
    if (Test-Path -LiteralPath $file) {
        try { if ((Get-Item -LiteralPath $file).Length -le 16384) { Get-Content -LiteralPath $file -Raw -Encoding UTF8 | ConvertFrom-Json } } catch { }
    }
}
function Set-ProfileMetadata($mode,[int]$number,$name) {
    if (-not $TitleId) { throw 'Sélectionnez le dossier du jeu.' }
    $name = ([string]$name).Trim()
    if ($name.Length -gt 48 -or $name -match '[\x00-\x1f\x7f]') { throw 'Le nom doit contenir au maximum 48 caractères, sans retour à la ligne.' }
    $dir = Join-Path (Get-SaveProfileRoot $mode $number) $TitleId
    Assert-SaveTree (Get-SaveProfileRoot $mode $number)
    New-Item -ItemType Directory -Force $dir | Out-Null
    $file = Join-Path $dir 'valproject-slot.json'; $temporary = $file + '.' + [guid]::NewGuid().ToString('N') + '.tmp'
    $old = Get-ProfileMetadata $mode $number
    @{name=$name;mode=$mode;number=$number;created=$(if($old.created){$old.created}else{Get-Date -Format o})} | ConvertTo-Json | Set-Content -LiteralPath $temporary -Encoding UTF8
    if (Test-Path -LiteralPath $file) { [IO.File]::Replace($temporary,$file,[System.Management.Automation.Language.NullString]::Value) } else { [IO.File]::Move($temporary,$file) }
}
function Initialize-SaveProfile($settings) {
    if (-not $TitleId) { throw 'Sélectionnez le dossier du jeu.' }
    $mode = if ($settings.SessionMode -eq 'Modded') {'Modded'} else {'Story'}
    $key = $mode + 'Slot'; $number = [int]$settings[$key]
    $profileRoot = Get-SaveProfileRoot $mode $number; $target = Join-Path $profileRoot $TitleId
    Assert-SaveTree $profileRoot
    $migration = Join-Path $profileRoot ('.initialized-' + $TitleId)
    if (Test-Path -LiteralPath $target) {
        if (-not (Test-Path -LiteralPath $migration)) { Set-Content -LiteralPath $migration -Value 'ValProject save profile' -Encoding UTF8 }
        return
    }
    New-Item -ItemType Directory -Force $profileRoot | Out-Null
    $stage = Join-Path $profileRoot ('.initialisation-' + [guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory $stage | Out-Null
    if ($number -eq 1 -and -not (Test-Path -LiteralPath $migration)) {
        $legacy = Join-Path (Get-LegacyProfile $mode) $TitleId
        Assert-SaveTree $legacy
        foreach ($part in 'saves','storage','settings.ini','launcher-wrote.ini') {
            $from = Join-Path $legacy $part
            if (Test-Path -LiteralPath $from) { Copy-Item -LiteralPath $from -Destination (Join-Path $stage $part) -Recurse }
        }
    }
    [IO.Directory]::Move($stage,$target)
    Set-Content -LiteralPath $migration -Value 'ValProject save profile' -Encoding UTF8
    Set-ProfileMetadata $mode $number ''
}
function Read-SaveManifest($file) {
    if ((Get-Item -LiteralPath $file).Length -gt 65536) { return }
    $bytes = [IO.File]::ReadAllBytes($file); $at = 0
    $names = New-Object 'Collections.Generic.List[string]'
    while ($at -lt $bytes.Length) {
        if ($bytes.Length - $at -lt 4) { return }
        $length = [BitConverter]::ToUInt32($bytes,$at); $at += 4
        if ($length -gt 16384 -or $length -gt $bytes.Length - $at) { return }
        $names.Add([Text.Encoding]::UTF8.GetString($bytes,$at,[int]$length)); $at += $length
    }
    if ($names.Count -ge 3) { ,$names.ToArray() }
}
function Get-GameProgress($profileRoot) {
    if (-not $TitleId) { return $null }
    $saves = Join-Path $profileRoot "$TitleId\saves"
    if (-not (Test-Path -LiteralPath $saves)) { return $null }
    Assert-SaveTree $saves
    $records = New-Object 'Collections.Generic.List[object]'
    $containers = @(Get-ChildItem -LiteralPath $saves -Directory -Recurse | Where-Object Name -Match '^SARC\d{4}~')
    foreach ($container in $containers) {
        $version = Get-ChildItem -LiteralPath $container.FullName -Directory | Where-Object Name -Match '^v\d+$' | Sort-Object {[uint64]$_.Name.Substring(1)} -Descending | Select-Object -First 1
        if (-not $version) { continue }
        $manifest = Join-Path $version.FullName 'manifest'
        if (-not (Test-Path -LiteralPath $manifest)) { continue }
        try {
            $names = Read-SaveManifest $manifest
            if (-not $names -or $names[0] -notmatch '^SARC\d{4}$') { continue }
            $index = [Array]::IndexOf($names,'Save Game Data') - 2
            if ($index -lt 0) { continue }
            $file = Join-Path $version.FullName ([string]$index)
            $info = Get-Item -LiteralPath $file; $title = ''; $percent = $null; $saved = $info.LastWriteTimeUtc
            if ($info.Length -ge 368) {
                $stream = [IO.File]::Open($file,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::ReadWrite)
                try { $header = New-Object byte[] 368; $read = $stream.Read($header,0,368) } finally { $stream.Dispose() }
                if ($read -eq 368 -and [Text.Encoding]::ASCII.GetString($header,0,4) -eq 'ASAV' -and [BitConverter]::ToUInt32($header,4) -eq 2 -and [BitConverter]::ToUInt32($header,8) -eq 1 -and [BitConverter]::ToUInt32($header,12) -eq 3 -and [BitConverter]::ToUInt32($header,20) -eq 368 -and [Text.Encoding]::ASCII.GetString($header,296,8) -ceq $names[0]) {
                    $title = ([Text.Encoding]::Unicode.GetString($header,40,256) -split [char]0)[0]
                    $value = [BitConverter]::ToSingle($header,344)
                    if (-not [single]::IsNaN($value) -and -not [single]::IsInfinity($value) -and $value -ge 0 -and $value -le 100) { $percent = [math]::Round([double]$value,1) }
                    $unix = [BitConverter]::ToUInt64($header,32)
                    if ($unix -ge 946684800 -and $unix -lt 4102444800) { $saved = [datetime]::SpecifyKind([datetime]'1970-01-01',[DateTimeKind]::Utc).AddSeconds($unix) }
                }
            }
            $records.Add([pscustomobject]@{mission=$title;percent=$percent;saved=$saved.ToString('o');container=$names[0]})
        } catch { }
    }
    $records | Sort-Object saved -Descending | Select-Object -First 1
}
function Get-SaveProfiles($mode) {
    Assert-SaveMode $mode
    $profiles = foreach ($number in 1,2) {
        $profileRoot = Get-ReadableProfileRoot $mode $number
        $metadata = Get-ProfileMetadata $mode $number
        $progress = Get-GameProgress $profileRoot
        [pscustomobject]@{number=$number;mode=$mode;name=[string]$metadata.name;label=$(if($metadata.name){[string]$metadata.name}else{$(if($mode -eq 'Story'){'Histoire'}else{'Partie moddée'})+' '+$number});empty=($null -eq $progress);percent=$(if($progress){$progress.percent}else{0});mission=[string]$progress.mission;saved=$progress.saved;dataRoot=(Get-SaveProfileRoot $mode $number)}
    }
    [pscustomobject]@{mode=$mode;slots=@($profiles)}
}
function Enter-SaveProfilesLock {
    New-Item -ItemType Directory -Force (Get-StateRoot) | Out-Null
    try { [IO.File]::Open((Join-Path (Get-StateRoot) 'save-slots.lock'),[IO.FileMode]::OpenOrCreate,[IO.FileAccess]::ReadWrite,[IO.FileShare]::None) }
    catch { throw 'Une autre opération sur les sauvegardes est en cours.' }
}
function Reset-SaveProfile($mode,[int]$number) {
    $copy = [ordered]@{}; foreach($key in $s.Keys){$copy[$key]=$s[$key]}
    $copy.SessionMode=$mode; $copy[$mode+'Slot']=[string]$number
    Initialize-SaveProfile $copy
    $customName = [string](Get-ProfileMetadata $mode $number).name
    $profileRoot = Get-SaveProfileRoot $mode $number
    $target = Join-Path $profileRoot $TitleId
    $files = @(Get-ChildItem -LiteralPath $target -Recurse -File | Where-Object Name -ne 'valproject-slot.json')
    if (-not $files.Count) { return }
    $archiveRoot = Join-Path (Get-StateRoot) "archives\$mode"
    New-Item -ItemType Directory -Force $archiveRoot | Out-Null
    $archive = Join-Path $archiveRoot ($TitleId+'-slot'+$number+'-'+[guid]::NewGuid().ToString('N'))
    $resolved = [IO.Path]::GetFullPath($target)
    if (-not $resolved.StartsWith([IO.Path]::GetFullPath($profileRoot)+'\',[StringComparison]::OrdinalIgnoreCase)) { throw 'Dossier de sauvegarde hors du profil.' }
    [IO.Directory]::Move($resolved,$archive)
    Initialize-SaveProfile $copy
    if ($customName) { Set-ProfileMetadata $mode $number $customName }
}

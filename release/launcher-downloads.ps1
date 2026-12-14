function Find-QbitClient {
    $paths=New-Object 'Collections.Generic.List[string]'
    foreach($base in @($env:ProgramFiles,${env:ProgramFiles(x86)},(Join-Path $env:LOCALAPPDATA 'Programs'))){if($base){$paths.Add((Join-Path $base 'qBittorrent/qbittorrent.exe'))}}
    foreach($key in @('HKCU:\Software\Microsoft\Windows\CurrentVersion\App Paths\qbittorrent.exe','HKLM:\Software\Microsoft\Windows\CurrentVersion\App Paths\qbittorrent.exe')){
        $entry=Get-Item -LiteralPath $key -ErrorAction SilentlyContinue
        if($entry){$value=[string]$entry.GetValue('');if($value){$paths.Add($value.Trim('"'))}}
    }
    foreach($key in @('HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\qBittorrent','HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\qBittorrent','HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\qBittorrent')){
        $entry=Get-ItemProperty -LiteralPath $key -ErrorAction SilentlyContinue
        if($entry.InstallLocation){$paths.Add((Join-Path ([string]$entry.InstallLocation) 'qbittorrent.exe'))}
    }
    foreach($file in $paths|Select-Object -Unique){
        if([IO.Path]::GetFileName($file) -ieq 'qbittorrent.exe' -and (Test-Path -LiteralPath $file -PathType Leaf)){
            return [pscustomobject]@{installed=$true;path=[IO.Path]::GetFullPath($file);version=(Get-Item -LiteralPath $file).VersionInfo.ProductVersion}
        }
    }
    [pscustomobject]@{installed=$false;path='';version=''}
}
function Find-OtherTorrentClient {
    foreach($candidate in @(@('uTorrent',(Join-Path $env:APPDATA 'uTorrent/uTorrent.exe')),@('BitTorrent',(Join-Path $env:APPDATA 'BitTorrent/BitTorrent.exe')))){
        if(Test-Path -LiteralPath $candidate[1] -PathType Leaf){return [pscustomobject]@{name=$candidate[0];installed=$true}}
    }
    $null
}
function Get-QbitSetupRoot {Join-Path (Get-StateRoot) 'setup/qbittorrent'}
function Write-QbitJson($path,$value){
    New-Item -ItemType Directory -Force (Split-Path $path)|Out-Null
    $temporary=$path+'.'+[guid]::NewGuid().ToString('N')+'.tmp'
    $value|ConvertTo-Json -Depth 7|Set-Content -LiteralPath $temporary -Encoding UTF8
    if(Test-Path -LiteralPath $path){[IO.File]::Replace($temporary,$path,[System.Management.Automation.Language.NullString]::Value)}else{[IO.File]::Move($temporary,$path)}
}
function Get-QbitInstallJob {
    $base=Get-QbitSetupRoot;$current=Join-Path $base 'current.json'
    if(-not(Test-Path -LiteralPath $current)){return [pscustomobject]@{status='idle'}}
    $owner=Get-Content -LiteralPath $current -Raw -Encoding UTF8|ConvertFrom-Json
    if($owner.id -notmatch '^[a-f0-9]{32}$'){throw 'Identifiant dʼinstallation invalide.'}
    $file=Join-Path (Join-Path $base $owner.id) 'state.json'
    $state=Get-Content -LiteralPath $file -Raw -Encoding UTF8|ConvertFrom-Json
    if($state.status -in 'preparing','installing','checking'){
        $process=Get-Process -Id $owner.pid -ErrorAction SilentlyContinue
        if(-not $process -or $process.StartTime.ToUniversalTime().ToFileTimeUtc().ToString() -cne $owner.startTicks){
            $state.status='failed';$state.message='Le programme dʼinstallation est arrêté. Vous pouvez réessayer ou utiliser le site officiel.'
            Write-QbitJson $file $state
        }
    }
    $state
}
function Get-QbitSetupStatus {
    $winget=Get-Command winget.exe -CommandType Application -ErrorAction SilentlyContinue|Select-Object -First 1
    [pscustomobject]@{client=(Find-QbitClient);otherClient=(Find-OtherTorrentClient);wingetAvailable=[bool]$winget;job=(Get-QbitInstallJob)}
}
function Start-QbitInstallation {
    if((Find-QbitClient).installed){return Get-QbitSetupStatus}
    $lock=Enter-SaveProfilesLock
    try {
        if((Get-QbitInstallJob).status -in 'preparing','installing','checking'){return Get-QbitSetupStatus}
        $winget=Get-Command winget.exe -CommandType Application -ErrorAction SilentlyContinue|Select-Object -First 1
        if(-not $winget){throw 'WinGet est indisponible sur ce PC. Utilisez le bouton Site officiel pour installer qBittorrent.'}
        $id=[guid]::NewGuid().ToString('N');$job=Join-Path (Get-QbitSetupRoot) $id
        New-Item -ItemType Directory -Force $job|Out-Null
        Write-QbitJson (Join-Path $job 'job.json') @{id=$id;stateRoot=(Get-StateRoot);winget=$winget.Source}
        Write-QbitJson (Join-Path $job 'state.json') @{id=$id;status='preparing';message='Préparation de qBittorrent depuis le catalogue WinGet';client=$null}
        $worker=Join-Path $Root 'qbit-install-worker.ps1'
        $process=Start-Process -FilePath (Join-Path $PSHOME 'powershell.exe') -ArgumentList '-NoProfile','-NonInteractive','-ExecutionPolicy','Bypass','-File',('"'+$worker+'"'),'-JobPath',('"'+$job+'"') -WindowStyle Hidden -PassThru
        [void]$process.Handle
        Write-QbitJson (Join-Path (Get-QbitSetupRoot) 'current.json') @{id=$id;pid=$process.Id;startTicks=$process.StartTime.ToUniversalTime().ToFileTimeUtc().ToString()}
        Get-QbitSetupStatus
    } finally {$lock.Dispose()}
}
function Invoke-QbitSetup($request) {
    switch([string]$request.action){
        'status' {Get-QbitSetupStatus}
        'install' {Start-QbitInstallation}
        'open' {
            $client=Find-QbitClient
            if(-not $client.installed){throw 'Installez qBittorrent avant de lʼouvrir.'}
            Start-Process -FilePath $client.path|Out-Null
            Get-QbitSetupStatus
        }
        default {throw 'Action dʼassistant inconnue.'}
    }
}

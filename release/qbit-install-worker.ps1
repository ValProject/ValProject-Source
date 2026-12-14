param([Parameter(Mandatory=$true)][string]$JobPath)
$ErrorActionPreference='Stop';$ProgressPreference='SilentlyContinue'
$JobPath=[IO.Path]::GetFullPath($JobPath)
$config=Get-Content -LiteralPath (Join-Path $JobPath 'job.json') -Raw -Encoding UTF8|ConvertFrom-Json
if($config.id -notmatch '^[a-f0-9]{32}$' -or (Split-Path $JobPath -Leaf) -cne $config.id){throw 'Dossier dʼinstallation invalide.'}
function Get-StateRoot {[IO.Path]::GetFullPath([string]$config.stateRoot)}
. (Join-Path $PSScriptRoot 'launcher-downloads.ps1')
$stateFile=Join-Path $JobPath 'state.json'
try {
    if(-not (Find-QbitClient).installed){
        Write-QbitJson $stateFile @{id=$config.id;status='installing';message='Téléchargement et installation de qBittorrent. Validez la demande Windows si elle apparaît.';client=$null}
        $log=Join-Path $JobPath 'winget.log'
        $arguments=@('install','--id','qBittorrent.qBittorrent','--exact','--source','winget','--accept-package-agreements','--accept-source-agreements','--silent','--disable-interactivity')
        $process=Start-Process -FilePath $config.winget -ArgumentList $arguments -WindowStyle Hidden -RedirectStandardOutput $log -RedirectStandardError ($log+'.err') -PassThru
        [void]$process.Handle;$process.WaitForExit()
        if($process.ExitCode -ne 0){throw ('WinGet a interrompu lʼinstallation (code '+$process.ExitCode+'). Le journal est disponible dans '+$JobPath)}
    }
    Write-QbitJson $stateFile @{id=$config.id;status='checking';message='Vérification de qBittorrent';client=$null}
    $client=Find-QbitClient
    if(-not $client.installed){throw 'qBittorrent reste introuvable. Actualisez la détection ou utilisez le site officiel.'}
    Write-QbitJson $stateFile @{id=$config.id;status='completed';message='qBittorrent est installé. Vous pouvez passer au tutoriel.';client=$client}
} catch {
    Write-QbitJson $stateFile @{id=$config.id;status='failed';message=$_.Exception.Message;client=$null}
}

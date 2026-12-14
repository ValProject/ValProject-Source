function Write-SessionJson($path,$value) {
    $temporary=$path+'.'+[guid]::NewGuid().ToString('N')+'.tmp'
    $value|ConvertTo-Json -Depth 6|Set-Content -LiteralPath $temporary -Encoding UTF8
    if(Test-Path -LiteralPath $path){[IO.File]::Replace($temporary,$path,[System.Management.Automation.Language.NullString]::Value)}else{[IO.File]::Move($temporary,$path)}
}
function New-LaunchSession($settings) {
    $sessionId=[guid]::NewGuid().ToString('N')
    $directory=Join-Path (Get-StateRoot) ('sessions/'+$sessionId)
    New-Item -ItemType Directory -Force $directory|Out-Null
    $mode=if($settings.SessionMode -eq 'Modded'){'Modded'}else{'Story'}
    [pscustomobject]@{id=$sessionId;directory=$directory;mode=$mode;slot=[int]$settings[$mode+'Slot'];engine=[IO.Path]::GetFullPath($Exe)}
}
function Register-LaunchSession($session,$engine) {
    [void]$engine.Handle
    $session|Add-Member -NotePropertyName pid -NotePropertyValue $engine.Id -Force
    $session|Add-Member -NotePropertyName startTicks -NotePropertyValue ($engine.StartTime.ToUniversalTime().ToFileTimeUtc().ToString()) -Force
    Write-SessionJson (Join-Path (Get-StateRoot) 'active-session.json') $session
}
function Get-OwnedSession($id,[int]$processId) {
    $file=Join-Path (Get-StateRoot) 'active-session.json'
    if(-not(Test-Path -LiteralPath $file)){throw 'Cette partie ne dispose pas du contrôle de sauvegarde ValProject. Relancez-la avec cette version.'}
    $session=Get-Content -LiteralPath $file -Raw -Encoding UTF8|ConvertFrom-Json
    if($id -notmatch '^[a-f0-9]{32}$' -or $session.id -cne $id -or $session.pid -ne $processId){throw 'La partie a changé depuis la confirmation. Aucune fermeture effectuée.'}
    $expected=Join-Path (Get-StateRoot) ('sessions/'+$id)
    if([IO.Path]::GetFullPath($session.directory) -ine [IO.Path]::GetFullPath($expected) -or [IO.Path]::GetFullPath($session.engine) -ine [IO.Path]::GetFullPath($Exe)){throw 'La session appartient à une autre installation.'}
    $engine=Get-Process -Id $processId -ErrorAction SilentlyContinue
    if(-not $engine -or $engine.Path -ine $session.engine -or $engine.StartTime.ToUniversalTime().ToFileTimeUtc().ToString() -cne $session.startTicks){throw 'Cette partie est déjà terminée ou le processus a changé.'}
    $ready=Join-Path $expected 'ready.txt'
    $handshake=if(Test-Path -LiteralPath $ready){@(Get-Content -LiteralPath $ready)}else{@()}
    if($handshake.Count -ne 2 -or $handshake[0] -cne '1' -or $handshake[1] -cne [string]$processId){throw 'Le moteur ne confirme pas encore le contrôle de sauvegarde. Attendez la fin de son démarrage.'}
    [pscustomobject]@{session=$session;engine=$engine}
}
function Stop-SavedSession($id,[int]$processId) {
    if(Test-BenchmarkActive){throw 'Un benchmark est actif. Utilisez son bouton Arrêter.'}
    $owned=Get-OwnedSession $id $processId
    $directory=$owned.session.directory;$engine=$owned.engine
    [void]$engine.Handle
    $requestId=[guid]::NewGuid().ToString('N')
    $temporary=Join-Path $directory ($requestId+'.tmp')
    [IO.File]::WriteAllText($temporary,"save-and-close`n$requestId`n",(New-Object Text.UTF8Encoding($false)))
    $requestFile=Join-Path $directory 'request.txt'
    if(Test-Path -LiteralPath $requestFile){[IO.File]::Replace($temporary,$requestFile,[System.Management.Automation.Language.NullString]::Value)}else{[IO.File]::Move($temporary,$requestFile)}
    $clock=[Diagnostics.Stopwatch]::StartNew();$acknowledged=$false
    try {
        while($clock.Elapsed.TotalSeconds -lt 75){
            $response=Join-Path $directory 'response.txt'
            if(Test-Path -LiteralPath $response){
                $reply=@(Get-Content -LiteralPath $response)
                if($reply.Count -eq 2 -and $reply[1] -ceq $requestId){
                    if($reply[0] -ceq 'saved'){$acknowledged=$true;break}
                    if($reply[0] -ceq 'refused'){throw 'Le jeu refuse la sauvegarde dans cette situation. La partie reste ouverte.'}
                    throw 'La sauvegarde nʼa pas été confirmée. Aucune fermeture forcée ; réessayez depuis une scène jouable.'
                }
            }
            if($engine.HasExited){throw 'Le moteur est sorti avant la confirmation de sauvegarde. Consultez le journal.'}
            Start-Sleep -Milliseconds 100;$engine.Refresh()
        }
        if(-not $acknowledged){throw 'Délai de sauvegarde dépassé. La fermeture forcée est désactivée.'}
        if(-not $engine.WaitForExit(30000)){throw 'La sauvegarde est écrite, mais le jeu ne confirme pas encore sa fermeture. Aucun arrêt forcé.'}
        if($engine.ExitCode -ne 0){throw ('La sauvegarde est écrite, mais le moteur est sorti avec une erreur ('+$engine.ExitCode+').')}
        $file=Join-Path (Get-StateRoot) 'active-session.json'
        if(Test-Path -LiteralPath $file){$latest=Get-Content -LiteralPath $file -Raw -Encoding UTF8|ConvertFrom-Json;if($latest.id -ceq $id){Remove-Item -LiteralPath $file -Force}}
        [pscustomobject]@{saved=$true;closed=$true;mode=$owned.session.mode;slot=$owned.session.slot}
    } finally {
        if(-not $acknowledged){[IO.File]::WriteAllText((Join-Path $directory 'cancel.txt'),$requestId)}
    }
}

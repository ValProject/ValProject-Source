function Find-LocalInstallations($requestedRoot) {
    $seeds=$(if($requestedRoot){@($requestedRoot)}else{@($s.GameDir,(Split-Path $Root), (Join-Path ([Environment]::GetFolderPath('Desktop')) 'Gta6'))}) | Where-Object {$_ -and (Test-Path -LiteralPath $_ -PathType Container)} | Select-Object -Unique
    $queue=New-Object 'Collections.Generic.Queue[object]';$seen=@{};$found=New-Object 'Collections.Generic.List[object]'
    foreach($seed in $seeds){$queue.Enqueue(@{Path=[IO.Path]::GetFullPath($seed);Depth=0})}
    $clock=[Diagnostics.Stopwatch]::StartNew();$scanned=0
    while($queue.Count -and $scanned -lt 800 -and $clock.Elapsed.TotalSeconds -lt 6){
        $next=$queue.Dequeue();$path=$next.Path
        if($seen.ContainsKey($path)){continue};$seen[$path]=$true;$scanned++
        $entry=Get-Item -LiteralPath $path -Force -ErrorAction SilentlyContinue
        if(-not $entry -or ($entry.Attributes -band [IO.FileAttributes]::ReparsePoint)){continue}
        $title=Read-TitleInfo $path
        if($title){$found.Add([pscustomobject]@{path=$path;executable=$title.Exe;titleId=$title.TitleId;complete=[bool](Test-Path -LiteralPath (Join-Path $path $title.Exe) -PathType Leaf)});continue}
        if($next.Depth -lt 3){Get-ChildItem -LiteralPath $path -Directory -ErrorAction SilentlyContinue | Where-Object {$_.Name -notin 'node_modules','.git','Windows','AppData','$Recycle.Bin','cache','target'} | ForEach-Object {$queue.Enqueue(@{Path=$_.FullName;Depth=$next.Depth+1})}}
    }
    [pscustomobject]@{candidates=@($found.ToArray());scanned=$scanned;elapsedSeconds=[math]::Round($clock.Elapsed.TotalSeconds,2);limited=($queue.Count -gt 0)}
}

function Get-InstallationDiagnostic($hw,$settings) {
    $checks=New-Object 'Collections.Generic.List[object]'
    function Add-Check($id,$label,$ok,$detail,$required=$true){
        $checks.Add([pscustomobject]@{id=$id;label=$label;status=$(if($ok){'ok'}elseif($required){'error'}else{'warning'});detail=[string]$detail})
    }
    $title=Read-TitleInfo $settings.GameDir
    $gameExe=if($title){Join-Path $settings.GameDir $title.Exe}else{''}
    Add-Check 'manifest' 'Configuration du jeu' ([bool]$title) $(if($title){"Titre $($title.TitleId)"}else{'MicrosoftGame.Config introuvable'})
    Add-Check 'game' 'Exécutable du jeu' ($gameExe -and (Test-Path -LiteralPath $gameExe -PathType Leaf)) $(if($title){$title.Exe}else{'Choisissez une installation complète'})
    Add-Check 'engine' 'Moteur ValProject' (Test-Path -LiteralPath $Exe -PathType Leaf) 'bin/ValProject.Engine.exe'
    Add-Check 'sdk' 'DirectX 12 Agility SDK' (Test-Path -LiteralPath (Join-Path $Bin 'D3D12/D3D12Core.dll') -PathType Leaf) 'Composant du moteur réparable depuis Outils'
    Add-Check 'gpu' 'Carte graphique' ([bool]$hw.Gpu) "$($hw.Gpu) · $(Get-GpuVendor $hw) · $($hw.VramGB) Go"
    Add-Check 'ram' 'Mémoire système' ($hw.RamGB -ge 16) "$($hw.RamGB) Go RAM" $false
    $menu=Join-Path $Root 'vise-patched/vise-menu.asi'
    Add-Check 'menu' 'ValMod · menu F5' (Test-Path -LiteralPath $menu -PathType Leaf) 'Plugin personnalisé conservant le runtime VISE' $false
    Add-Check 'space' 'Espace disque libre' $true $(try {$drive=New-Object IO.DriveInfo ([IO.Path]::GetPathRoot($Root));"$([math]::Round($drive.AvailableFreeSpace/1GB,1)) Go sur le disque du loader"}catch{'Non disponible'}) $false
    $driver=Get-CimInstance Win32_VideoController -ErrorAction SilentlyContinue | Where-Object Name -eq $hw.Gpu | Select-Object -First 1
    [pscustomobject]@{checks=@($checks.ToArray());vendor=(Get-GpuVendor $hw);driver=[string]$driver.DriverVersion;hardware=$hw;windowsVersion=[Environment]::OSVersion.VersionString;is64Bit=[Environment]::Is64BitProcess;engineVersion=$Version;generated=(Get-Date -Format o);session=$settings.SessionMode;dataRoot=(Get-DataRoot $settings);cache=$Cache;environment=(Get-Launch $hw $settings).Env;ready=(@($checks | Where-Object status -eq 'error').Count -eq 0)}
}

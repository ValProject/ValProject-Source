param([string]$Module=(Join-Path $PSScriptRoot '../../release/launcher-benchmark.ps1'))
$ErrorActionPreference='Stop'
. $Module
function Assert($condition,$text){if(-not $condition){throw $text}}
$rows=@(10000,20000,50000,60000,100000,200000)|ForEach-Object{[pscustomobject]@{frame_us=$_}}
$stats=Get-BenchmarkStatistics $rows
Assert ($stats.frames -eq 6 -and $stats.avgFps -eq 13.64) 'FPS must be total frames / total duration, not average reciprocal FPS.'
Assert ($stats.over50 -eq 3 -and $stats.over100 -eq 1) 'Strict 50/100 ms boundaries.'
Assert ($stats.medianMs -eq 50 -and $stats.p90Ms -eq 200 -and $stats.p99Ms -eq 200 -and $stats.low1Fps -eq 5) 'Real percentiles and slowest 1 percent.'
Assert ($stats.under50Percent -eq 50 -and $stats.between50And100Percent -eq 33.33 -and $stats.over100Percent -eq 16.67) 'Frame distribution.'
Assert ($null -eq (Get-BenchmarkStatistics @())) 'No invented metrics for an empty run.'
'PASS: exact weighted FPS, nearest-rank percentiles, 1-percent low, strict hitch thresholds, distribution and no-data handling.'
$config=[pscustomobject]@{id='11111111111111111111111111111111';version='2.4.0';created='fixture';hardware=@{};settings=@{};sourceMode='Story';sourceSlot=1;passes=3;target=30}
$runs=@([pscustomobject]@{number=1;status='completed';metrics=$stats;visualReview='unrated'},[pscustomobject]@{number=2;status='completed';metrics=$stats;visualReview='unrated'},[pscustomobject]@{number=3;status='failed';metrics=$null;visualReview='unrated'})
$report=New-BenchmarkReport $config $runs $rows 'failed'
Assert ($report.completedPasses -eq 2 -and $report.reliabilityPercent -eq 66.7 -and $report.score -eq 51.1) ('Auditable partial-run score: '+($report|ConvertTo-Json -Compress -Depth 4))
Assert ($null -eq $report.graphicsPercent) 'Do not invent a graphics quality score.'
'PASS: reliability counts successful passes, partial scores follow the declared formula, graphics is unmeasured by default.'
$testRoot=Join-Path $env:TEMP ('valproject-bench-test-'+[guid]::NewGuid().ToString('N'));New-Item -ItemType Directory -Force $testRoot|Out-Null
function Get-StateRoot {$testRoot}
try{
    $job=Get-BenchmarkJob $config.id;Write-BenchmarkJson (Join-Path $job 'report.json') $report
    Write-BenchmarkJson (Join-Path (Get-BenchmarkRoot) 'current.json') @{id=$config.id;pid=0;started=(Get-Date -Format o)}
    Write-BenchmarkJson (Join-Path $job 'state.json') @{id=$config.id;status='failed';progress=66}
    $next=Update-BenchmarkReview $config.id 1 'clean';Assert ($next.report.graphicsPercent -eq 100) 'First explicit manual review.'
    $next=Update-BenchmarkReview $config.id 2 'major';Assert ($next.report.graphicsPercent -eq 50) 'Rated passes only.'
    Assert ($next.report.score -eq $report.score) 'Manual graphics observation must not silently alter the measured score.'
    $rejected=$false;try{Get-BenchmarkJob '../outside'|Out-Null}catch{$rejected=$true};Assert $rejected 'Reject job path traversal.'
    'PASS: manual graphics results remain separate from measured scores; atomic reports round-trip; job identifiers reject traversal.'
}finally{
    $path=[IO.Path]::GetFullPath($testRoot)
    if($path.StartsWith([IO.Path]::GetFullPath($env:TEMP)+'\',[StringComparison]::OrdinalIgnoreCase) -and (Split-Path $path -Leaf) -like 'valproject-bench-test-*'){Remove-Item -LiteralPath $path -Recurse -Force}
}

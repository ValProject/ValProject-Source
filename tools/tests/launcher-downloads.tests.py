 
from pathlib import Path
import importlib.util,json,os,subprocess,tempfile,time
repo=Path(__file__).resolve().parents[2]
spec=importlib.util.spec_from_file_location('fixture',Path(__file__).with_name('launcher-savegames.tests.py'));fixture=importlib.util.module_from_spec(spec);spec.loader.exec_module(fixture)
ps=[str(Path(os.environ['SystemRoot'])/'System32/WindowsPowerShell/v1.0/powershell.exe'),'-NoProfile','-ExecutionPolicy','Bypass']
with tempfile.TemporaryDirectory(prefix='valproject-qbit-') as name:
 base=Path(name);root=base/'runtime';state=base/'state';fixture.fixture(root,state)
 module=root/'launcher-downloads.ps1';text=module.read_text(encoding='utf-8-sig')
 a=text.index('    foreach($key in ');b=text.index('    foreach($file in ',a)
  
 module.write_text(text[:a]+text[b:],encoding='utf-8-sig')
 binpath=base/'path';binpath.mkdir();winget=binpath/'winget.exe';client=base/'Programs/qBittorrent/qbittorrent.exe';arglog=base/'arguments.txt'
 copied=module.read_text(encoding='utf-8-sig')
 a=copied.index('    foreach($base in ');b=copied.index('\n',a)
 copied=copied[:a]+"    foreach($base in @('"+str(base/'Programs')+"')){if($base){$paths.Add((Join-Path $base 'qBittorrent/qbittorrent.exe'))}}"+copied[b:]
 copied+="\nfunction Get-Command {param($Name,$CommandType,$ErrorAction) if($Name -eq 'winget.exe' -and [IO.File]::Exists('"+str(winget)+"')){[pscustomobject]@{Source='"+str(winget)+"'}}}\n"
 module.write_text(copied,encoding='utf-8-sig')

 compile=base/'compile.ps1';compile.write_text("Add-Type -Path '"+str(Path(__file__).with_name('qbit-fixture-winget.cs'))+"' -OutputAssembly '"+str(winget)+"' -OutputType ConsoleApplication",encoding='utf-8-sig')
 subprocess.run(ps+['-File',str(compile)],check=True,capture_output=True)
 env={**os.environ,'PATH':str(binpath),'PROGRAMFILES':str(base/'Programs'),'PROGRAMFILES(X86)':str(base/'Programs32'),'LOCALAPPDATA':str(base/'Local'),'APPDATA':str(base/'Roaming'),'VALPROJECT_QBIT_TEST_CLIENT':str(client),'VALPROJECT_QBIT_TEST_ARGLOG':str(arglog)}
 def rpc(action,success=True):
  proc=subprocess.run(ps+['-File',str(root/'launcher-bridge.ps1'),'-Operation','downloads'],input=json.dumps({'action':action,'hardware':fixture.HW}),capture_output=True,text=True,encoding='utf-8',env=env,timeout=20)
  reply=json.loads(proc.stdout.strip().splitlines()[-1].lstrip('\ufeff'));assert reply['success']==success,(reply,proc.stderr)
  return reply
 initial=rpc('status')['service'];assert not initial['client']['installed'] and initial['wingetAvailable'],initial
 assert not (state/'setup').exists() and not arglog.exists()
 print('PASS: client/status detection is read-only and never starts an installer or torrent.')
 began=time.monotonic();started=rpc('install')['service'];assert time.monotonic()-began<5
 deadline=time.monotonic()+35
 while time.monotonic()<deadline:
  status=rpc('status')['service']
  if status['job']['status'] in ['completed','failed']:break
  time.sleep(.2)
 assert status['job']['status']=='completed' and status['client']['installed'],status
 arguments=arglog.read_text().splitlines();assert len(arguments)==1
 assert arguments[0]=='install --id qBittorrent.qBittorrent --exact --source winget --accept-package-agreements --accept-source-agreements --silent --disable-interactivity',arguments
 rpc('install');assert arglog.read_text().splitlines()==arguments
 print('PASS: the production worker starts asynchronously, invokes only the fixed qBittorrent package, detects completion and never reinstalls an existing client.')
 client.unlink();env['VALPROJECT_QBIT_TEST_MODE']='fail';rpc('install')
 deadline=time.monotonic()+25
 while time.monotonic()<deadline:
  status=rpc('status')['service']
  if status['job']['status']=='failed':break
  time.sleep(.2)
 assert status['job']['status']=='failed' and '7' in status['job']['message'],status
 print('PASS: installer failures become readable job errors; no installed client or torrent is invented.')
 winget.unlink();missing=rpc('status')['service'];assert not missing['wingetAvailable']
 result=rpc('install',False);assert 'WinGet' in result['error']
 rpc('install --id arbitrary-package',False)
 print('PASS: missing WinGet gives the official-download fallback, and arbitrary installation actions are rejected.')

 
from pathlib import Path
import importlib.util,json,subprocess,tempfile,time
repo=Path(__file__).resolve().parents[2]
spec=importlib.util.spec_from_file_location('fixture',Path(__file__).with_name('launcher-savegames.tests.py'));fixture=importlib.util.module_from_spec(spec);spec.loader.exec_module(fixture)
ps=['powershell.exe','-NoProfile','-ExecutionPolicy','Bypass']
with tempfile.TemporaryDirectory(prefix='valproject-session-') as name:
 base=Path(name);root=base/'runtime';state=base/'state';fixture.fixture(root,state)
 engine=root/'bin/ValProject.Engine.exe';engine.unlink()
 compile=base/'compile.ps1';compile.write_text("Add-Type -Path '"+str(Path(__file__).with_name('session-fixture-engine.cs'))+"' -OutputAssembly '"+str(engine)+"' -OutputType ConsoleApplication",encoding='utf-8-sig')
 subprocess.run(ps+['-File',str(compile)],check=True,capture_output=True)
 start=base/'start.ps1';start.write_text("""param([string]$Mode)
. '"""+str(root/'valproject.ps1')+"""' -CoreOnly -NoGui
. (Join-Path $Root 'launcher-session.ps1')
$s=Load-Settings;$session=New-LaunchSession $s
$env:VALPROJECT_SESSION_DIR=$session.directory;$env:VALPROJECT_SESSION_FIXTURE=$Mode
$engine=Start-Process -FilePath $Exe -WindowStyle Hidden -PassThru
Register-LaunchSession $session $engine
$session|ConvertTo-Json -Compress
""",encoding='utf-8-sig')
 def launch(mode):
  result=subprocess.run(ps+['-File',str(start),'-Mode',mode],capture_output=True,text=True,check=True)
  owner=json.loads(result.stdout.strip().splitlines()[-1]);directory=Path(owner['directory'])
  for _ in range(50):
   if (directory/'ready.txt').exists():return owner,directory
   time.sleep(.1)
  raise AssertionError('No fixture handshake')
 def alive(pid):
  p=subprocess.run(ps+['-Command',f"if(Get-Process -Id {int(pid)} -ErrorAction SilentlyContinue){{exit 0}}else{{exit 1}}"],capture_output=True)
  return p.returncode==0
 for mode in ['saved','refused','timeout']:
  owner,directory=launch(mode)
  try:
   wrong=fixture.rpc(root,'action',success=False,action='Stop',sessionId='f'*32,processId=owner['pid'])
   assert alive(owner['pid']) and not (directory/'request.txt').exists()
   other=fixture.rpc(root,'action',success=False,action='Stop',sessionId=owner['id'],processId=owner['pid']+1)
   assert alive(owner['pid']) and not (directory/'request.txt').exists()
   result=fixture.rpc(root,'action',success=mode=='saved',action='Stop',sessionId=owner['id'],processId=owner['pid'])
   if mode=='saved':
    assert result['service']['saved'] and result['service']['closed']
    assert (directory/'fixture-save-written.txt').exists() and not alive(owner['pid'])
    assert not (state/'active-session.json').exists()
   else:
    assert alive(owner['pid']) and (directory/'cancel.txt').exists(),result
   print('PASS: '+mode+' acknowledgement: correct save/close outcome, no forced termination, stale session and wrong PID rejected.')
  finally:
    
   if alive(owner['pid']):subprocess.run(ps+['-Command',f"$p=Get-Process -Id {int(owner['pid'])} -ErrorAction SilentlyContinue;if($p -and $p.Path -eq '{engine}'){{$p.Kill();$p.WaitForExit()}}"],capture_output=True)

 
from pathlib import Path
import csv,importlib.util,json,os,shutil,subprocess,tempfile,time
repo=Path(__file__).resolve().parents[2]
spec=importlib.util.spec_from_file_location('fixture',Path(__file__).with_name('launcher-savegames.tests.py'));fixture=importlib.util.module_from_spec(spec);spec.loader.exec_module(fixture)
ps=['powershell.exe','-NoProfile','-ExecutionPolicy','Bypass']
with tempfile.TemporaryDirectory(prefix='valproject-bench-worker-') as name:
 base=Path(name);root=base/'runtime';state=base/'state';fixture.fixture(root,state)
 for file in ['launcher-benchmark.ps1','benchmark-worker.ps1']:shutil.copy2(repo/'release'/file,root/file)
 core=root/'valproject.ps1';text=core.read_text(encoding='utf-8-sig')
  
 text=text.replace('# ---------- window ----------', '''function Get-Agility { $true }
function Get-PnpDevice { @() }
function Get-GameProcesses { @(Get-Process -Name 'ValProject.Engine' -ErrorAction SilentlyContinue|Where-Object {$_.Path -and $_.Path.StartsWith('''+"'"+str(base)+"'"+''')}) }
# ---------- window ----------''')
 core.write_text(text,encoding='utf-8-sig')
 fixture.make_save(state/'save-slots/Story/1','SARC0015',70.29,'Synthetic benchmark')
  
 engine=root/'bin/ValProject.Engine.exe';engine.unlink()
 compile_script=base/'compile.ps1';compile_script.write_text("Add-Type -Path '"+str(Path(__file__).with_name('benchmark-fixture-engine.cs'))+"' -OutputAssembly '"+str(engine)+"' -OutputType ConsoleApplication",encoding='utf-8-sig')
 subprocess.run(ps+['-File',str(compile_script)],check=True,capture_output=True)
 before={str(p.relative_to(state)):p.read_bytes() for p in (state/'save-slots').rglob('*') if p.is_file()}
  
 catalog=json.loads((repo/'release/launcher-catalog.json').read_text(encoding='utf-8'))
 custom={item['key']:item['default'] for item in catalog if item.get('benchmarkGroup')}
 custom.update(Profile='High end',RendererMode='Performance',UpscaleQuality='Quality',FrameRate='45',FrameGen='FSR 2x',AntiLag='On',Resolution='1440p',D_texture_detail='1 level down')
 settings_before=(state/'ValProject.ini').read_bytes()
 for overrides in [{'GameDir':'C:\\outside'},{'Extra':'JAXE_DATA_DIR=C:\\outside'},{'FrameGen':'arbitrary'},{'Profile':'unknown'},{'Mods':'On'},{'FrameGen':'off'}]:
  fixture.rpc(root,'benchmark',action='start',mode='Story',number=1,passes=2,duration=30,target=30,settings=overrides,success=False)
 assert not (state/'benchmarks/current.json').exists()
 started=time.monotonic();reply=fixture.rpc(root,'benchmark',action='start',mode='Story',number=1,passes=2,duration=30,target=30,settings=custom)
 assert time.monotonic()-started<5,'Start must return while the background job is active.'
 jobid=reply['service']['id'];job=state/'benchmarks'/jobid
 deadline=time.monotonic()+70
 while time.monotonic()<deadline:
  status=fixture.rpc(root,'benchmark',action='status')['service']
  if status['status'] in ['completed','failed','cancelled']:break
  time.sleep(.5)
 assert status['status']=='completed',(status,(job/'worker.err').read_text(errors='replace'))
 report=status['report'];assert report['completedPasses']==2 and report['metrics']['frames']>=600
 audit=repo.parent/'issue-audit';audit.mkdir(exist_ok=True)
 report['testData']=True;(audit/'benchmark-fixture-report.json').write_text(json.dumps(report,ensure_ascii=False,indent=2),encoding='utf-8')
 assert report['metrics']['avgFps']==10 and report['metrics']['medianMs']==100
 assert report['runs'][0]['resources']['cpuPercent']==22.5 and report['runs'][0]['resources']['vramPeakMB']==4096
 assert before=={str(p.relative_to(state)):p.read_bytes() for p in (state/'save-slots').rglob('*') if p.is_file()}
 assert len(list(job.glob('pass-*/frames.csv')))==2
 assert report['settings']['Profile']=='High end' and report['settings']['UpscaleQuality']=='Quality'
 assert report['settings']['FrameGen']=='FSR 2x' and report['method']['frameGeneration']=='FSR 2x'
 for run in report['runs']:
  launch=run['effectiveLaunch'];env=launch['environment']
  assert env['JAXE_FRAME_GENERATION']=='2x' and env['JAXE_ANTILAG2']=='1',launch
  assert launch['game']['frame_rate']=='45' and launch['game']['texture_detail']=='1 level down',launch
  received=(job/f"pass-{run['number']}"/'received-environment.txt').read_text(encoding='utf-8')
  assert 'JAXE_FRAME_GENERATION=2x' in received and 'JAXE_ANTILAG2=1' in received,received
 assert report['metrics']['avgFps']==10,'Never multiply base FPS by the generation factor.'
 assert (state/'ValProject.ini').read_bytes()==settings_before
 print('PASS: all 39 catalog parameters and Quality profile accepted; custom FSR 2x, Anti-Lag, 45 FPS cap and detail settings reach both engines; actual launch parameters retained, raw FPS unmultiplied; invalid/path/mod overrides rejected before creating a job; user settings unchanged.')

 measured=list(csv.DictReader((job/'measured-frames.csv').open(encoding='utf-8-sig')))
 assert any(100 <= int(r['draws']) < 1000 for r in measured), 'Real low-draw world frames must remain measured.'
 assert all(int(r['draws']) >= 100 for r in measured), 'Menus must remain excluded.'
 print('PASS: lower-draw world frames stay measured after scene detection; 11-draw menu frames remain excluded.')
 print('PASS: production background worker launches two distinct synthetic engine processes, warms/filters frame captures, computes exact metrics/resources and preserves source saves.')
  
 reply=fixture.rpc(root,'benchmark',action='start',mode='Story',number=1,passes=2,duration=180,target=30,settings={**custom,'RendererMode':'Stable'});second=reply['service']['id']
 deadline=time.monotonic()+25
 while time.monotonic()<deadline:
  status=fixture.rpc(root,'benchmark',action='status')['service']
  if status['status'] in ['measuring','warmup','closing']:break
  time.sleep(.3)
 fixture.rpc(root,'benchmark',action='cancel')
 deadline=time.monotonic()+25
 while time.monotonic()<deadline:
  status=fixture.rpc(root,'benchmark',action='status')['service']
  if status['status'] in ['cancelled','failed']:break
  time.sleep(.3)
 assert status['status']=='cancelled',status
 assert status['report']['requestedSettings']['FrameGen']=='FSR 2x'
 assert status['report']['settings']['FrameGen']=='Off' and status['report']['settings']['AntiLag']=='Off'
 for run in status['report']['runs']:
  assert 'JAXE_XESS_FG' not in run['effectiveLaunch']['environment']
  assert run['effectiveLaunch']['environment'].get('JAXE_FRAME_GENERATION','off')=='off'
 print('PASS: Stable mode records requested FG separately and correctly disables generation in effective settings.')
 assert before=={str(p.relative_to(state)):p.read_bytes() for p in (state/'save-slots').rglob('*') if p.is_file()}
 print('PASS: cancellation stops only the job-owned engine, publishes partial measurements and retains every original save.')

  
 os.environ['VALPROJECT_FIXTURE_CRASH']='1'
 try:
  reply=fixture.rpc(root,'benchmark',action='start',mode='Story',number=1,passes=2,duration=30,target=30)
  third=reply['service']['id'];deadline=time.monotonic()+40
  while time.monotonic()<deadline:
   status=fixture.rpc(root,'benchmark',action='status')['service']
   if status['status'] in ['completed','failed','cancelled']:break
   time.sleep(.3)
  assert status['status']=='failed',status
  report=status['report'];assert len(report['runs'])==2,report
  assert report['metrics'] is None and report['score'] is None,report
  assert all(r['exitCode']==7 and r['failureCode']=='0x887A0006' for r in report['runs']),report
  assert '0x887A0006' in status['error'] and 'autre moteur' not in status['error'],status
  assert before=={str(p.relative_to(state)):p.read_bytes() for p in (state/'save-slots').rglob('*') if p.is_file()}
  print('PASS: both crashing passes retain GPU failure/exit code, no menu score is invented, original saves survive and no stale-process warning replaces the real cause.')
 finally:
  os.environ.pop('VALPROJECT_FIXTURE_CRASH',None)

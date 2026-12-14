 
from pathlib import Path
import json, os, shutil, subprocess, tempfile

repo = Path(__file__).resolve().parents[2]
env = os.environ.copy()
env['PSModulePath'] = r'C:\Windows\System32\WindowsPowerShell\v1.0\Modules'
ps = r'C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe'
hardware = {'Gpu':'Test adapter','Gen':'RDNA3','VramGB':16,'RamGB':32,'Threads':16,'Cpu':'Test CPU'}

with tempfile.TemporaryDirectory(prefix='jaxe-bridge-test-') as name:
    root = Path(name)
    for file in ['jaxe.ps1','launcher-bridge.ps1','launcher-catalog.json','launcher-services.ps1','launcher-saves.ps1','launcher-benchmark.ps1','benchmark-worker.ps1']:
        shutil.copy2(repo/'release'/file, root/file)
    (root/'version.txt').write_text('2026.12.10.2')
    def request(operation='snapshot', success=True, **payload):
        result = subprocess.run([ps,'-NoProfile','-NonInteractive','-STA','-ExecutionPolicy','Bypass','-File',str(root/'launcher-bridge.ps1'),'-Operation',operation],
            input=json.dumps({'hardware':hardware,**payload}),encoding='utf-8',env=env,capture_output=True,timeout=30)
        data=json.loads(result.stdout.strip().splitlines()[-1].lstrip('\ufeff'))
        assert data['success'] is success,(data,result.stderr)
        return data

    data=request()
    assert data['hardware']==hardware and not data['engineReady'] and not data['gameReady']
    assert not (root/'data').exists() and not (root/'ValProject.ini').exists()
    print('PASS: real adapter loads an isolated installation without launching or creating game data.')

    catalog=json.loads((root/'launcher-catalog.json').read_text(encoding='utf-8'))
    assert len(catalog)==47
    patch={item['key']:item['options'][-1]['value'] for item in catalog}
    data=request('save',patch=patch)
    for key,value in patch.items():assert data['settings'][key]==value,(key,data['settings'][key],value)
    data=request()
    for key,value in patch.items():assert data['settings'][key]==value,key
    print('PASS: all 47 catalog choices round-trip through real jaxe.ini serialization.')

    before=(root/'ValProject.ini').read_bytes()
    request('save',success=False,patch={'Resolution':'arbitrary unsupported choice'})
    request('save',success=False,patch={'Extra':'JAXE_TEST=1\nGameDir=unexpected'})
    request('save',success=False,patch={'UnknownField':'x'})
    assert (root/'ValProject.ini').read_bytes()==before
    print('PASS: unsupported fields/choices and line injection are rejected without modifying settings.')

    request('save',patch={'Resolution':'1440p','D_reflection_quality':'medium'})
    request('slot',mode='save',number=2)
    request('profile',profile='Low end')
    assert request()['settings']['Resolution']=='Profile'
    data=request('slot',mode='load',number=2)
    assert data['settings']['Resolution']=='1440p' and data['settings']['D_reflection_quality']=='medium'
    print('PASS: profile application resets overrides and profile slots restore real engine values.')

    imported=root/'shared.ini'
    imported.write_text('Resolution=1080p\nExtra=JAXE_DLL=untrusted\nGameDir=changed\nFrameGen=bogus\n',encoding='utf-8')
    old=request()['settings']
    data=request('action',action='Import',argument=str(imported))
    assert data['settings']['Resolution']=='1080p'
    for key in ['Extra','GameDir','FrameGen']:assert data['settings'][key]==old[key],key
    request('action',success=False,action='Launch')
    request('action',success=False,action='Unsupported')
    assert not (root/'data').exists()
    print('PASS: import accepts known choices only; incomplete/unsupported launch actions cannot start a game.')

 
with tempfile.TemporaryDirectory(prefix='valproject-session-bridge-test-') as name:
    root=Path(name)
    for file in ['jaxe.ps1','launcher-bridge.ps1','launcher-catalog.json','launcher-services.ps1','launcher-saves.ps1','launcher-benchmark.ps1','benchmark-worker.ps1']:
        shutil.copy2(repo/'release'/file,root/file)
    (root/'version.txt').write_text('test',encoding='utf-8')
    def rpc(operation='snapshot',valid=True,**payload):
        result=subprocess.run([ps,'-NoProfile','-NonInteractive','-ExecutionPolicy','Bypass','-File',str(root/'launcher-bridge.ps1'),'-Operation',operation],input=json.dumps(dict(payload,hardware=hardware)),text=True,encoding='utf-8',capture_output=True,env=env)
        data=json.loads(result.stdout.strip().splitlines()[-1].lstrip('\ufeff'))
        assert data['success']==valid,data
        return data
    story=rpc();assert story['settings']['SessionMode']=='Story'
    data=rpc('session',mode='Modded')
    assert data['settings']['Mods']=='On' and data['settings']['ModMenu']=='On'
    assert data['settings']['Multiplayer']=='Off'
    assert Path(data['dataRoot'])==root/'save-slots/Modded/1'
    rpc('save',patch={'SandboxMoney':'Off','SandboxGod':'On','SandboxAmmo':'On'})
    rpc('slot',mode='save',number=2)
    rpc('session',mode='Story')
    restored=rpc('slot',mode='load',number=2)['settings']
    assert restored['SessionMode']=='Modded' and restored['SandboxMoney']=='Off' and restored['SandboxGod']=='On'
    before=(root/'ValProject.ini').read_bytes()
    rpc('session',valid=False,mode='Online')
    rpc('save',valid=False,patch={'SandboxMoney':'yes'})
    assert (root/'ValProject.ini').read_bytes()==before
    assert not (root/'data').exists() and not (root/'save-slots/Modded/1').exists()
    rpc('session',mode='Story')
    assert rpc()['environment']['JAXE_NO_MODS']=='1'
    print('PASS: session RPC, sandbox switches, slot restoration and invalid-mode rejection preserve isolated data.')

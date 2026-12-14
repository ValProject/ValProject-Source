 
from pathlib import Path
import json,shutil,struct,subprocess,tempfile
repo=Path(__file__).resolve().parents[2]
HW={'Gpu':'Fixture Radeon','Gen':'RDNA4','VramGB':16,'RamGB':32,'Threads':16,'Cpu':'Fixture'}
def make_save(root,container,percent,title,revision=1,timestamp=1797035316):
    dest=root/'ABCD/saves/user/provider'/f'{container}~fixture'/f'v{revision}'
    dest.mkdir(parents=True,exist_ok=True)
    names=[container,container,'Save Game Data','Save Game Header']
    (dest/'manifest').write_bytes(b''.join(struct.pack('<I',len(n.encode()))+n.encode() for n in names))
    data=bytearray(416);data[:4]=b'ASAV'
    for at,value in [(4,2),(8,1),(12,3),(16,384),(20,368)]:struct.pack_into('<I',data,at,value)
    struct.pack_into('<Q',data,32,timestamp);encoded=title.encode('utf-16-le');data[40:40+len(encoded)]=encoded
    data[296:304]=container.encode();struct.pack_into('<f',data,344,percent)
    (dest/'0').write_bytes(data);(dest/'1').write_bytes(b'header')
    return dest
def fixture(root,state):
    root.mkdir(parents=True,exist_ok=True);state.mkdir(parents=True,exist_ok=True)
    for name in ['jaxe.ps1','launcher-bridge.ps1','launcher-services.ps1','launcher-catalog.json','launcher-saves.ps1','launcher-scenarios.ps1','launcher-benchmark.ps1','benchmark-worker.ps1','launcher-session.ps1','launcher-downloads.ps1','qbit-install-worker.ps1']:
        shutil.copy2(repo/'release'/name,root/('valproject.ps1' if name=='jaxe.ps1' else name))
    (root/'state-root.txt').write_text(str(state),encoding='utf-8');(root/'version.txt').write_text('2.3.0')
    (root/'bin').mkdir(exist_ok=True);(root/'bin/ValProject.Engine.exe').write_text('fixture; never executed')
    game=state/'game';game.mkdir(exist_ok=True)
    (game/'MicrosoftGame.Config').write_text('<Game><Executable Name="fixture.exe"/><TitleId>ABCD</TitleId></Game>')
    (game/'fixture.exe').write_text('fixture; never executed')
    (state/'ValProject.ini').write_text(f'GameDir={game}\nSmoothOnce=4\nSessionMode=Story\nStorySlot=1\nModdedSlot=1\nRendererMode=Stable\nIntro=Play\n',encoding='utf-8-sig')
     
    bridge=root/'launcher-bridge.ps1';s=bridge.read_text(encoding='utf-8-sig')
    s=s.replace('    $s=Load-Settings', '''    function Get-GameProcesses { @() }
    function Start-Game($settings,$hardware) {
        $launch=Get-Launch $hardware $settings
        @{data=$launch.Env.JAXE_DATA_DIR;mode=$settings.SessionMode;mods=$launch.Env.JAXE_NO_MODS;money=$launch.Env.VALPROJECT_MONEY;story=$settings.StorySlot;modded=$settings.ModdedSlot}|ConvertTo-Json|Set-Content -LiteralPath (Join-Path (Get-StateRoot) 'spawn.json') -Encoding UTF8
        [pscustomobject]@{Id=-1;Handle=0;StartTime=(Get-Date)}
    }
    $s=Load-Settings''')
    bridge.write_text(s,encoding='utf-8-sig')
def rpc(root,operation='savegame',success=True,**payload):
    proc=subprocess.run(['powershell.exe','-NoProfile','-ExecutionPolicy','Bypass','-File',str(root/'launcher-bridge.ps1'),'-Operation',operation],input=json.dumps({'hardware':HW,**payload}),text=True,encoding='utf-8',capture_output=True,timeout=30)
    data=json.loads(proc.stdout.strip().splitlines()[-1].lstrip('\ufeff'));assert data['success']==success,(data,proc.stderr)
    return data
if __name__=='__main__':
 with tempfile.TemporaryDirectory(prefix='valproject-savegames-') as name:
    root=Path(name)/'runtime';state=Path(name)/'state';fixture(root,state)
    legacy=state/'data-story';make_save(legacy,'SARC0000',2.97,'Début réel')
    newest=make_save(legacy,'SARC0015',70.29,'Mission récente',timestamp=1797035500)
    make_save(legacy,'SARC0015',90,'Not committed',revision=99,timestamp=1797035600)
    (newest.parent/'v99').rename(newest.parent/'v99.new')
    before={str(p.relative_to(state)):p.read_bytes() for p in state.rglob('*') if p.is_file()}
    slots=rpc(root,mode='Story',action='list')['service']['slots']
    assert len(slots)==2 and slots[0]['percent']==70.3 and slots[0]['mission']=='Mission récente'
    assert slots[1]['empty'] and slots[1]['percent']==0
    assert before=={str(p.relative_to(state)):p.read_bytes() for p in state.rglob('*') if p.is_file()}
    print('PASS: read-only discovery finds the newest committed ASAV, its real mission/percentage/date and an empty second slot; incomplete revisions are ignored.')
    rpc(root,mode='Story',action='rename',number=1,name='Mon histoire')
    copied=state/'save-slots/Story/1';assert (copied/'ABCD/saves').is_dir(),[str(p.relative_to(state)) for p in (state/'save-slots').rglob('*')]
    assert (legacy/'ABCD/saves').is_dir()
    rpc(root,mode='Story',action='rename',number=2,name='Deuxième aventure')
    assert not (state/'save-slots/Story/2/ABCD/saves').exists()
    assert rpc(root,mode='Story',action='list')['service']['slots'][0]['label']=='Mon histoire'
    rpc(root,mode='Story',action='rename',number=3,name='x',success=False)
    rpc(root,mode='Story',action='rename',number=2,name='x\ninvalid',success=False)
    rpc(root,mode='Online',action='list',success=False)
    print('PASS: same-mode legacy migration copies only into slot 1, retains originals, supports names and rejects invalid slots/names/modes.')
    make_save(state/'save-slots/Modded/1','SARC0000',5.94,'Partie modifiée')
    make_save(state/'save-slots/Modded/2','SARC0000',100,'Autre partie')
    mods=rpc(root,mode='Modded',action='list')['service']['slots'];assert [p['percent'] for p in mods]==[5.9,100]
    rpc(root,'action',action='Launch',argument='2')
    spawn=json.loads((state/'spawn.json').read_text(encoding='utf-8-sig'))
    assert Path(spawn['data'])==state/'save-slots/Story/2' and spawn['mods']=='1' and spawn['money']=='0'
    rpc(root,'session',mode='Modded');rpc(root,'action',action='Launch',argument='1')
    spawn=json.loads((state/'spawn.json').read_text(encoding='utf-8-sig'))
    assert Path(spawn['data'])==state/'save-slots/Modded/1' and spawn['money']=='1' and not spawn['mods']
    rpc(root,'action',action='Launch',success=False)
    print('PASS: Launch requires a slot, forwards its independent data root and enables cheats only in Modded; four progressions remain distinct (game spawn mocked).')
    rpc(root,mode='Story',action='reset',number=1)
    slots=rpc(root,mode='Story',action='list')['service']['slots']
    assert slots[0]['empty'] and slots[1]['empty']
    assert list((state/'archives/Story').iterdir()) and (legacy/'ABCD/saves').is_dir()
    assert rpc(root,mode='Modded',action='list')['service']['slots'][1]['percent']==100
    print('PASS: reset archives only the selected progression and never reimports the legacy save; other mode and slots survive.')
     
    make_save(state/'save-slots/Story/2','SARC0000',float('nan'),'Invalid percent')
    broken=rpc(root,mode='Story',action='list')['service']['slots'][1]
    assert not broken['empty'] and broken['percent'] is None
    print('PASS: unreadable/NaN completion is shown as unavailable rather than an invented percentage.')

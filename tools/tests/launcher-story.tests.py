 
from pathlib import Path
import json, shutil, subprocess, tempfile
release=Path(__file__).resolve().parents[2]/'release'
hardware={'Gpu':'Test Radeon','Gen':'RDNA4','VramGB':16,'RamGB':32,'Threads':16,'Cpu':'Fixture'}
with tempfile.TemporaryDirectory(prefix='valproject-story-test-') as temp:
    root=Path(temp)/'runtime';root.mkdir()
    state=Path(temp)/'state';state.mkdir()
    for name in ['jaxe.ps1','launcher-bridge.ps1','launcher-services.ps1','launcher-catalog.json','launcher-saves.ps1','launcher-scenarios.ps1','launcher-benchmark.ps1','benchmark-worker.ps1','launcher-session.ps1','launcher-downloads.ps1','qbit-install-worker.ps1']:
        shutil.copy2(release/name,root/name)
     
     
     
    bridge=root/'launcher-bridge.ps1'
    bridge.write_text(bridge.read_text(encoding='utf-8-sig').replace("$ErrorActionPreference='Stop'", "$ErrorActionPreference='Stop'\nfunction Get-GameProcesses { @() }",1),encoding='utf-8-sig')
    (root/'state-root.txt').write_text(str(state),encoding='utf-8')
    (root/'version.txt').write_text('2.2.0',encoding='utf-8')
    game=Path(temp)/'game';game.mkdir()
    (game/'MicrosoftGame.Config').write_text('<Game><Executable Name="fixture.exe"/><TitleId>ABCD</TitleId></Game>')
    (game/'fixture.exe').write_text('never execute')
    (state/'ValProject.ini').write_text(f'GameDir={game}\nSmoothOnce=4\nSessionMode=Modded\nFrameGen=FSR 2x\nRendererMode=Stable\nExtra=JAXE_FEED_DIRECT=1;JAXE_SHADER_OPT=200959;JAXE_FRAME_GENERATION=2x;JAXE_FRAME_GENERATOR=fsr\n',encoding='utf-8-sig')
    for name in ['data-story','data','data-modded']:
        save=state/name/'ABCD/saves';save.mkdir(parents=True)
        (save/'progress').write_text(name)
    def request(operation,**payload):
        p=subprocess.run(['powershell.exe','-NoProfile','-NonInteractive','-ExecutionPolicy','Bypass','-File',str(root/'launcher-bridge.ps1'),'-Operation',operation],input=json.dumps({'hardware':hardware,**payload}),text=True,encoding='utf-8',capture_output=True)
        assert p.returncode==0,(p.stdout,p.stderr)
        reply=json.loads(p.stdout.strip().splitlines()[-1].lstrip('\ufeff'))
        assert reply['success'],reply
        return reply
    result=request('action',action='NewStory')
    assert result['settings']['SessionMode']=='Story'
    assert result['settings']['Intro']=='Play'
    assert Path(result['dataRoot'])==state/'save-slots/Story/1'
    assert not (state/'save-slots/Story/1/ABCD/saves').exists(); assert (state/'data-story/ABCD/saves/progress').exists()
    assert (state/'data/ABCD/saves/progress').read_text()=='data'
    assert (state/'data-modded/ABCD/saves/progress').read_text()=='data-modded'
    archives=list((state/'archives/Story').glob('ABCD-*'))
    assert len(archives)==1
    assert (archives[0]/'saves/progress').read_text()=='data-story'
    env=result['environment']
    assert str(env['JAXE_SHADER_OPT'])=='127' and str(env['JAXE_FEED_DIRECT'])=='0'
    assert env['JAXE_NO_MODS']=='1' and env['VALPROJECT_MONEY']=='0'
    assert 'JAXE_FRAME_GENERATION' not in env and 'JAXE_FRAME_GENERATOR' not in env
    assert not (root/'ValProject.ini').exists()
    request('action',action='NewStory')
    assert len(list((state/'archives/Story').glob('ABCD-*')))==1
    print('PASS: real NewStory action archives only story progress, preserves legacy/modded saves, enables intro and starts empty; repeated requests preserve the archive.')
    print('PASS: external state owns settings; Stable overrides stale direct-feed/shader/frame-generation options, disables mods/money and leaves runtime clean.')

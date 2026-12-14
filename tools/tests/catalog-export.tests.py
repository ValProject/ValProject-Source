 
from pathlib import Path
import json,shutil,subprocess,tempfile
repo=Path(__file__).resolve().parents[2]
before=json.loads((repo/'launcher/src/catalog.json').read_text(encoding='utf-8'))
with tempfile.TemporaryDirectory(prefix='valproject-catalog-') as name:
 base=Path(name);(base/'release').mkdir();(base/'tools').mkdir();(base/'launcher/src').mkdir(parents=True)
 for file in ['jaxe.ps1','launcher-saves.ps1']:shutil.copy2(repo/'release'/file,base/'release'/file)
 shutil.copy2(repo/'tools/export-launcher-catalog.ps1',base/'tools/export-launcher-catalog.ps1')
 shutil.copy2(repo/'launcher/src/catalog.json',base/'launcher/src/catalog.json')
 result=subprocess.run(['powershell.exe','-NoProfile','-ExecutionPolicy','Bypass','-File',str(base/'tools/export-launcher-catalog.ps1')],encoding='utf-8',capture_output=True,timeout=40)
 assert result.returncode==0,(result.stdout,result.stderr)
 after=json.loads((base/'release/launcher-catalog.json').read_text(encoding='utf-8'))
 assert {x['key'] for x in before}=={x['key'] for x in after}
 groups=lambda catalog:{x['key']:x['benchmarkGroup'] for x in catalog if x.get('benchmarkGroup')}
 assert groups(before)==groups(after) and len(groups(after))==39
 assert next(x for x in after if x['key']=='RendererMode')['options']==next(x for x in before if x['key']=='RendererMode')['options']
 print('PASS: isolated catalog regeneration retains all settings, the 39 benchmark groups and the HTML compatibility control without touching the shipped catalogs or user files.')

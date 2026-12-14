 
from pathlib import Path
import json,re
repo=Path(__file__).resolve().parents[2]
catalog=json.loads((repo/'launcher/src/control-catalog.json').read_text(encoding='utf-8'))
text=(repo/'crates/jaxe-hle/src/settings/pc_controls.rs').read_text(encoding='utf-8').split('const ACTIONS:',1)[1].split('];',1)[0]
pattern=r'\(\s*("(?:\\.|[^"])*")\s*,\s*("(?:\\.|[^"])*")\s*,\s*([0-3])\s*,?\s*\)'
actual=[(json.loads(key),json.loads(label),int(group)) for key,label,group in re.findall(pattern,text)]
groups={'move':0,'actions':1,'vehicle':2,'menus':3}
expected=[(item['key'],item['label'],groups[item['category']]) for item in catalog]
assert actual==expected,(len(actual),len(expected),actual)
print('PASS: all 33 action keys, French labels and categories match between the launcher and the in-game editor.')

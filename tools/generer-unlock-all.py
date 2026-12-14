 
from pathlib import Path
import argparse,hashlib,json,struct,sys,zipfile

def build(engine,base,key_file,destination):
    sys.path.insert(0,str(engine))
    import xboxsave as X,featurelib as fl,savedit,checklist,guns,money
    keys=X.parse_keys(key_file.read_bytes())
    with zipfile.ZipFile(base) as archive:
        names=archive.namelist();data_name=next(n for n in names if n.endswith('/0'))
        raw=archive.read(data_name)
        original_entries={n:archive.read(n) for n in names}
    initial,head=X.decode(raw,keys)
    before=checklist.read(initial)
    story=next(line for line in before['lines'] if line['key']=='story')
    if story['percent']!=100 or story['itemsAgree'] is not True:
        raise ValueError('La sauvegarde source ne confirme pas une histoire principale terminée.')
    edited=initial;steps=[]
    plans=[
      ('compendium',{'groups':['animals','weapons','vehicles'],'unverified_ok':True}),
      ('discovery',{'categories':'all','allow_unknown':False}),
      ('challenges',{'categories':'all'}),('gyms',{'gyms':'all'}),
      ('activities',{'spots':'all','character':'lucia'}),
      ('robberies',{'lines':'all','stickups':'convenience_liquor'}),
      ('fencing',{'lines':'all','character':'lucia'}),
      ('activities2',{'lines':'all','level':'full','unverified_ok':True}),
      ('hoops',{'hoops':'all','scored':True}),('vehicles',{'count':'all','held':True}),
      ('gangs',{'clear_found':'all','experimental':True}),
      ('collectibles',{'categories':['everything'],'card_items':'skip','watch_items':'skip','experimental':['everything']}),
      ('sidemissions',{'tasks':'offered','experimental':True}),
      ('tasks',{'counter_only':True}),('gangs',{'counter_only':True}),
      ('cheats',{'cheats':'all','story_flag':True}),
      ('hideoutWatches',{'locations':'all'}),
    ]
    for key,choice in plans:
        edited,log=savedit.apply(edited,{'completion':{key:choice}})
        steps.append({'part':key,'changes':len(log)})
    stunts=savedit.stunt_edits(fl.Save(edited).text(fl.STATS),['jumps','base','bridges'],options={k:True for k in savedit.STUNT_OPTIONS})
    edited,log=savedit.apply(edited,{'stats':stunts});steps.append({'part':'stunts','changes':len(log)})
    weapon_choice={'complete':True,'named':True,'legendary':{'lucia':'all','jason':'all'},'standout':'all'}
    edited,log=savedit.apply(edited,{'guns':weapon_choice});steps.append({'part':'guns','changes':len(log)})
     
     
     
    saved=fl.Save(edited);stats=fl.Stats(saved.text(fl.STATS));counter_only=[]
    for line in checklist.read(edited)['lines']:
        if line['percent']==100:continue
        if line['key']=='story':raise ValueError('La progression histoire a changé pendant la préparation.')
        stats.set(checklist.TP,checklist.BY_KEY[line['key']]['qual'],100.0,'Unlock All: completion counter only / '+line['key'])
        counter_only.append(line['key'])
    checklist.refresh_overall(stats)
    text,_=stats.apply();saved.set_text(fl.STATS,text);edited=saved.build()
    final=checklist.read(edited)
    if final['overall']['computed']!=100.0 or final['overall']['stored']!=100.0:
        raise ValueError('Le calcul de complétion du jeu ne confirme pas 100 %.')
    inventory=guns.read(edited)
    if inventory['discover']['missing'] or inventory['discover']['missingNamedFinishes']:
        raise ValueError('Le catalogue des armes/finitions référencées reste incomplet.')
     
    template=bytearray(raw[:X.HDR]);struct.pack_into('<f',template,X.OFF_PERCENT,100.0)
    label='ValProject - Unlock All';encoded_label=label.encode('utf-16-le')
    template[X.OFF_TITLE:X.OFF_SLOT]=encoded_label+b'\0'*(X.OFF_SLOT-X.OFF_TITLE-len(encoded_label))
    struct.pack_into('<I',template,X.OFF_CHECKSUM,X.header_checksum(template))
    encoded=X.encode(edited,bytes(template),keys)
    decoded,after=X.decode(encoded,keys)
    if decoded!=edited or after.percent!=100.0:raise ValueError('Le conteneur Xbox ne passe pas sa relecture.')
    header=X.save_game_header(encoded)
    X.check_save_game_header(header,encoded)
    for name in original_entries:
        if name.endswith('/0'):original_entries[name]=encoded
        elif name.endswith('/1'):original_entries[name]=header
    destination.parent.mkdir(parents=True,exist_ok=True)
    temp=destination.with_suffix('.tmp.zip')
    with zipfile.ZipFile(temp,'w',compression=zipfile.ZIP_DEFLATED) as archive:
        for name,value in original_entries.items():archive.writestr(name,value)
    with zipfile.ZipFile(temp) as archive:
        if archive.testzip() is not None:raise ValueError('Archive de résultat invalide.')
    temp.replace(destination)
    chars={c['key']:{'standardWeapons':len(c['owned']),'experimentalWeapons':len(c['experimentalOwned']),'finishes':c['variantsOwned'],'legendaryKits':len(c['legendaryOwned']),'items':c['items']} for c in inventory['characters']}
    return {'version':1,'experimental':True,'inGameVerified':False,'overallStored':100.0,'overallComputed':100.0,'sourceStory':story,
      'counterOnly':['optionaltasks','gangs']+counter_only,'secondaryActivitiesMayRemain':True,'unsupportedWeapons':inventory['notOffered'],
      'knownWeaponsAndFinishesDiscovered':True,'characters':chars,'steps':steps,
      'xboxIntegrityRoundTrip':True,'xboxHeaderBlobVerified':True,'baseArchiveSha256':hashlib.sha256(base.read_bytes()).hexdigest(),
      'archiveSha256':hashlib.sha256(destination.read_bytes()).hexdigest(),
      'source':'Based on Save Garage by NotHGM (https://github.com/NotHGM/save-garage)'}

if __name__=='__main__':
    parser=argparse.ArgumentParser(description='Build a modded-start preset from a local save.')
    parser.add_argument('--engine',type=Path,required=True);parser.add_argument('--base',type=Path,required=True)
    parser.add_argument('--key-file',type=Path,required=True);parser.add_argument('--output',type=Path,required=True)
    args=parser.parse_args();report=build(args.engine,args.base,args.key_file,args.output)
    args.output.with_suffix('.proof.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
    print(json.dumps({k:report[k] for k in ['overallStored','overallComputed','experimental','inGameVerified','characters','counterOnly']},ensure_ascii=False))

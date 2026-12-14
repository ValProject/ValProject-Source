# Save Garage - Copyright (C) 2026 NotHGM - GNU GPL v3 with the additional terms in NOTICE; see LICENSE.
 
BASE, LACED = '44e21c90', '1e2f0834'

 
_FURRY = ['furry', 'fursuit', 'mascot', 'animal', 'costume', 'animal costume']         
_ANIMAL = ['furry', 'animal', 'costume', 'animal costume']                               
_MASK = ['mask', 'costume', 'halloween']
_MERMAN = ['merman', 'mermaid', 'fish', 'sea', 'costume', 'animal']


_TANK = ['air tank', 'scuba tank', 'oxygen tank', 'tank', 'scuba', 'diving', 'diver', 'backpack', 'bag', 'bags']


def _p(id, who, cat, name, model, drawable, what, words, internal=None, colour=None, rgb=None, fam=None, worn=(),
       trunk=False, state=BASE, sub=None, dropped=False, offered=True, noshow=None):
    if sub is None and cat == 'hats' and model.startswith('masks'):
        sub = 'masks'                                    
    return {'id': id, 'who': who, 'cat': cat, 'name': name, 'model': model, 'drawable': drawable, 'internal': internal,
            'colour': colour, 'rgb': rgb, 'fam': fam or '%s:%s' % ('J' if who == 'jason' else 'L', model),
            'worn': list(worn), 'trunk': trunk, 'state': state, 'what': what, 'words': list(words), 'sub': sub,
            'dropped': dropped, 'offered': offered, 'noshow': noshow}


def _bag(id, who, kind, colour, rgb=None, worn=(), internal=None):
     
    name, model, drawable, what, words, trunk = BAG_KINDS[kind]
    return _p(id, who, 'other', '%s (%s)' % (name, colour) if colour else name, model, drawable, what,
              words + ([colour] if colour and colour not in words else []), internal=internal, colour=colour, rgb=rgb,
              worn=worn, trunk=trunk, sub='bags')


 
 
 
BAG_KINDS = {
    'tank_j0': ('Air tank backpack', 'backpacktank_mr1_000', 'backpacktank_mr1_000_regular_ws00_full',
                'The scuba air tank on its harness, the model of Jason’s own (d28a15ab) in another colour', _TANK, True),
    'tank_j1': ('Air tank backpack, model 2', 'backpacktank_mr1_001', 'backpacktank_mr1_001_regular_ws00_full',
                'Another scuba air tank on a harness, a second model for Jason’s body that only passers-by wear', _TANK, True),
    'tank_l0': ('Air tank backpack', 'backpacktank_fr1_000', 'backpacktank_fr1_000_regular_ws00_full',
                'The scuba air tank on its harness, the model of Lucia’s own (1f0413a1) in another colour', _TANK, True),
}


 
MASK_TIP = 'Masks stay on when you wear the outfit from your car trunk: add the outfit to the trunk and change there.'
_SKI = ['ski mask', 'balaclava', 'mask', 'heist', 'robber']
_DIVE = ['diving mask', 'dive mask', 'scuba mask', 'scuba', 'snorkel', 'diving', 'diver', 'mask']
_TAC = ['tactical mask', 'tactical', 'mask']
_RESP = ['respirator', 'gas mask', 'mask', 'tactical']
_HOCKEY = ['hockey mask', 'hockey', 'slasher', 'horror', 'mask', 'tactical']
_GAS = _TAC + ['gas mask', 'respirator', 'goggles', 'filter']                        
_ARMOUR = _TAC + ['armour', 'armor', 'armoured', 'armored', 'skull', 'plates']         


def _mask(id, who, kind, colour=None, rgb=None, label=None, worn=(), internal=None, dropped=False):
     
    name, model, drawable, what, words, fam = MASK_KINDS[kind]
    shown = label or colour
    return _p(id, who, 'hats', '%s (%s)' % (name, shown) if shown else name, model, drawable, what,
              words + ([colour] if colour and colour not in words else []), internal=internal, colour=colour, rgb=rgb,
              fam=fam, worn=worn, trunk=True, sub='masks', dropped=dropped)


def _drop(id, who, kind, n):
     
    model = MASK_KINDS[kind][1]
    return _mask(id, who, kind, label='shop colour %d' % n, internal='garment_s01_%s_%03d' % (model, n), dropped=True)


 
MASK_KINDS = {
     
    'wolf_l': ('Werewolf mask', 'masksnovelty_fr1_046', 'masksnovelty_fr1_046_hc_un_full',
               'A full-head werewolf mask, Lucia’s model of Jason’s werewolf mask (b93f835c)',
               _ANIMAL + _MASK + ['werewolf', 'wolf', 'dog', 'monster'], None),
    'creepy_l': ('Creepy Woman Mask', 'masksnovelty_fr1_047', 'masksnovelty_fr1_047_hc_un_full',
                 'The Creepy Woman Mask’s model in a colour no shop sells', _MASK + ['creepy', 'woman', 'horror'],
                 'L:masksnovelty_fr1_047:9fd137f1'),
    'rabbit_l': ('Rabbit mask', 'masksnovelty_fr1_048', 'masksnovelty_fr1_048_fc_un_full',
                 'A rabbit face mask, Lucia’s model of Jason’s rabbit mask (04912531)',
                 _ANIMAL + _MASK + ['rabbit', 'bunny', 'easter'], None),
    'hockey_ld': ('Hockey Mask', 'maskstactical_fr1_000', 'maskstactical_fr1_000_fc_un_full',
                  'The Hockey Mask’s model in a colour no shop sells', _HOCKEY, 'L:maskstactical_fr1_000:615ea54c'),
    'tac2_l': ('Gas mask', 'maskstactical_fr1_002', 'maskstactical_fr1_002_fc_un_full',
               'A gas mask with a goggle visor and two filters, a tactical model no shop sells (model 2)', _GAS, None),
    'tac3_l': ('Armoured skull mask', 'maskstactical_fr1_003', 'maskstactical_fr1_003_fc_un_full',
               'A tactical face mask of hard armour plates, shaped like a skull, a model no shop sells (model 3)', _ARMOUR, None),
    'half_ld': ('Half Respirator', 'maskstactical_fr1_004', 'maskstactical_fr1_004_fc_un_full',
                'The Half Respirator’s model in a colour no shop sells', _RESP, 'L:maskstactical_fr1_004:bae26331'),
    'novelty12_j': ('Horned demon mask', 'masksnovelty_mr1_012', 'masksnovelty_mr1_012_hc_un_full',
                    'A full-head horned demon mask no shop sells (model 12)', _MASK + ['novelty', 'demon', 'devil', 'oni', 'horns', 'horned', 'monster'], None),
    'wolf_j': ('Werewolf mask', 'masksnovelty_mr1_046', 'masksnovelty_mr1_046_hc_un_full',
               'The werewolf mask’s model (b93f835c) in a shop colour', _ANIMAL + _MASK + ['werewolf', 'wolf', 'dog', 'monster'],
               None),
    'creepy_j': ('Creepy Man Mask', 'masksnovelty_mr1_047', 'masksnovelty_mr1_047_hc_un_full',
                 'The Creepy Man Mask’s model in a colour no shop sells', _MASK + ['creepy', 'man', 'horror'],
                 'J:masksnovelty_mr1_047:c024779b'),
    'rabbit_j': ('Rabbit mask', 'masksnovelty_mr1_048', 'masksnovelty_mr1_048_fc_un_full',
                 'The rabbit mask’s model (04912531) in a shop colour', _ANIMAL + _MASK + ['rabbit', 'bunny', 'easter'], None),
    'hockey_jd': ('Hockey Mask', 'maskstactical_mr1_000', 'maskstactical_mr1_000_fc_un_full',
                  'The Hockey Mask’s model in a colour no shop sells', _HOCKEY, 'J:maskstactical_mr1_000:615ea54c'),
     
    'ski1_j': ('Ski mask, 1 hole', 'wrapbalaclava_mr1_000', 'wrapbalaclava_mr1_000_regular_ws00_full',
               'A balaclava with one opening, the model of the 1 Hole Ski Mask, in a colour no shop sells', _SKI + ['1 hole'], None),
    'ski3_j': ('Ski mask, 3 holes', 'wrapbalaclava_mr1_001', 'wrapbalaclava_mr1_001_regular_ws00_full',
               'A balaclava with eye and mouth holes, the model of the 3 Hole Ski Mask, in a colour no shop sells', _SKI + ['3 hole'], None),
    'ski2_j': ('Ski mask, model 2', 'wrapbalaclava_mr1_002', 'wrapbalaclava_mr1_002_large_ws00_full',
               'A balaclava on a larger model no shop sells', _SKI, None),
    'dive_j': ('Diving mask', 'masksdiving_mr1_000', 'masksdiving_mr1_000_ud_un_full',
               'A diving mask, the model of the Diving Mask, in a colour no shop sells', _DIVE, None),
    'dive1_j': ('Diving mask, model 1', 'masksdiving_mr1_001', 'masksdiving_mr1_001_ud_un_full',
                'A diving mask on a model no shop sells', _DIVE, None),
    'dive2_j': ('Diving mask, model 2', 'masksdiving_mr1_002', 'masksdiving_mr1_002_fc_un_full',
                'A diving mask, the model of the one Jason wears in his own story looks', _DIVE, None),
    'hockey_j': ('Hockey mask', 'maskstactical_mr1_000', 'maskstactical_mr1_000_fc_un_full',
                 'The Hockey Mask’s model in a colour no shop sells', _HOCKEY, None),
    'spiked_j': ('Hockey mask with spikes', 'maskstactical_mr1_001', 'maskstactical_mr1_001_fc_un_full',
                 'The spiked Hockey Mask’s model in a colour no shop sells', _HOCKEY + ['spikes', 'spiked'], None),
    'tac2_j': ('Gas mask', 'maskstactical_mr1_002', 'maskstactical_mr1_002_fc_un_full',
               'A gas mask with a goggle visor and two filters, a tactical model no shop sells (model 2)', _GAS, None),
    'tac3_j': ('Armoured skull mask', 'maskstactical_mr1_003', 'maskstactical_mr1_003_fc_un_full',
               'A tactical face mask of hard armour plates, shaped like a skull, a model no shop sells (model 3)', _ARMOUR, None),
    'half_j': ('Half respirator', 'maskstactical_mr1_004', 'maskstactical_mr1_004_fc_un_full',
               'A half respirator, Jason’s model of Lucia’s Half Respirator', _RESP, None),
    'resp_j': ('Full respirator', 'masksrespirator_mr1_000', 'masksrespirator_mr1_000_fc_un_full',
               'The Full Respirator’s model in a colour no shop sells', _RESP + ['full respirator'], None),
    'monster_j': ('Monster mask', 'masksnovelty_mr1_050', 'masksnovelty_mr1_050_fc_un_full',
                  'A monster face mask, Jason’s model of Lucia’s monster mask (1304977e)',
                  _MASK + ['monster', 'creature', 'horror'], None),
    'ski1_l': ('Ski mask, 1 hole', 'wrapbalaclava_fr1_000', 'wrapbalaclava_fr1_000_regular_ws00_full',
               'A balaclava with one opening, the model of the 1 Hole Ski Mask, in a colour no shop sells', _SKI + ['1 hole'], None),
    'ski3_l': ('Ski mask, 3 holes', 'wrapbalaclava_fr1_001', 'wrapbalaclava_fr1_001_regular_ws00_full',
               'A balaclava with eye and mouth holes, the model of the 3 Hole Ski Mask, in a colour no shop sells', _SKI + ['3 hole'], None),
    'ski2_l': ('Ski mask, model 2', 'wrapbalaclava_fr1_002', 'wrapbalaclava_fr1_002_large_ws00_full',
               'A balaclava on a larger model no shop sells', _SKI, None),
    'dive_l': ('Diving mask', 'masksdiving_fr1_000', 'masksdiving_fr1_000_ud_un_full',
               'A diving mask, the model of the Diving Mask, in a colour no shop sells', _DIVE, None),
}


 
KIT_TIP = ('Pieces made for other characters may be swapped for the character’s own after a load. Masks like these stayed '
           'on when the outfit was worn from the car trunk: add the outfit to the trunk and change there.')    
_HAT = ['hat', 'hats']
_COWBOY = _HAT + ['cowboy hat', 'cowboy', 'stetson', 'western', 'rodeo']
_FEDORA = _HAT + ['fedora', 'trilby', 'gangster']
_PANAMA = _HAT + ['panama hat', 'panama', 'raffia', 'straw hat', 'straw', 'summer hat']
_NECK = ['neckwear', 'neck', 'formal']
_TIE = _NECK + ['tie', 'necktie', 'suit', 'office', 'business']
_STETHO = _NECK + ['stethoscope', 'doctor', 'nurse', 'medic', 'medical', 'hospital', 'scrubs']
_CATEYE = ['fun cat eye shades', 'cat eye', 'shades', 'sunglasses', 'novelty', 'party']
_CROWEX = ['crowex', 'watch', 'watches', 'luxury watch', 'wristwatch']
_RIVIERE = ['riviere', 'rivière', 'necklace', 'diamond necklace', 'diamonds', 'jewellery', 'jewelry']


def _kit(id, who, kind, colour=None, rgb=None, worn=(), internal=None):
     
    name, model, drawable, cat, sub, what, words, fam = KIT_KINDS[kind]
    return _p(id, who, cat, '%s (%s)' % (name, colour) if colour else name, model, drawable, what,
              words + ([colour] if colour and colour not in words else []), internal=internal, colour=colour, rgb=rgb,
              fam=fam, worn=worn, trunk=True, sub=sub)


 
KIT_KINDS = {
     
    'cowboy0_j': ('Cowboy hat', 'hatcowboy_mr1_000', 'hatcowboy_mr1_000_regular_ws00_full', 'hats', 'hats',
                  'A cowboy hat on a model no shop sells', _COWBOY, None),
    'cowboy3_j': ('Cowboy hat, model 3', 'hatcowboy_mr1_003', 'hatcowboy_mr1_003_regular_ws00_full', 'hats', 'hats',
                  'A cowboy hat on a model no shop sells, Andrés’ and Chester’s', _COWBOY, None),
    'cowboy4_j': ('Cowboy hat, model 4', 'hatcowboy_mr1_004', 'hatcowboy_mr1_004_regular_ws00_full', 'hats', 'hats',
                  'A cowboy hat on a model no shop sells', _COWBOY, None),
    'cowboy6_j': ('Cowboy hat, model 6', 'hatcowboy_mr1_006', 'hatcowboy_mr1_006_large_ws00_full', 'hats', 'hats',
                  'A wide cowboy hat on a large model no shop sells', _COWBOY, None),
    'fedora0_j': ('Fedora', 'hatfedora_mr1_000', 'hatfedora_mr1_000_regular_ws00_full', 'hats', 'hats',
                  'A fedora on a model no shop sells', _FEDORA, None),
    'panama1_j': ('Raffia Panama Hat', 'hatfedora_mr1_001', 'hatfedora_mr1_001_regular_ws00_full', 'hats', 'hats',
                  'The Raffia Panama Hat’s model in a colour no shop sells', _PANAMA, 'J:hatfedora_mr1_001:e9bb5adc'),
    'panama2_j': ('Raffia Panama Hat, model 2', 'hatfedora_mr1_002', 'hatfedora_mr1_002_regular_ws00_full', 'hats', 'hats',
                  'The second Raffia Panama Hat model in a colour no shop sells', _PANAMA, 'J:hatfedora_mr1_002:e9bb5adc'),
    'andres_j': ("Andres' Hat", 'hatfedora_mr1_005', 'hatfedora_mr1_005_regular_ws00_full', 'hats', 'hats',
                 'Andrés’ fedora (8ee389ac) in a colour no shop sells', _FEDORA + ['andres', 'andrés'], 'J:hatfedora_mr1_005:d2201048'),
    'fedora6_j': ('Fedora, model 6', 'hatfedora_mr1_006', 'hatfedora_mr1_006_regular_ws00_full', 'hats', 'hats',
                  'A fedora on a model no shop sells', _FEDORA, None),
    'cowboy0_l': ('Cowboy hat', 'hatcowboy_fr1_000', 'hatcowboy_fr1_000_regular_ws00_full', 'hats', 'hats',
                  'A cowboy hat on a model no shop sells, Camila Fuentes’', _COWBOY, None),
    'cowboy1_l': ('Cowboy Hat', 'hatcowboy_fr1_001', 'hatcowboy_fr1_001_regular_ws00_full', 'hats', 'hats',
                  'The Cowboy Hat’s model in a colour no shop sells', _COWBOY, 'L:hatcowboy_fr1_001:578fb69f'),
    'panama1_l': ('Raffia Panama Hat', 'hatfedora_fr1_001', 'hatfedora_fr1_001_regular_ws00_full', 'hats', 'hats',
                  'The Raffia Panama Hat’s model in a colour no shop sells', _PANAMA, 'L:hatfedora_fr1_001:e9bb5adc'),
    'panama2_l': ('Raffia Panama Hat, model 2', 'hatfedora_fr1_002', 'hatfedora_fr1_002_regular_ws00_full', 'hats', 'hats',
                  'The second Raffia Panama Hat model in a colour no shop sells', _PANAMA, 'L:hatfedora_fr1_002:e9bb5adc'),
    'fedora4_l': ('Fedora', 'hatfedora_fr1_004', 'hatfedora_fr1_004_regular_ws00_full', 'hats', 'hats',
                  'A fedora on a model no shop sells', _FEDORA, None),
     
    'tie0_j': ('Necktie', 'neckweartie_mr1_000', 'neckweartie_mr1_000_regular_t_un_long_full', 'jewellery', 'neckwear',
               'A long necktie, worn over the shirt', _TIE, None),
    'tie1_j': ('Necktie, model 1', 'neckweartie_mr1_001', 'neckweartie_mr1_001_regular_t_un_long_full', 'jewellery', 'neckwear',
               'A long necktie on a second model, worn over the shirt', _TIE, None),
    'bowtie_j': ('Bow tie', 'neckwearbowtie_mr1_000', 'neckwearbowtie_mr1_000_regular_t_un_high_full', 'jewellery', 'neckwear',
                 'A bow tie at the collar, César’s', _NECK + ['bow tie', 'bowtie', 'tuxedo', 'suit', 'tie'], None),
    'cravat_j': ('Cravat', 'neckwearcravat_mr1_000', 'neckwearcravat_mr1_000_regular_t_tu_mid_full', 'jewellery', 'neckwear',
                 'A cravat tucked into the collar, Halifax’s', _NECK + ['cravat', 'ascot', 'scarf', 'tie'], None),
    'sailor_j': ('Sailor tie', 'neckwearsailortie_mr1_001', 'neckwearsailortie_mr1_001_regular_t_un_mid_full', 'jewellery',
                 'neckwear', 'A short knotted sailor tie at the collar', _NECK + ['sailor tie', 'sailor', 'neckerchief', 'tie'], None),
    'stetho_j': ('Stethoscope', 'neckwearstethoscope_mr1_000', 'neckwearstethoscope_mr1_000_regular_u_un_mid_full',
                 'jewellery', 'neckwear', 'A doctor’s stethoscope around the neck', _STETHO, None),
    'tie0_l': ('Necktie', 'neckweartie_fr1_000', 'neckweartie_fr1_000_regular_t_un_long_full', 'jewellery', 'neckwear',
               'A long necktie, worn over the shirt', _TIE, None),
    'tie2_l': ('Necktie, model 2', 'neckweartie_fr1_002', 'neckweartie_fr1_002_regular_t_un_mid_full', 'jewellery', 'neckwear',
               'The model of the tie Lucia wears in a story look (ebdc77de), in another colour', _TIE, 'L:neckweartie_fr1_002'),
    'bow_l': ('Neck bow', 'neckwearpussybow_fr1_000', 'neckwearpussybow_fr1_000_regular_t_un_mid_full', 'jewellery', 'neckwear',
              'A soft bow tied at the collar (a pussy bow)', _NECK + ['neck bow', 'bow', 'pussy bow', 'blouse', 'tie'], None),
    'stetho_l': ('Stethoscope', 'neckwearstethoscope_fr1_000', 'neckwearstethoscope_fr1_000_regular_u_un_mid_full',
                 'jewellery', 'neckwear', 'A doctor’s stethoscope around the neck', _STETHO, None),
     
    'cateye_j': ('Fun Cat Eye Shades', 'shadesnovelty_mr1_000', 'shadesnovelty_mr1_000_regular_ws00_full', 'glasses', 'glasses',
                 'The Fun Cat Eye Shades in a colour no shop sells', _CATEYE, 'J:shadesnovelty_mr1_000:e34621d5'),
     
    'ambassador_j': ('Crowex Ambassador', 'watchcrowex_mr1_000', 'watchcrowex_mr1_000_regular_ws00_full', 'jewellery', 'wrist',
                     'The Crowex Ambassador in a colour no shop or hideout gives', _CROWEX + ['ambassador'],
                     'J:watchcrowex_mr1_000:8cd6cbf7'),
    'submerge_j': ('Crowex Submerge', 'watchcrowex_mr1_001', 'watchcrowex_mr1_001_regular_ws00_full', 'jewellery', 'wrist',
                   'The Crowex Submerge in a colour no shop or hideout gives', _CROWEX + ['submerge', 'diver watch'], None),
    'octane_j': ('Crowex Octane', 'watchcrowex_mr1_002', 'watchcrowex_mr1_002_regular_ws00_full', 'jewellery', 'wrist',
                 'The Crowex Octane in a colour no shop or hideout gives', _CROWEX + ['octane', 'chronograph'], None),
    'ambassador_l': ('Crowex Ambassador', 'watchcrowex_fr1_000', 'watchcrowex_fr1_000_regular_ws00_full', 'jewellery', 'wrist',
                     'The Crowex Ambassador in a colour no shop or hideout gives', _CROWEX + ['ambassador'],
                     'L:watchcrowex_fr1_000:8cd6cbf7'),
    'submerge_l': ('Crowex Submerge', 'watchcrowex_fr1_001', 'watchcrowex_fr1_001_regular_ws00_full', 'jewellery', 'wrist',
                   'The Crowex Submerge in a colour no shop or hideout gives', _CROWEX + ['submerge', 'diver watch'],
                   'L:watchcrowex_fr1_001:7085935d'),
    'octane_l': ('Crowex Octane', 'watchcrowex_fr1_002', 'watchcrowex_fr1_002_regular_ws00_full', 'jewellery', 'wrist',
                 'The Crowex Octane in a colour no shop or hideout gives', _CROWEX + ['octane', 'chronograph'], None),
     
    'riviere0_l': ('Riviere necklace', 'necklaceriviere_fr1_000', 'necklaceriviere_fr1_000_large_ws04_full', 'jewellery', 'neck',
                   'A riviere necklace, a line of stones, on a large model no shop sells', _RIVIERE, None),
    'riviere1_l': ('Riviere necklace, model 1', 'necklaceriviere_fr1_001', 'necklaceriviere_fr1_001_regular_ws00_full',
                   'jewellery', 'neck', 'A riviere necklace, a line of stones, on a model no shop sells', _RIVIERE, None),
    'riviere2_l': ('Riviere necklace, model 2', 'necklaceriviere_fr1_002', 'necklaceriviere_fr1_002_regular_ws02_full',
                   'jewellery', 'neck', 'A riviere necklace, a line of stones, on a model no shop sells', _RIVIERE, None),
}


 
_SEC = ['security', 'security guard', 'guard', 'private security', 'uniform', 'costume']
_GUARDS, _WAREHOUSE = ['security guards'], ['warehouse security guards']


def _sec(id, who, kind, colour, rgb, worn):
     
    name, model, rest, cat, sub, what, words = SEC_KINDS[kind]
    body = 'mr1' if who == 'jason' else 'fr1'
    model = model % body
    return _p(id, who, cat, '%s (costume, %s)' % (name, colour), model, '%s_%s' % (model, rest), what,
              words + _SEC + [colour], colour=colour, rgb=rgb, worn=worn, sub=sub)


 
SEC_KINDS = {
    'polo': ('Security guard polo shirt', 'tshirtpolo_%s_003', 'regular_oc_tu_short_full', 'tops', None,
             'The private security guards’ uniform polo shirt, short sleeves, tucked in', ['polo', 'polo shirt', 'shirt']),
    'cargo': ('Security guard cargo trousers', 'pantscargo_%s_000', 'regular_mw_long_full', 'bottoms', None,
              'The private security guards’ uniform cargo trousers', ['cargo', 'cargos', 'cargo pants', 'trousers', 'pants']),
    'cap': ('Security guard cap', 'hatcapcasual_%s_001', 'regular_ws00_full', 'hats', 'hats',
            'The private security guards’ plain baseball cap', ['cap', 'baseball cap', 'hat']),
    'belt': ('Duty belt', 'beltattachmentpolice_%s_000', 'regular_ws00_full', 'other', None,
             'The duty belt security guards wear, Lucia’s model of Jason’s Police duty '
             'belt (03b49e0f)', ['duty belt', 'police belt', 'belt', 'police']),
}
SECURITY = [
     
    _sec('18c35e07', 'jason', 'polo', 'navy', '#17293d', _GUARDS),
    _sec('2ab5d7df', 'jason', 'polo', 'yellow', '#fcff01', _WAREHOUSE),
    _sec('230f4b5f', 'jason', 'cargo', 'brown', '#7a6c52', _GUARDS),
    _sec('1d320b58', 'jason', 'cargo', 'navy', '#082144', _WAREHOUSE),
    _sec('7660646d', 'jason', 'cap', 'black', '#212121', _GUARDS),
     
    _sec('65601d69', 'lucia', 'polo', 'navy', '#041936', _GUARDS),
    _sec('2c462b1b', 'lucia', 'polo', 'yellow', '#fcff01', _WAREHOUSE),
    _sec('6e46059e', 'lucia', 'cargo', 'brown', '#7a6c52', _GUARDS),
    _sec('a415dd52', 'lucia', 'cargo', 'navy', '#082144', _WAREHOUSE),
    _sec('8820ed70', 'lucia', 'cap', 'navy', '#11294c', _GUARDS),
    _sec('6d9f056e', 'lucia', 'cap', 'black', '#212121', _WAREHOUSE),
    _sec('1cd3b40f', 'lucia', 'belt', 'black', '#212121', ['bank, prison and other security guards']),
]


PIECES = [
     
    _p('408405aa', 'jason', 'full', 'Animal suit (Mascot costume, orange)', 'costumeanimal_mr1_004',
       'costumeanimal_mr1_004_regular_ws00_full', 'The Mascot outfit’s one-piece animal suit, in orange',
       _FURRY + ['animal suit', 'onesie', 'full body', 'orange'], internal='garment_costumeanimal_mr1_004_003_007',
       colour='orange', noshow='xbox'),                  
    _p('6515cecd', 'jason', 'full', 'Animal suit (Mascot costume, pink)', 'costumeanimal_mr1_004',
       'costumeanimal_mr1_004_regular_ws00_full', 'The Mascot outfit’s one-piece animal suit, in pink',
       _FURRY + ['animal suit', 'onesie', 'full body', 'pink'], internal='garment_costumeanimal_mr1_004_003_005',
       colour='pink'),
    _p('c69879c5', 'jason', 'hats', 'Novelty mask (Mascot costume, orange)', 'masksnovelty_mr1_060',
       'masksnovelty_mr1_060_hc_un_full', 'The Mascot outfit’s big animal head, in orange',
       _FURRY + ['mascot head', 'animal head', 'head', 'mask', 'orange'], internal='garment_masksnovelty_mr1_060_001_001',
       colour='orange', rgb='#bc4a00'),
    _p('31e1a092', 'jason', 'other', 'Novelty gloves (Mascot costume, colour 7)', 'glovesnovelty_mr1_000',
       'glovesnovelty_mr1_000_large_short_full', 'The mascot costume’s gloves, colour 7 (the orange suit’s number)',
       _FURRY + ['gloves', 'paws', 'mascot gloves'], internal='garment_glovesnovelty_mr1_000_003_007'),
    _p('23a0040f', 'jason', 'other', 'Novelty gloves (Mascot costume, colour 6)', 'glovesnovelty_mr1_000',
       'glovesnovelty_mr1_000_large_short_full', 'The mascot costume’s gloves, colour 6 (the white suit’s number)',
       _FURRY + ['gloves', 'paws', 'mascot gloves'], internal='garment_glovesnovelty_mr1_000_003_006'),
    _p('d33c31b3', 'jason', 'other', 'Novelty gloves (costume, colour 1)', 'glovesnovelty_mr1_000',
       'glovesnovelty_mr1_000_large_short_full', 'The mascot costume’s glove model in another set’s colour 1',
       _FURRY + ['gloves', 'paws'], internal='garment_glovesnovelty_mr1_000_002_001'),
    _p('8c896b7a', 'jason', 'shoes', 'Novelty shoes (Mascot costume, colour 6)', 'shoesnovelty_mr1_000',
       'shoesnovelty_mr1_000_low_fh_full', 'The mascot costume’s big shoes, colour 6 (the white suit’s number)',
       _FURRY + ['shoes', 'feet', 'paws', 'mascot shoes'], internal='garment_shoesnovelty_mr1_000_003_006', state=LACED),
    _p('07e75ff4', 'jason', 'shoes', 'Novelty shoes (costume, colour 1)', 'shoesnovelty_mr1_000',
       'shoesnovelty_mr1_000_low_fh_full', 'The mascot costume’s shoe model in another set’s colour 1',
       _FURRY + ['shoes', 'feet', 'paws'], internal='garment_shoesnovelty_mr1_000_002_001', state=LACED),
    _p('a839d1ac', 'jason', 'shoes', 'Novelty shoes (costume, model 3)', 'shoesnovelty_mr1_003',
       'shoesnovelty_mr1_003_low_fh_full', 'Another model of big novelty shoes',
       _ANIMAL + ['shoes', 'feet', 'paws'], internal='garment_shoesnovelty_mr1_003_002_001', state=LACED),
    _p('7fe398da', 'jason', 'other', 'Tail (Mascot costume, colour 7)', 'beltattachmentnovelty_mr1_000',
       'beltattachmentnovelty_mr1_000_large_ws00_full',
       'A fluffy tail worn at the belt, the model of the Mascot outfit’s belt piece, colour 7 (the orange suit’s number)',
       _FURRY + ['tail', 'fluffy tail', 'fox tail', 'belt'], internal='garment_beltattachmentnovelty_mr1_000_003_007',
       noshow='xbox'),                                   
    _p('5424b945', 'jason', 'other', 'Tail (costume, tan)', 'beltattachmentnovelty_mr1_001',
       'beltattachmentnovelty_mr1_001_large_ws00_full', 'A tan tail worn at the belt',
       _ANIMAL + ['tail', 'dog tail', 'cat tail', 'belt', 'tan'], internal='garment_beltattachmentnovelty_mr1_001_002_001',
       colour='tan'),
     
    _p('ae55c064', 'jason', 'full', 'Animal onesie (costume)', 'costumeanimal_mr1_000',
       'costumeanimal_mr1_000_regular_ws00_full',
       'A one-piece onesie, the model number of Lucia’s Peewees x Mr Enigma Onesie (costumeanimal_fr1_000) on Jason’s body',
       _ANIMAL + ['onesie', 'kigurumi', 'pyjamas', 'full body', 'peewees'], internal='garment_costumeanimal_mr1_000_001_001'),
    _p('83350801', 'jason', 'full', 'Animal onesie (costume, colour 2)', 'costumeanimal_mr1_000',
       'costumeanimal_mr1_000_regular_ws00_full', 'The same onesie from another set of colours',
       _ANIMAL + ['onesie', 'kigurumi', 'pyjamas', 'full body', 'peewees'], internal='garment_costumeanimal_mr1_000_003_001'),
    _p('1a63cd8e', 'jason', 'full', 'Animal bodysuit (costume)', 'costumeanimal_mr1_005',
       'costumeanimal_mr1_005_regular_ws00_full', 'A close-fitting one-piece animal bodysuit',
       _ANIMAL + ['bodysuit', 'body suit', 'onesie', 'catsuit', 'full body'], internal='garment_costumeanimal_mr1_005_002_001'),
    _p('764295ab', 'jason', 'hats', 'Eagle mascot head (costume)', 'masksnovelty_mr1_058',
       'masksnovelty_mr1_058_hc_un_full', 'A big cartoon eagle head with a yellow beak, like the Mascot outfit’s head',
       _FURRY + ['mascot head', 'animal head', 'head', 'bird', 'eagle', 'mask']),
    _p('f253ef95', 'jason', 'hats', 'Cat mascot head (costume)', 'masksnovelty_mr1_059',
       'masksnovelty_mr1_059_hc_un_full', 'A big cartoon cat head, like the Mascot outfit’s head',
       _FURRY + ['mascot head', 'animal head', 'head', 'cat', 'kitty', 'mask', 'brown'],
       internal='garment_masksnovelty_mr1_059_002_001', colour='brown', rgb='#5b4326'),
    _p('04912531', 'jason', 'hats', 'Rabbit mask (costume)', 'masksnovelty_mr1_048', 'masksnovelty_mr1_048_fc_un_full',
       'A rabbit face mask with long ears', _ANIMAL + _MASK + ['rabbit', 'bunny', 'easter'],
       internal='garment_masksnovelty_mr1_048_002_001', trunk=True),
    _p('b93f835c', 'jason', 'hats', 'Werewolf mask (costume)', 'masksnovelty_mr1_046', 'masksnovelty_mr1_046_hc_un_full',
       'A full-head werewolf mask with fangs', _ANIMAL + _MASK + ['werewolf', 'wolf', 'dog', 'monster'], trunk=True),
    _p('ed18ae9d', 'jason', 'hats', 'Animal head mask (costume)', 'masksnovelty_mr1_073', 'masksnovelty_mr1_073_hc_un_full',
       'A full-head animal mask with a snout and pointed ears', _ANIMAL + _MASK + ['animal head', 'pig', 'bear'],
       internal='garment_masksnovelty_mr1_073_002_001', trunk=True),
    _p('9a68cb54', 'jason', 'hats', 'Bird head mask (costume)', 'masksnovelty_mr1_066', 'masksnovelty_mr1_066_hcfo_un_full',
       'A full-head bird mask with a crest and a beak', _ANIMAL + _MASK + ['bird', 'rooster', 'chicken', 'animal head'],
       colour='yellow', rgb='#bebebe', trunk=True),
    _p('5275975e', 'jason', 'hats', 'Antlers (costume)', 'hatnovelty_mr1_008', 'hatnovelty_mr1_008_large_ws00_full',
       'Deer antlers worn on the head', _ANIMAL + ['antlers', 'deer', 'reindeer', 'horns', 'hat', 'christmas'],
       internal='garment_hatnovelty_mr1_008_002_001'),
    _p('0bd741ce', 'jason', 'hats', 'Bunny masquerade mask (red)', 'masksmasquerade_mr1_011',
       'masksmasquerade_mr1_011_fc_un_full', 'A masquerade eye mask with bunny ears', ['bunny', 'rabbit', 'masquerade',
       'animal', 'furry', 'ears'] + _MASK, colour='red', worn=['Dante Fresh', 'Gil Reynolds'], trunk=True),
    _p('8a8f4553', 'jason', 'bottoms', 'Mermaid tail (Merman costume)', 'costumetail_mr1_000',
       'costumetail_mr1_000_compression_ws00_full', 'A blue scaled fish tail over both legs, the Merman’s',
       _MERMAN + ['tail', 'fish tail', 'blue', 'furry'], internal='garment_costumetail_mr1_000_002_001', colour='blue',
       rgb='#2d7dcc', worn=['the Merman']),
    _p('13275913', 'jason', 'under', 'Shell pasties (Merman costume)', 'tapepasties_mr1_001',
       'tapepasties_mr1_001_chest_ws01_full', 'Two sea shells on the chest, the Merman’s', _MERMAN + ['shells', 'pasties'],
       internal='garment_tapepasties_mr1_001_002_001', worn=['the Merman']),
    _p('738cc501', 'jason', 'glasses', 'Novelty goggles (costume)', 'gogglesnovelty_mr1_000',
       'gogglesnovelty_mr1_000_regular_ws00_full', 'Big novelty goggles', ['goggles', 'novelty', 'costume', 'party'],
       internal='garment_gogglesnovelty_mr1_000_002_001'),
    _p('b049e8a5', 'jason', 'glasses', 'Star shades (orange)', 'shadesnovelty_mr1_001', 'shadesnovelty_mr1_001_regular_ws00_full',
       'Star-shaped party shades', ['star', 'stars', 'shades', 'sunglasses', 'party', 'novelty', 'costume', 'orange'],
       internal='garment_shadesnovelty_mr1_001_002_001', colour='orange', rgb='#e59e39'),
     
    _p('f6ecd8e2', 'jason', 'hats', 'Zombie mask (costume)', 'masksnovelty_mr1_057', 'masksnovelty_mr1_057_hc_un_full',
       'A full-head rotting zombie mask', _MASK + ['zombie', 'monster', 'horror'],
       internal='garment_masksnovelty_mr1_057_002_001', trunk=True),
    _p('7164f04c', 'jason', 'hats', 'Gimp hood (costume, black)', 'masksnovelty_mr1_044', 'masksnovelty_mr1_044_hc_un_full',
       'A tight full-head hood with a collar', _MASK + ['gimp', 'bondage', 'latex', 'hood', 'black'],
       internal='garment_masksnovelty_mr1_044_002_002', colour='black', rgb='#0b0b0b', worn=['Gil Reynolds'], trunk=True),
    _p('45ea9958', 'jason', 'hats', 'Gimp hood (costume, charcoal)', 'masksnovelty_mr1_044', 'masksnovelty_mr1_044_hc_un_full',
       'A tight full-head hood with a collar', _MASK + ['gimp', 'bondage', 'latex', 'hood', 'black'],
       internal='garment_masksnovelty_mr1_044_002_001', colour='charcoal', rgb='#1e1e1e', worn=['Gil Reynolds'], trunk=True),
    _p('98c44f30', 'jason', 'hats', 'Ball gag (costume)', 'masksnovelty_mr1_067', 'masksnovelty_mr1_067_ud_un_full',
       'A ball gag on a strap', ['gag', 'ball gag', 'bondage', 'gimp', 'costume'],
       internal='garment_masksnovelty_mr1_067_002_001', trunk=True),
    _p('82545bdc', 'jason', 'hats', 'Creepy Man Mask (costume, red)', 'masksnovelty_mr1_047', 'masksnovelty_mr1_047_hc_un_full',
       'The Creepy Man Mask’s model in a red colour no shop sells', _MASK + ['creepy', 'red'], colour='red', trunk=True),
    _p('e4230d32', 'jason', 'hats', 'Old Person Mask (costume)', 'masksnovelty_mr1_053', 'masksnovelty_mr1_053_hc_un_full',
       'The Old Person Mask’s model in a colour no shop sells', _MASK + ['old man', 'old person'],
       internal='garment_masksnovelty_mr1_053_002_001', worn=['Gil Reynolds'], trunk=True),
    _p('2aa17e91', 'jason', 'hats', 'Caricature mask (costume, slicked hair)', 'masksnovelty_mr1_064', 'masksnovelty_mr1_064_fc_un_full',
       'A rubber face mask of a man with slicked hair', _MASK + ['man', 'politician', 'caricature'],
       internal='garment_masksnovelty_mr1_064_002_001', trunk=True),
    _p('e5853c87', 'jason', 'hats', 'Caricature mask (costume, grinning man)', 'masksnovelty_mr1_071', 'masksnovelty_mr1_071_hc_un_full',
       'A full-head mask of a grinning man', _MASK + ['man', 'grin', 'caricature'],
       internal='garment_masksnovelty_mr1_071_002_001', trunk=True),
    _p('b5e1e9e8', 'jason', 'hats', 'Caricature mask (costume, side parting)', 'masksnovelty_mr1_072', 'masksnovelty_mr1_072_hc_un_full',
       'A full-head mask of a man with a side parting', _MASK + ['man', 'caricature'],
       internal='garment_masksnovelty_mr1_072_002_001', trunk=True),
    _p('c961c1de', 'jason', 'hats', 'Gas mask (costume)', 'masksgas_mr1_000', 'masksgas_mr1_000_hc_un_full',
       'A full-face gas mask with a filter', ['gas mask', 'mask', 'hazmat', 'respirator', 'costume'],
       internal='garment_masksgas_mr1_000_002_001', trunk=True),
    _p('db90cf40', 'jason', 'hats', 'Dust mask (costume)', 'masksdust_mr1_000', 'masksdust_mr1_000_fc_un_full',
       'A white dust mask', ['dust mask', 'mask', 'costume'], internal='garment_masksdust_mr1_000_002_001',
       trunk=True),
    _p('566c6919', 'jason', 'hats', 'Demon horns (costume)', 'schornsdemon_mr1_000', 'schornsdemon_mr1_000_regular_ws00_full',
       'A pair of curved horns', ['demon', 'devil', 'horns', 'halloween', 'costume'],
       internal='garment_schornsdemon_mr1_000_002_001'),
    _p('9851d678', 'jason', 'hats', 'Wooden demon mask (costume)', 'schelmetdemon_mr1_000',
       'schelmetdemon_mr1_000_regular_ws00_full', 'A long carved wooden face mask', ['demon', 'devil', 'mask', 'wooden mask',
       'halloween', 'costume'], internal='garment_schelmetdemon_mr1_000_002_001'),
     
    _p('87eaf5ef', 'jason', 'shoes', 'Motocross boots (Billy’s, white)', 'bootsmotorcross_mr1_000',
       'bootsmotorcross_mr1_000_calf_fh_full', 'Billy’s white motocross racing boots, the model of Jason’s own Motocross '
       'Boots in a colour no shop sells', ['boots', 'motocross', 'motorcross', 'racing boots', 'race boots', 'dirt bike',
       'billy', 'alpine', 'white'], colour='white', rgb='#acacac', fam='J:bootsmotorcross_mr1_000:669806ce',
       worn=['Billy']),
     
    _p('5622698a', 'jason', 'tops', 'Firefighter coat (costume)', 'coatturnout_mr1_000', 'coatturnout_mr1_000_loose_c_hl_full',
       'A firefighter’s turnout coat with reflective stripes', ['firefighter', 'fireman', 'turnout', 'coat', 'uniform',
       'costume'], colour='khaki', rgb='#a09068'),
    _p('dc93521c', 'jason', 'bottoms', 'Firefighter trousers (costume)', 'pantsturnout_mr1_000',
       'pantsturnout_mr1_000_loose_mw_long_full', 'A firefighter’s turnout trousers', ['firefighter', 'fireman', 'turnout',
       'trousers', 'pants', 'uniform', 'costume'], colour='brown', rgb='#7a6c52'),
    _p('fd2bb3ed', 'jason', 'hats', 'Firefighter helmet (costume)', 'helmetfirefighter_mr1_000',
       'helmetfirefighter_mr1_000_large_ws00_full', 'A firefighter’s helmet', ['firefighter', 'fireman', 'helmet', 'uniform',
       'costume'], colour='black', rgb='#1e1e1e'),
    _p('f2b22559', 'jason', 'full', 'Flight suit (costume, green)', 'fullbodyflightsuit_mr1_000',
       'fullbodyflightsuit_mr1_000_regular_ws00_full', 'A pilot’s one-piece flight suit', ['flight suit', 'pilot', 'jumpsuit',
       'coverall', 'uniform', 'astronaut', 'costume', 'green'], colour='green', rgb='#3b4c39'),
    _p('5a4a0cb8', 'jason', 'full', 'Flight suit (costume, white)', 'fullbodyflightsuit_mr1_000',
       'fullbodyflightsuit_mr1_000_regular_ws00_full', 'A pilot’s one-piece flight suit', ['flight suit', 'pilot', 'jumpsuit',
       'coverall', 'uniform', 'astronaut', 'space suit', 'costume', 'white'], colour='white', rgb='#ececea'),
    _p('6d4b34aa', 'jason', 'full', 'Wetsuit (costume, black)', 'fullbodyscuba_mr1_000',
       'fullbodyscuba_mr1_000_compression_ws00_full', 'A full scuba wetsuit', ['wetsuit', 'scuba', 'diver', 'diving',
       'bodysuit', 'swim', 'costume', 'black'], colour='black', rgb='#1e1e1e'),
    _p('65af7810', 'jason', 'tops', 'Lab coat (costume)', 'coatmedical_mr1_000', 'coatmedical_mr1_000_regular_o_hl_full',
       'A white doctor’s coat', ['lab coat', 'doctor', 'medical', 'scientist', 'coat', 'uniform', 'costume', 'white'],
       colour='white', rgb='#d0d0ce'),
    _p('f70c339b', 'jason', 'tops', 'Scrubs top (costume, blue)', 'tshirtscrubs_mr1_000',
       'tshirtscrubs_mr1_000_regular_cc_un_short_full', 'A short-sleeved hospital scrubs top', ['scrubs', 'doctor', 'nurse',
       'medical', 'hospital', 'uniform', 'costume', 'blue'], colour='blue', rgb='#3863a3'),
    _p('abfc95ad', 'jason', 'shoes', 'Shoe covers (costume)', 'shoescovers_mr1_000', 'shoescovers_mr1_000_low_fh_full',
       'Disposable shoe covers', ['shoe covers', 'booties', 'medical', 'hospital', 'forensic', 'costume'],
       internal='garment_shoescovers_mr1_000_002_001'),
    _p('ce622271', 'jason', 'hats', 'Top hat (costume)', 'hattophat_mr1_000', 'hattophat_mr1_000_large_ws00_full',
       'A tall top hat with a band', ['top hat', 'hat', 'magician', 'ringmaster', 'costume', 'red'], colour='red',
       rgb='#920000'),
    _p('37afc76e', 'jason', 'hats', 'Campaign hat (costume, black)', 'hatcampaign_mr1_000', 'hatcampaign_mr1_000_large_ws00_full',
       'A wide-brimmed campaign hat, as rangers and drill sergeants wear', ['campaign hat', 'ranger', 'drill sergeant',
       'smokey', 'hat', 'uniform', 'costume', 'black'], colour='black', rgb='#212121'),
    _p('585bd111', 'jason', 'hats', 'Uniform cap (costume, black)', 'hatuniform_mr1_000', 'hatuniform_mr1_000_regular_ws00_full',
       'A peaked uniform cap', ['uniform cap', 'captain', 'pilot', 'chauffeur', 'sailor', 'hat', 'cap', 'costume', 'black'],
       colour='black', rgb='#212121'),
    _p('499964a2', 'jason', 'tops', 'Pyjama shirt (costume, navy)', 'shirtpajama_mr1_000',
       'shirtpajama_mr1_000_regular_c_cc_un_short_full', 'A short-sleeved pyjama shirt with piping', ['pyjamas', 'pajamas',
       'pjs', 'sleepwear', 'shirt', 'costume', 'navy'], internal='garment_shirtpajama_mr1_000_002_001', colour='navy',
       rgb='#000042'),
    _p('9e0cbabd', 'jason', 'bottoms', 'Pyjama shorts (costume, navy)', 'shortspajama_mr1_000',
       'shortspajama_mr1_000_regular_mw_mid_full', 'Pyjama shorts with piping', ['pyjamas', 'pajamas', 'pjs', 'sleepwear',
       'shorts', 'costume', 'navy'], internal='garment_shortspajama_mr1_000_002_001', colour='navy', rgb='#000042'),
     
     
     
     
     
     
    _p('b9871841', 'lucia', 'shoes', 'High-heeled combat boots (Vicki’s dancer outfit)', 'bootscombat_fr1_003',
       'bootscombat_fr1_003_calf_sh_full', 'Black lace-up calf boots on a high heel, from Vicki’s dancer outfit with the '
       'fishnets', ['boots', 'heels', 'high heels', 'heeled boots', 'platform', 'combat boots', 'dancer', 'stripper',
       'vicki', 'black'], colour='black', rgb='#1c1c1c', worn=['Vicki', 'Monalisa'], offered=False),
    _p('fb74931b', 'lucia', 'shoes', 'High-heeled combat boots, model 2 (Vicki’s dancer outfit)', 'bootscombat_fr1_002',
       'bootscombat_fr1_002_calf_sh_full', 'Black high-heeled calf boots from Vicki’s bikini dancer look',
       ['boots', 'heels', 'high heels', 'heeled boots', 'platform', 'combat boots', 'dancer', 'stripper', 'vicki',
        'black'], colour='black', worn=['Vicki'], offered=False),
    _p('7f442986', 'lucia', 'hats', 'Bunny masquerade mask (red)', 'masksmasquerade_fr1_011',
       'masksmasquerade_fr1_011_fc_un_full', 'A masquerade eye mask with bunny ears', ['bunny', 'rabbit', 'masquerade',
       'animal', 'furry', 'ears'] + _MASK, colour='red', worn=['Camila Fuentes'], trunk=True),
    _p('33c11108', 'lucia', 'glasses', 'Star shades (yellow)', 'shadesnovelty_fr1_001', 'shadesnovelty_fr1_001_regular_ws00_full',
       'Star-shaped party shades', ['star', 'stars', 'shades', 'sunglasses', 'party', 'novelty', 'costume', 'yellow'],
       colour='yellow', rgb='#efe93f'),
    _p('1304977e', 'lucia', 'hats', 'Monster mask (costume)', 'masksnovelty_fr1_050', 'masksnovelty_fr1_050_fc_un_full',
       'A green monster face mask with red eyes', _MASK + ['monster', 'creature', 'green', 'horror'], trunk=True),
    _p('739e9f8d', 'lucia', 'hats', 'Cyborg mask (costume)', 'masksnovelty_fr1_075', 'masksnovelty_fr1_075_fc_un_full',
       'A white face mask with glass eyes and wires', _MASK + ['cyborg', 'robot', 'doll', 'creepy', 'horror'],
       internal='garment_masksnovelty_fr1_075_002_001', trunk=True),
    _p('759d771d', 'lucia', 'hats', 'Demon horns (costume)', 'schornsdemon_fr1_001', 'schornsdemon_fr1_001_regular_ws00_full',
       'A pair of long curved horns', ['demon', 'devil', 'horns', 'halloween', 'costume'],
       internal='garment_schornsdemon_fr1_001_002_001'),
    _p('b44fbbd1', 'lucia', 'other', 'Demon claws (costume)', 'fingernailscostume_fr1_000',
       'sc_fast_demon_fingernailscostume_fr1_000_long_ws00_full', 'Long pointed costume fingernails',
       ['demon', 'devil', 'claws', 'nails', 'fingernails', 'halloween', 'costume'],
       internal='garment_sc_fast_demon_fingernailscostume_fr1_000_002_001'),
    _p('be89e82d', 'lucia', 'other', 'Demon toenails (costume)', 'toenailscostume_fr1_000',
       'sc_fast_demon_toenailscostume_fr1_000_long_ws00_full', 'Long pointed costume toenails',
       ['demon', 'devil', 'claws', 'nails', 'toenails', 'halloween', 'costume'],
       internal='garment_sc_fast_demon_toenailscostume_fr1_000_002_001'),
    _p('356158ca', 'lucia', 'tops', 'Demon strap top (costume)', 'scuppergarmentdemon_fr1_000',
       'scuppergarmentdemon_fr1_000_regular_ws00_full', 'A red strappy top with hanging ribbons', ['demon', 'devil', 'top',
       'straps', 'halloween', 'costume', 'red'], internal='garment_scuppergarmentdemon_fr1_000_002_001', colour='red'),
    _p('38a6b07a', 'lucia', 'full', 'Maid dress (costume)', 'dressuniform_fr1_001', 'dressuniform_fr1_001_regular_mid_full',
       'A black maid’s dress with a white apron and collar', ['maid', 'french maid', 'housekeeper', 'apron', 'dress',
       'uniform', 'costume', 'black'], internal='garment_dressuniform_fr1_001_002_001', worn=['Emelda']),
    _p('80c79f84', 'lucia', 'tops', 'Firefighter coat (costume)', 'coatturnout_fr1_000', 'coatturnout_fr1_000_loose_c_hl_full',
       'A firefighter’s turnout coat with reflective stripes', ['firefighter', 'turnout', 'coat', 'uniform', 'costume'],
       colour='khaki', rgb='#a09068'),
    _p('2e37a72a', 'lucia', 'bottoms', 'Firefighter trousers (costume)', 'pantsturnout_fr1_000',
       'pantsturnout_fr1_000_loose_mw_long_full', 'A firefighter’s turnout trousers', ['firefighter', 'turnout', 'trousers',
       'pants', 'uniform', 'costume'], colour='khaki', rgb='#a09068'),
    _p('c0ef1b4e', 'lucia', 'hats', 'Firefighter helmet (costume)', 'helmetfirefighter_fr1_000',
       'helmetfirefighter_fr1_000_large_ws00_full', 'A firefighter’s helmet', ['firefighter', 'helmet', 'uniform', 'costume'],
       internal='garment_helmetfirefighter_fr1_000_002_001', colour='black', rgb='#1e1e1e'),
    _p('8d087f6a', 'lucia', 'tops', 'Lab coat (costume)', 'coatmedical_fr1_000', 'coatmedical_fr1_000_regular_o_hl_full',
       'A white doctor’s coat', ['lab coat', 'doctor', 'medical', 'scientist', 'coat', 'uniform', 'costume', 'white'],
       colour='white', rgb='#d0d0ce'),
    _p('44e14540', 'lucia', 'tops', 'Scrubs top (costume, blue)', 'tshirtscrubs_fr1_000',
       'tshirtscrubs_fr1_000_regular_cc_un_short_full', 'A short-sleeved hospital scrubs top', ['scrubs', 'doctor', 'nurse',
       'medical', 'hospital', 'uniform', 'costume', 'blue'], colour='blue', rgb='#3863a3'),
    _p('21ad8296', 'lucia', 'tops', 'Scrubs top (costume, purple)', 'tshirtscrubs_fr1_000',
       'tshirtscrubs_fr1_000_regular_cc_un_short_full', 'A short-sleeved hospital scrubs top', ['scrubs', 'doctor', 'nurse',
       'medical', 'hospital', 'uniform', 'costume', 'purple'], colour='purple', rgb='#532a62'),
    _p('760b7e9d', 'lucia', 'shoes', 'Shoe covers (costume, blue)', 'shoescovers_fr1_000', 'shoescovers_fr1_000_low_fh_full',
       'Disposable shoe covers', ['shoe covers', 'booties', 'medical', 'hospital', 'forensic', 'costume', 'blue'],
       colour='blue'),
    _p('040588cb', 'lucia', 'hats', 'Dust mask (costume)', 'masksdust_fr1_000', 'masksdust_fr1_000_fc_un_full',
       'A blue dust mask', ['dust mask', 'mask', 'costume'], internal='garment_masksdust_fr1_000_002_001',
       trunk=True),
    _p('6a346878', 'lucia', 'hats', 'Campaign hat (costume, green)', 'hatcampaign_fr1_000', 'hatcampaign_fr1_000_large_ws00_full',
       'A wide-brimmed campaign hat, as park rangers wear', ['campaign hat', 'ranger', 'park ranger', 'smokey', 'hat',
       'uniform', 'costume', 'green'], colour='green', rgb='#002413'),
    _p('fea8ef09', 'lucia', 'under', 'Bondage harness (costume, black)', 'brabondage_fr1_000',
       'brabondage_fr1_000_regular_ws00_full', 'A strappy chest harness', ['bondage', 'harness', 'straps', 'bra', 'lingerie',
       'costume', 'black'], colour='black', worn=['Monalisa']),
    _p('bf973a9e', 'lucia', 'under', 'Bondage harness (costume, red)', 'brabondage_fr1_000',
       'brabondage_fr1_000_regular_ws00_full', 'A strappy chest harness', ['bondage', 'harness', 'straps', 'bra', 'lingerie',
       'costume', 'red'], colour='red', worn=['Monalisa']),
    _p('6e835cda', 'lucia', 'under', 'Lingerie teddy (costume, red)', 'lingerieteddy_fr1_003',
       'lingerieteddy_fr1_003_slim_ws00_full', 'A corset-style lingerie teddy', ['lingerie', 'teddy', 'corset', 'bunny',
       'costume', 'red'], colour='red'),
    _p('7d769fff', 'lucia', 'under', 'Pasties (costume, gold)', 'tapepasties_fr1_001', 'tapepasties_fr1_001_chest_ws01_full',
       'Two round gold pasties', ['pasties', 'showgirl', 'costume', 'gold'], colour='gold', worn=['Monalisa']),
    _p('d37144eb', 'lucia', 'full', 'Nightgown (costume, pink)', 'dressnightgown_fr1_000', 'dressnightgown_fr1_000_loose_mid_full',
       'A loose short-sleeved nightgown', ['nightgown', 'nightie', 'nightdress', 'pyjamas', 'sleepwear', 'dress', 'costume',
       'pink'], colour='pink', rgb='#e1b4e3', worn=['Rita']),
     
     
     
    _bag('4dae84cd', 'jason', 'tank_j0', 'black', worn=['Chart Friend']),
    _bag('846ee34e', 'jason', 'tank_j0', 'green'),
    _bag('0d04898d', 'jason', 'tank_j1', None, internal='garment_backpacktank_mr1_001_002_001'),
     
     
    _bag('be75df73', 'lucia', 'tank_l0', 'black'),
    _bag('2d717649', 'lucia', 'tank_l0', 'green'),
    _bag('99de687d', 'lucia', 'tank_l0', 'silver'),
     
    _drop('07d365ef', 'jason', 'novelty12_j', 1),
    _drop('4ffd3a23', 'jason', 'wolf_j', 1),
    _drop('423b9ea0', 'jason', 'wolf_j', 2),
    _drop('537cc122', 'jason', 'wolf_j', 3),
    _drop('3b91d3f6', 'jason', 'creepy_j', 1),
    _drop('6d3fb751', 'jason', 'creepy_j', 2),
    _drop('5f059add', 'jason', 'creepy_j', 3),
    _drop('6ee43aa6', 'jason', 'creepy_j', 4),
    _drop('a0446deb', 'jason', 'rabbit_j', 1),
    _drop('69267fb0', 'jason', 'rabbit_j', 2),
    _drop('5255520e', 'jason', 'rabbit_j', 3),
    _drop('e987e8e6', 'jason', 'hockey_jd', 4),
    _drop('50e92edf', 'jason', 'tac2_j', 1),
    _drop('3ed38ab4', 'jason', 'tac2_j', 2),
     
    _drop('bbf65c54', 'lucia', 'wolf_l', 1),
    _drop('696fb740', 'lucia', 'wolf_l', 2),
    _drop('585f151f', 'lucia', 'wolf_l', 3),
    _drop('32b227c2', 'lucia', 'creepy_l', 1),
    _drop('2080835f', 'lucia', 'creepy_l', 2),
    _drop('5ebd7fd8', 'lucia', 'creepy_l', 3),
    _drop('d1ce4b4d', 'lucia', 'rabbit_l', 1),
    _drop('e708f5c2', 'lucia', 'rabbit_l', 2),
    _drop('74629077', 'lucia', 'rabbit_l', 3),
    _drop('60ce5f51', 'lucia', 'hockey_ld', 4),
    _drop('8bbacef2', 'lucia', 'tac2_l', 1),
    _drop('324d2df4', 'lucia', 'tac3_l', 1),
    _drop('d127451a', 'lucia', 'half_ld', 3),
     
    _mask('457baaa0', 'jason', 'ski1_j', 'black', '#141515', worn=["Dre'Quan", 'Papa Audacity']),
    _mask('6aa07bc6', 'jason', 'ski1_j', 'black', '#212121', label='black, Erjon', worn=['Erjon']),
    _mask('8322c5ff', 'jason', 'ski1_j', 'blue', '#25313d'),
    _mask('3e36550b', 'jason', 'ski1_j', 'dark grey', '#454545', worn=['Papa Audacity']),
    _mask('44092d54', 'jason', 'ski1_j', 'dark red', '#850000', worn=['Burim']),
    _mask('61ba4e85', 'jason', 'ski1_j', 'green', '#70c263'),
    _mask('262abf64', 'jason', 'ski1_j', 'grey', '#706663', worn=['Papa Audacity']),
    _mask('d9f44208', 'jason', 'ski1_j', 'grey', '#75787d', label='grey, Papa Audacity', worn=['Papa Audacity']),
    _mask('00331e29', 'jason', 'ski1_j', 'navy', '#081e3d'),
    _mask('199a2846', 'jason', 'ski1_j', 'olive'),
    _mask('bd0c620d', 'jason', 'ski1_j', 'red', '#900000'),
    _mask('7eebf4fe', 'jason', 'ski1_j', 'sand', '#bba88a', worn=['Papa Audacity']),
    _mask('86a8f594', 'jason', 'ski1_j', 'tan', '#bd9571'),
    _mask('41ddaa43', 'jason', 'ski1_j', 'white', '#e5e1de'),
    _mask('f2a53c14', 'jason', 'ski3_j', 'blue', '#25313d'),
    _mask('6c919508', 'jason', 'ski3_j', 'dark grey', '#282f35', worn=['Jasir']),
    _mask('83d72b9d', 'jason', 'ski3_j', 'light purple', '#beb0d1'),
    _mask('a77c3806', 'jason', 'ski3_j', 'red', '#900000', worn=['Bledar']),
    _mask('702b32b0', 'jason', 'ski3_j', 'sand', '#bba88a'),
    _mask('b80ec4f0', 'jason', 'ski3_j', 'white', '#e5e1de'),
    _mask('dd0e08b7', 'jason', 'ski3_j', 'yellow', '#fcff01'),
    _mask('3cb73d53', 'jason', 'ski2_j', 'black'),
    _mask('b8024552', 'jason', 'ski2_j', 'blue', worn=['Gabriel']),
    _mask('30e97fb6', 'jason', 'ski2_j', 'pink', worn=['Emilio Rayos']),
    _mask('c4539598', 'jason', 'ski2_j', 'red'),
     
     
     
     
    _mask('a47368b8', 'jason', 'dive_j', 'blue'),
    _mask('dc3fb7e1', 'jason', 'dive_j', 'brown'),
    _mask('16ab09f8', 'jason', 'dive_j', 'charcoal', '#2b2b2b'),
    _mask('773dca1c', 'jason', 'dive_j', 'green'),
    _mask('aea5ca5f', 'jason', 'dive_j', 'orange'),
    _mask('381f9ee6', 'jason', 'dive_j', 'red'),
    _mask('c829904e', 'jason', 'dive_j', 'white'),
    _mask('a2e5ef14', 'jason', 'dive1_j'),
    _mask('aec16a48', 'jason', 'dive2_j', 'black', '#212121', internal='garment_masksdiving_mr1_002_002_001'),
    _mask('44b41d4b', 'jason', 'dive2_j', 'blue'),
    _mask('dce8fc00', 'jason', 'dive2_j', 'grey'),
    _mask('b16c4586', 'jason', 'hockey_j', 'beige', '#d8ccbc'),
    _mask('d25e3d81', 'jason', 'hockey_j', 'khaki', '#aea292'),
    _mask('21ef99fc', 'jason', 'hockey_j', 'sand', '#c7b59a'),
    _mask('0e65362b', 'jason', 'spiked_j'),
    _mask('cdc9fafa', 'jason', 'tac2_j', 'olive'),
    _mask('62600721', 'jason', 'tac3_j'),
    _mask('5659a4cf', 'jason', 'half_j', 'black'),
    _mask('87fe65df', 'jason', 'half_j', 'brown'),
    _mask('b81a0d3e', 'jason', 'half_j', 'olive'),
    _mask('c37cf5d1', 'jason', 'resp_j', 'charcoal', '#3c3d37', internal='garment_masksrespirator_mr1_000_002_001'),
    _mask('a28d8da0', 'jason', 'monster_j', internal='garment_masksnovelty_mr1_050_002_001'),
     
    _mask('fbda2fe9', 'lucia', 'ski1_l', 'blue', '#2a5e6b'),
    _mask('f46ca6d9', 'lucia', 'ski1_l', 'dark grey', '#454545'),
    _mask('165f6e1d', 'lucia', 'ski1_l', 'olive'),
    _mask('81415503', 'lucia', 'ski3_l', 'green'),
    _mask('208fb72a', 'lucia', 'ski3_l', 'white'),
    _mask('d0f91787', 'lucia', 'ski2_l', 'black'),
    _mask('58ca7cb0', 'lucia', 'ski2_l', 'pink', worn=['Andrea']),
     
    _mask('605a72f3', 'lucia', 'dive_l', 'blue'),
    _mask('635da1f8', 'lucia', 'dive_l', 'dark grey', '#2b2b2b'),
    _mask('c98adb3b', 'lucia', 'dive_l', 'green'),
    _mask('adf716f6', 'lucia', 'dive_l', 'pink'),
    _mask('bff7e672', 'lucia', 'dive_l', 'red'),
    _mask('897b8231', 'lucia', 'dive_l', 'white'),
    _mask('29af43ee', 'lucia', 'dive_l', 'yellow'),
     
     
    _kit('1b43865c', 'jason', 'cowboy0_j', 'black', '#151515'),
    _kit('9ffa843a', 'jason', 'cowboy0_j', 'grey', '#7e7669'),
    _kit('f4b3c533', 'jason', 'cowboy0_j', 'khaki', '#b08f6c'),
    _kit('d86f4229', 'jason', 'cowboy0_j', 'olive', '#7a6c52'),
    _kit('2828ef8c', 'jason', 'cowboy0_j', 'silver', '#c3bcb6'),
    _kit('10e10139', 'jason', 'cowboy3_j', 'beige', '#e1c8aa'),
    _kit('910cc98c', 'jason', 'cowboy3_j', 'black', '#282828'),
    _kit('a359b9e4', 'jason', 'cowboy3_j', 'brown', worn=['Andrés'], internal='garment_hatcowboy_mr1_003_002_001'),
    _kit('aaf13f8a', 'jason', 'cowboy3_j', 'khaki', '#aea292'),
    _kit('44d2fbe1', 'jason', 'cowboy3_j', 'sand', '#d2bb9b'),
    _kit('d01abe99', 'jason', 'cowboy3_j', 'tan', '#bc9e5e', worn=['Chester']),
    _kit('4c43a922', 'jason', 'cowboy3_j', 'white', '#eaeaea'),
    _kit('472ea600', 'jason', 'cowboy4_j', 'beige', '#e1c8aa'),
    _kit('ab91e761', 'jason', 'cowboy4_j', 'black', '#242424'),
    _kit('16f9df15', 'jason', 'cowboy4_j', 'khaki', '#aea292'),
    _kit('b46dee92', 'jason', 'cowboy4_j', 'tan', '#bc9e5e'),
    _kit('cae51b6b', 'jason', 'cowboy4_j', 'white', '#eaeaea'),
    _kit('42d4e165', 'jason', 'cowboy6_j', 'brown', '#a9692a', worn=['Andrés']),
    _kit('433aeea8', 'jason', 'cowboy6_j', 'navy', worn=['Mario the dancer']),
    _kit('1b704735', 'jason', 'cowboy6_j', 'purple', '#4e3930'),
    _kit('914a5713', 'jason', 'cowboy6_j', 'silver', '#d3cbc6'),
     
    _kit('f5f047de', 'jason', 'fedora0_j', 'black', '#212121', worn=['Dr. Ray D’Angelo', 'Royce']),
    _kit('0cdc76e3', 'jason', 'fedora0_j', 'grey', '#867368'),
    _kit('62711c4c', 'jason', 'fedora0_j', 'olive', '#7a6c52'),
    _kit('ef0be439', 'jason', 'fedora0_j', 'tan', '#b89b7e'),
    _kit('8c133a3a', 'jason', 'fedora0_j', 'white', '#f1e6c5', worn=['Gil Reynolds']),
    _kit('0c453595', 'jason', 'panama1_j', 'beige', '#d3bda3'),
    _kit('e28b223d', 'jason', 'panama1_j', 'black', '#2b2b2b'),
    _kit('7ff1ac47', 'jason', 'panama1_j', 'cream', '#e1d7c2', internal='garment_hatfedora_mr1_001_002_001'),
    _kit('e837d8b0', 'jason', 'panama1_j', 'grey', '#867368', worn=['Royce']),
    _kit('cde297c5', 'jason', 'panama1_j', 'khaki', '#a5856c'),
    _kit('9086f59d', 'jason', 'panama1_j', 'olive', '#7a6c52'),
    _kit('2c0e1c34', 'jason', 'panama1_j', 'white', '#f1e6c5'),
    _kit('a80ee67f', 'jason', 'panama2_j', 'beige', '#d3bda3'),
    _kit('cf3398b7', 'jason', 'panama2_j', 'black', '#1b1b1b'),
    _kit('27c85d3f', 'jason', 'panama2_j', 'khaki', '#a5856c'),
    _kit('563a513e', 'jason', 'andres_j', 'black', '#212121', worn=['Andrés', 'Kenny Brewster'], internal='garment_hatfedora_mr1_005_002_001'),
    _kit('bcf1efb0', 'jason', 'andres_j', 'blue', '#4a708f'),
    _kit('02faf2ab', 'jason', 'andres_j', 'cream', '#cebda7', worn=['Andrés']),
    _kit('5dad5eb6', 'jason', 'andres_j', 'dark red', '#4c1717', worn=['Andrés', 'Herbert Watson']),
    _kit('b80525cb', 'jason', 'andres_j', 'khaki', '#a47f5c'),
    _kit('7923d493', 'jason', 'andres_j', 'navy', '#021731'),
    _kit('dee7b1a1', 'jason', 'andres_j', 'tan', '#bc9e5e'),
    _kit('d407caa7', 'jason', 'andres_j', 'white', '#e7e7e7'),
    _kit('25a71545', 'jason', 'fedora6_j', 'black', '#1b1b1b'),
    _kit('26fbe077', 'jason', 'fedora6_j', 'brown', '#664f18'),
    _kit('17fcfaac', 'jason', 'fedora6_j', 'dark brown', '#2e2215'),
    _kit('ab89e389', 'jason', 'fedora6_j', 'grey', '#867368'),
    _kit('a866869a', 'jason', 'fedora6_j', 'olive', '#776c3e'),
     
    _kit('7756aa73', 'lucia', 'cowboy0_l', 'black'),
    _kit('24eafc92', 'lucia', 'cowboy0_l', 'blue'),
    _kit('6510e525', 'lucia', 'cowboy0_l', 'pink'),
    _kit('64aef787', 'lucia', 'cowboy0_l', 'red'),
    _kit('097046ae', 'lucia', 'cowboy1_l', 'black', '#232325'),
    _kit('40a9fa8a', 'lucia', 'cowboy1_l', 'pink', '#89255c'),
     
    _kit('9cf8c60d', 'lucia', 'panama1_l', 'black', '#2b2b2b'),
    _kit('03900954', 'lucia', 'panama1_l', 'cream', '#e1d7c2', internal='garment_hatfedora_fr1_001_002_001'),
    _kit('84e78d9b', 'lucia', 'panama1_l', 'gold', '#daac4f'),
    _kit('ee6b3307', 'lucia', 'panama1_l', 'khaki', '#a5856c'),
    _kit('f143db7a', 'lucia', 'panama2_l', 'beige', '#d3bda3', worn=['Maryam Ansari']),
    _kit('6b8fdb73', 'lucia', 'panama2_l', 'khaki', '#a5856c', internal='garment_hatfedora_fr1_002_002_001'),
    _kit('a7c30fe1', 'lucia', 'panama2_l', 'white', '#e1d7c2'),
    _kit('27f6dd09', 'lucia', 'fedora4_l', 'black', '#212121'),
    _kit('c0d47621', 'lucia', 'fedora4_l', 'brown'),
    _kit('3f98deed', 'lucia', 'fedora4_l', 'khaki', '#a47f5c', worn=['the hotel widow']),
    _kit('73c624b0', 'lucia', 'fedora4_l', 'olive', '#7a6c52'),
     
    _kit('c17dc169', 'jason', 'tie0_j', 'black', '#212121'),
    _kit('5f304f78', 'jason', 'tie0_j', 'blue'),
    _kit('0f8b3eb3', 'jason', 'tie0_j', 'burgundy', '#6c241f', internal='garment_neckweartie_mr1_000_004_001'),
    _kit('b0a32d37', 'jason', 'tie0_j', 'charcoal', '#473f34'),
    _kit('a8c9807c', 'jason', 'tie0_j', 'grey', '#867e71', worn=['Jerry Turner'], internal='garment_neckweartie_mr1_000_003_001'),
    _kit('2789f743', 'jason', 'tie0_j', 'light pink', '#ee90bd', worn=['Mike Jimenez']),
    _kit('638475df', 'jason', 'tie0_j', 'navy'),
    _kit('ad67515e', 'jason', 'tie0_j', 'olive'),
    _kit('555275bb', 'jason', 'tie0_j', 'orange', '#d34131', worn=['Jerry Turner']),
    _kit('b54c9cc9', 'jason', 'tie0_j', 'purple', '#3a1a4f', worn=['Jerry Turner']),
    _kit('7707210f', 'jason', 'tie0_j', 'red'),
    _kit('2504b992', 'jason', 'tie0_j', 'white', worn=['Jerry Turner']),
    _kit('a653f3fd', 'jason', 'tie1_j', 'black', '#212121', worn=['Gustavo']),
    _kit('42cdf68a', 'jason', 'tie1_j', 'blue'),
    _kit('a32feb54', 'jason', 'tie1_j', 'grey', '#75787d'),
    _kit('8e9a38e4', 'jason', 'tie1_j', 'navy', '#061324', worn=['Buddy Krever']),
    _kit('0edefa60', 'jason', 'tie1_j', 'orange', '#a5350e', worn=['Brian Bradley']),
    _kit('4b6ea218', 'jason', 'tie1_j', 'pink', '#ec69a6', worn=['Jerry Turner']),
    _kit('f3b59f05', 'jason', 'tie1_j', 'red', '#9e1a26', worn=['Gustavo', 'Mendez', 'President Russo']),
    _kit('704ee7b3', 'jason', 'tie1_j', 'sand', '#bba88a', worn=['Dr. Ray D’Angelo']),
    _kit('2369ddc7', 'jason', 'tie1_j', 'white', '#ececea'),
     
    _kit('9beac4b8', 'jason', 'bowtie_j', 'grey', worn=['César']),
     
    _kit('63a50bba', 'jason', 'cravat_j', 'dark red', '#501104', worn=['Halifax']),
    _kit('7b7d4867', 'jason', 'cravat_j', 'navy', '#0a2143', worn=['Halifax']),
    _kit('6c1a1360', 'jason', 'cravat_j', 'pink', '#ea62ac', worn=['Halifax']),
    _kit('dfd520fa', 'jason', 'cravat_j', 'red', '#702622', worn=['Halifax']),
    _kit('654ecd3e', 'jason', 'cravat_j', 'white', '#eee6d6'),
     
    _kit('c96b7421', 'jason', 'sailor_j', 'beige', '#e1c8aa'),
    _kit('696cb6e8', 'jason', 'sailor_j', 'black', '#1e1e1e'),
    _kit('6ee476e9', 'jason', 'sailor_j', 'blue', '#2a5e6b'),
    _kit('05324b7c', 'jason', 'sailor_j', 'charcoal', '#2c3352', internal='garment_neckwearsailortie_mr1_001_002_001'),
    _kit('0c51f66e', 'jason', 'sailor_j', 'dark grey', '#282f35'),
    _kit('205549f9', 'jason', 'sailor_j', 'green', '#6d8c7c'),
    _kit('f0ec48b4', 'jason', 'sailor_j', 'light yellow', '#f7f3b0'),
    _kit('6a048a85', 'jason', 'sailor_j', 'olive'),
    _kit('2453ca86', 'jason', 'sailor_j', 'pink', '#d62769'),
    _kit('5a22a4a9', 'jason', 'sailor_j', 'red', '#b30122'),
    _kit('b11a2043', 'jason', 'sailor_j', 'sand', '#c7b59a'),
    _kit('1f23309c', 'jason', 'sailor_j', 'white', '#ececea', worn=['the Delights bartender']),
    _kit('fc37a9ac', 'jason', 'sailor_j', 'yellow', '#e59e39'),
     
    _kit('079cc40b', 'jason', 'stetho_j', 'black'),
    _kit('48af64c0', 'jason', 'stetho_j', 'blue'),
     
    _kit('daae682d', 'lucia', 'tie0_l', 'black', '#212121'),
    _kit('95082aad', 'lucia', 'tie0_l', 'blue', '#243455'),
    _kit('f0bc906c', 'lucia', 'tie0_l', 'dark grey', '#454545'),
    _kit('bac2d77a', 'lucia', 'tie0_l', 'navy', '#15253e'),
    _kit('0cb5a80f', 'lucia', 'tie2_l', 'black'),
    _kit('9f8431c8', 'lucia', 'tie2_l', 'brown', worn=['Camila Fuentes']),
    _kit('f91aa594', 'lucia', 'tie2_l', 'navy'),
    _kit('369caa6e', 'lucia', 'tie2_l', 'pink'),
    _kit('1eb4f7a0', 'lucia', 'tie2_l', 'white'),
     
    _kit('29163744', 'lucia', 'bow_l', 'black'),
    _kit('16c3f623', 'lucia', 'bow_l', 'red'),
    _kit('38403561', 'lucia', 'bow_l', 'white'),
     
    _kit('ddb7d8eb', 'lucia', 'stetho_l', 'black'),
    _kit('bd9fda59', 'lucia', 'stetho_l', 'blue'),
     
    _kit('1e257fea', 'jason', 'cateye_j', 'green', '#00fe00'),
    _kit('2b5a97ef', 'jason', 'cateye_j', 'white', '#ececea', worn=['Kai', 'Pooch']),
     
    _kit('4bdf7ebd', 'jason', 'ambassador_j', 'brown', worn=['Gil Reynolds']),
    _kit('43b72daa', 'jason', 'ambassador_j', 'silver', worn=['Gil Reynolds']),
    _kit('675ed8a9', 'jason', 'submerge_j', 'gold', worn=['Andrés']),
    _kit('a64d48f7', 'jason', 'octane_j', 'brown'),
    _kit('ee4bbdbc', 'jason', 'octane_j', 'navy'),
    _kit('f45300a8', 'jason', 'octane_j', 'purple'),
     
    _kit('003f0af1', 'lucia', 'ambassador_l', 'brown'),
    _kit('43691ad7', 'lucia', 'ambassador_l', 'grey', worn=['Camila Fuentes']),
    _kit('210dae17', 'lucia', 'submerge_l', worn=['Valentina']),
    _kit('0bb07ca8', 'lucia', 'octane_l', worn=['Camila Fuentes']),
     
    _kit('16c4e52f', 'lucia', 'riviere0_l', 'gold', worn=['Maryam Ansari']),
    _kit('2054fa1f', 'lucia', 'riviere0_l', 'silver'),
    _kit('06e4c1af', 'lucia', 'riviere1_l', 'gold', worn=['Camila Fuentes', 'Janice']),
    _kit('20350ef5', 'lucia', 'riviere1_l', 'silver', worn=['Marissa Tercio']),
    _kit('4e162b35', 'lucia', 'riviere2_l', 'gold', worn=['the Swamp Witch']),
    _kit('6a3c1d47', 'lucia', 'riviere2_l', 'silver'),
]
PIECES += SECURITY                                        
BY_ID = {p['id']: p for p in PIECES}
TRUNK = frozenset(int(p['id'], 16) for p in PIECES if p['trunk'])
DROPPED_OK = frozenset(int(p['id'], 16) for p in PIECES if p['dropped'])    
 
 
NOT_SHOWN = {w: sorted(p['id'] for p in PIECES if not p['offered'] and p['who'] == w) for w in ('jason', 'lucia')}
NOT_SHOWN_NOTE = ('Not offered any more: the game doesn’t show it on Lucia. On an Xbox (GitHub #263) she was left barefoot '
                  'with it on, worn directly and from the car trunk alike. Pick one of her own shoes instead.')
_WHO = {'jason': 'Jason', 'lucia': 'Lucia'}
 
 
 
 
NO_SHOW = {p['id']: p['noshow'] for p in PIECES if p['noshow']}
NO_SHOW_IDS = {w: sorted(p['id'] for p in PIECES if p['noshow'] and p['who'] == w) for w in ('jason', 'lucia')}
NO_SHOW_INT = frozenset(int(g, 16) for g in NO_SHOW)
NO_SHOW_NOTE = ('Doesn’t show on Xbox (player test): on an Xbox (GitHub #297) the game never showed it on Jason, so the '
                'Outfit editor refuses it. Wear the Mascot outfit’s own piece instead.')

 
 
 
 
 
 
 
 
 
 
 
 
 
 
MASCOT_MODELS = ('costumeanimal_mr1_004', 'masksnovelty_mr1_058', 'masksnovelty_mr1_059', 'masksnovelty_mr1_060',
                 'glovesnovelty_mr1_000', 'shoesnovelty_mr1_000', 'shoesnovelty_mr1_003', 'beltattachmentnovelty_mr1_000',
                 'beltattachmentnovelty_mr1_001')
MASCOT_OUTFIT_KITS = ('b6f2da7a', 'ecd49679', '6df7e091', '37d14207', '918a3c27')      
MASCOT_IDS = frozenset(MASCOT_OUTFIT_KITS) | frozenset(p['id'] for p in PIECES if p['model'] in MASCOT_MODELS)
LUCIA_CLOSEST = {'onesie': 'ad37e894',                                   
                 'masks': ('bbf65c54', 'd1ce4b4d', '7f442986'),        
                 'looks': ('l-co-bunny', 'l-co-party-animal')}          
NO_LUCIA_MASCOT = ('The game has no Lucia version of the Mascot costume: the animal suit, the big heads, the paws, the '
                   'shoes and the tail are made for Jason’s body only. The closest for Lucia is her own Peewees x Mr '
                   'Enigma Onesie (sold in the game’s clothes shops) with an animal mask, as in the Costume looks Bunny '
                   'onesie and Party animal.')


def try_on():
     
    return {p['id']: dict({'who': p['who'], 'cat': p['cat'], 'words': p['words']}, **({'sub': p['sub']} if p['sub'] else {}))
            for p in PIECES if p['offered']}


def labels():
     
    return {p['id']: [p['name'], None, None, None, 'costume'] for p in PIECES}


def family_rows():
     
    fams, variants = {}, {}
    for p in PIECES:
        f = fams.setdefault(p['fam'], [p['who'], p['model'], p['model'].split('_')[0], None, None, [], []])
        f[6].append(p['id'])
        variants[p['id']] = [p['fam'], p['colour'], 'derived' if p['colour'] else None, p['rgb'], 'preset' if p['rgb'] else None,
                             p['colour']]
    return fams, variants


def note(p):
     
    who = _WHO[p['who']]
    out = [p['what'] + '.', 'Model %s (%s’s body).' % (p['drawable'], who)]
    if p['internal']:
        out.append('Internal name %s.' % p['internal'])
    if p['worn']:
        out.append('Worn in the game by %s.' % ' and '.join([', '.join(p['worn'][:-1]), p['worn'][-1]] if len(p['worn']) > 1
                                                             else p['worn']))
    if not p['offered']:
        out.append(NOT_SHOWN_NOTE)                       
    elif p['noshow']:
        out.append(NO_SHOW_NOTE)                         
    elif p['dropped']:
        out.append('Item id found by its internal name, a colour no shop sells; a PS5 dropped it from %s’s wardrobe after '
                   'loading a save that gave it, so it may not stay on. Not tested in an outfit on a PS5.' % who)
    else:
        out.append('Item id from GTA VI Explorer, which lists it for other characters only, none in %s’s wardrobe; the game '
                   'drops ids from other characters’ wardrobes, so it may not stay on. Not tested on a PS5.' % who)
    if p['cat'] == 'hats' and not p['trunk'] and 'mascot head' in p['words']:
        out.append('A mascot costume’s head came off even from a car trunk.')
    if p['sub'] == 'bags':
        out.append('For looks only: it holds nothing, as no garment is an inventory item.')
    elif p['trunk'] and p['sub'] != 'masks':
        out.append(KIT_TIP)                              
    elif p['trunk']:
        out.append(MASK_TIP)
    return ' '.join(out)


def evidence():
     
    return {p['id']: {'label': p['name'], 'who': p['who'], 'note': note(p), 'models': [p['model']]} for p in PIECES}

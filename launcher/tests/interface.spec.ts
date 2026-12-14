import { test, expect } from '@playwright/test';

for(const size of [{width:1040,height:680},{width:980,height:640}]){
  test(`all pages fit without page scrolling at ${size.width} × ${size.height}`,async({page})=>{
    await page.setViewportSize(size);await page.goto('/');
    const errors:string[]=[];page.on('pageerror',error=>errors.push(error.message));
    for(const label of ['Lancement','Graphismes','Contrôles','Mods','Installation','Sauvegardes','Outils','Benchmark','Journal']){
      await page.locator('nav').getByRole('button',{name:label,exact:true}).click();
      const failures=await page.locator('.page-content').evaluate(root=>{
        const outer=root.getBoundingClientRect();const bad:string[]=[];
        for(const element of root.querySelectorAll('button,input,textarea,.panel')){
          const r=element.getBoundingClientRect();if(!r.width||!r.height)continue;
          if(r.bottom>outer.bottom+1||r.top<outer.top-1||r.right>outer.right+1||r.left<outer.left-1)bad.push((element.getAttribute('aria-label')||element.className||element.textContent||'').slice(0,100));
        }return bad;
      });
      expect(failures,`Clipped controls on ${label}`).toEqual([]);
      expect(await page.evaluate(()=>document.documentElement.scrollHeight<=innerHeight&&document.documentElement.scrollWidth<=innerWidth)).toBe(true);
      if(label==='Graphismes'||label==='Outils'){
        const tabs=await page.locator('.subtabs>button').all();
        for(const tab of tabs){
          await tab.click();
          const clipped=await page.locator('.page-content input,.page-content textarea,.page-content button').evaluateAll(elements=>elements.filter(element=>{
            const r=element.getBoundingClientRect();const panel=element.closest('.panel')?.getBoundingClientRect();const root=document.querySelector('.page-content')!.getBoundingClientRect();
            return r.width>0&&r.height>0&&(r.bottom>root.bottom+1||r.right>root.right+1||(panel&&r.bottom>panel.bottom));
          }).map(e=>e.getAttribute('aria-label')||e.textContent));
          expect(clipped,`A tab clips controls on ${label}`).toEqual([]);
        }
      }
    }
    await page.locator('nav').getByRole('button',{name:'Lancement',exact:true}).click();
    const overlap=await page.locator('.quick-play').evaluate(card=>card.getBoundingClientRect().bottom>document.querySelector('.console-preview')!.getBoundingClientRect().top-8);
    expect(overlap,'The launch panel overlaps the console').toBe(false);
    expect(errors).toEqual([]);
  });
}
test('all 47 engine settings remain accessible through the compact sections',async({page})=>{
  await page.goto('/');await page.locator('nav').getByRole('button',{name:'Graphismes',exact:true}).click();
  const found=new Set<string>();
  for(const name of ['Affichage','Monde','Effets','Moteur']){
    await page.locator('.subtabs').getByRole('button',{name:new RegExp(name)}).click();
    for(const key of await page.locator('[data-setting]').evaluateAll(elements=>elements.map(e=>e.getAttribute('data-setting')!)))found.add(key);
  }
  await page.locator('nav').getByRole('button',{name:'Contrôles',exact:true}).click();
  for(const key of await page.locator('[data-setting]').evaluateAll(elements=>elements.map(e=>e.getAttribute('data-setting')!)))found.add(key);
  await page.locator('nav').getByRole('button',{name:'Mods',exact:true}).click();
  expect(await page.getByRole('switch').count()).toBe(8);
  expect(found.size+5).toBe(47);
});

test('story and modded sessions gate cheats without losing the performance profile',async({page})=>{
  await page.goto('/');
  await expect(page.getByRole('radio',{name:'Mode histoire',exact:true})).toBeChecked();
  await page.locator('nav').getByRole('button',{name:'Mods',exact:true}).click();
  await expect(page.getByRole('switch',{name:'Argent illimité',exact:true})).toBeDisabled();
  await page.locator('nav').getByRole('button',{name:'Lancement',exact:true}).click();
  await page.getByText('Partie moddée',{exact:true}).click();
  await expect(page.getByRole('radio',{name:'Partie moddée',exact:true})).toBeChecked();
  await expect(page.locator('.profile-line input:checked')).toHaveValue('Auto');
  await page.locator('nav').getByRole('button',{name:'Mods',exact:true}).click();
  const money=page.getByRole('switch',{name:'Argent illimité',exact:true});
  await expect(money).toBeEnabled();await expect(money).toBeChecked();
  await page.getByText('Argent illimité',{exact:true}).click();await expect(money).not.toBeChecked();
  await page.locator('nav').getByRole('button',{name:'Lancement',exact:true}).click();
  await page.getByText('Mode histoire',{exact:true}).click();
  await page.locator('nav').getByRole('button',{name:'Mods',exact:true}).click();
  await expect(money).toBeDisabled();
});
test('search navigates to the real control and a selection survives navigation',async({page})=>{
  await page.goto('/');await page.keyboard.press('Control+f');await page.getByRole('textbox',{name:'Rechercher un réglage'}).fill('reflets');
  await page.locator('.search-results').getByRole('button',{name:/Reflets/}).click();
  await expect(page.getByRole('combobox',{name:'Reflets',exact:true})).toBeFocused();
  await page.getByRole('combobox',{name:'Reflets',exact:true}).click();await page.getByRole('option',{name:'Moyenne',exact:true}).click();
  await page.locator('nav').getByRole('button',{name:'Lancement',exact:true}).click();
  await page.locator('nav').getByRole('button',{name:'Graphismes',exact:true}).click();
  await expect(page.getByRole('combobox',{name:'Reflets',exact:true})).toHaveValue('Moyenne');
});
test('appearance preferences and the bindings editor use HTML components',async({page})=>{
  await page.goto('/');await page.getByRole('button',{name:'Préférences',exact:true}).click();
  await page.getByText('Violet',{exact:true}).click();await expect(page.locator('html')).toHaveAttribute('data-accent','violet');
  await page.keyboard.press('Escape');await page.locator('nav').getByRole('button',{name:'Contrôles',exact:true}).click();
  await page.getByRole('button',{name:'Modifier les touches',exact:true}).click();
  await expect(page.getByRole('button',{name:'Attribuer : Avancer / accélérer',exact:true})).toBeVisible();
  await page.getByRole('button',{name:'Avancé',exact:true}).click();await expect(page.getByRole('textbox',{name:'Contenu de bindings.ini'})).toBeVisible();
  await expect(page.getByRole('button',{name:'Enregistrer',exact:true})).toBeDisabled();
});

test('all controls support key, mouse, wheel, additional bindings and physical AZERTY positions',async({page})=>{
  await page.goto('/');await page.locator('nav').getByRole('button',{name:'Contrôles',exact:true}).click();
  await page.getByRole('button',{name:'Modifier les touches',exact:true}).click();
  const found=new Set<string>();
  for(const tab of ['Déplacement','Actions','Véhicules','Menus']){
    await page.locator('.binding-toolbar').getByText(tab,{exact:true}).click();
    for(const text of await page.locator('.binding-row>label').allTextContents())found.add(text);
  }
  expect(found.size).toBe(33);
  await page.locator('.binding-toolbar').getByText('Actions',{exact:true}).click();
  const shoot=page.getByRole('button',{name:'Attribuer : Tirer',exact:true});
  await shoot.click();await page.keyboard.press('t');await expect(shoot).toHaveText('T');
  await page.getByRole('button',{name:'Ajouter : Tirer',exact:true}).click();
  await page.locator('.binding-note').click({button:'right'});await expect(shoot).toHaveText('T / Clic droit');
  await page.getByRole('button',{name:'Attribuer : Viser',exact:true}).click();
  await page.locator('.binding-note').hover();await page.mouse.wheel(0,-120);
  await expect(page.getByRole('button',{name:'Attribuer : Viser',exact:true})).toHaveText('Molette ↑');
  await page.getByRole('button',{name:'Effacer : Tirer',exact:true}).click();await expect(shoot).toHaveText('Non assigné');
  await page.locator('.binding-toolbar').getByText('Déplacement',{exact:true}).click();
  await page.getByRole('button',{name:'Attribuer : Avancer / accélérer',exact:true}).click();
  await page.evaluate(()=>window.dispatchEvent(new KeyboardEvent('keydown',{key:'z',code:'KeyW',bubbles:true,cancelable:true})));
  await page.getByRole('button',{name:'Avancé',exact:true}).click();
  const text=await page.getByRole('textbox',{name:'Contenu de bindings.ini'}).inputValue();
  expect(text).toContain('MoveUp = W');expect(text).toContain('RT = none');expect(text).toContain('LT = WheelUp');
});

test('ValMod branding and local installation actions remain available',async({page})=>{
  await page.goto('/');await page.locator('nav').getByRole('button',{name:'Mods',exact:true}).click();
  await expect(page.locator('.mod-brand').getByText('ValMod',{exact:true})).toBeVisible();
  await expect(page.getByRole('switch',{name:'Menu ValMod',exact:true})).toBeVisible();
  await page.locator('nav').getByRole('button',{name:'Installation',exact:true}).click();
  await expect(page.getByRole('button',{name:'Détecter automatiquement',exact:true})).toBeVisible();
  await expect(page.getByRole('button',{name:'Diagnostic complet',exact:true})).toBeVisible();
  await page.getByRole('button',{name:'Diagnostic complet',exact:true}).click();
  await expect(page.getByRole('button',{name:'Exporter JSON',exact:true})).toBeVisible();
});

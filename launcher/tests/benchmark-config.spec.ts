import {test,expect} from '@playwright/test';
import catalog from '../src/catalog.json' with {type:'json'};

for(const size of [{width:1040,height:680},{width:980,height:640}]){
 test(`dedicated benchmark supports every setting and keeps game configuration at ${size.width}`,async({page})=>{
  await page.setViewportSize(size);await page.goto('/');
  await page.locator('nav').getByRole('button',{name:'Benchmark',exact:true}).click();
  await page.getByRole('button',{name:'Configurer le benchmark',exact:true}).click();
  const modal=page.getByRole('dialog',{name:'Configuration du benchmark',exact:true});
  await modal.getByRole('combobox',{name:'Profil du benchmark',exact:true}).click();await page.getByRole('option',{name:'Qualité',exact:true}).click();
  const found=new Set<string>();
  for(const name of ['Affichage','Monde','Effets','Moteur']){
   await modal.getByRole('button',{name,exact:true}).click();
   for(const key of await modal.locator('[data-benchmark-setting]').evaluateAll(elements=>elements.map(e=>e.getAttribute('data-benchmark-setting')!)))found.add(key);
  }
  expect([...found].sort()).toEqual(catalog.filter(item=>'benchmarkGroup' in item).map(item=>item.key).sort());expect(found.size).toBe(39);
  await modal.getByRole('combobox',{name:'Benchmark : Compatibilité graphique',exact:true}).click();await page.getByRole('option',{name:'Performance',exact:true}).click();
  await modal.getByRole('button',{name:'Affichage',exact:true}).click();
  const fgLabel=catalog.find(item=>item.key==='FrameGen')!.label;
  const generation=modal.getByRole('combobox',{name:`Benchmark : ${fgLabel}`,exact:true});
  await expect(generation).toBeEnabled();await generation.click();await page.getByRole('option',{name:'FSR 2x',exact:true}).click();
  const upscale=modal.getByRole('combobox',{name:`Benchmark : ${catalog.find(item=>item.key==='UpscaleQuality')!.label}`,exact:true});
  await upscale.click();await page.getByRole('option',{name:'Quality',exact:true}).click();
  await expect(modal.getByRole('button',{name:'Appliquer au benchmark',exact:true})).toBeInViewport();
  const bounds=await modal.boundingBox();expect(bounds!.y).toBeGreaterThanOrEqual(0);expect(bounds!.y+bounds!.height).toBeLessThanOrEqual(size.height);
  await page.screenshot({path:`test-results/benchmark-config-${size.width}.png`});
  await modal.getByRole('button',{name:'Appliquer au benchmark',exact:true}).click();
  await expect(page.locator('.benchmark-custom')).toContainText('Qualité');await expect(page.locator('.benchmark-custom')).toContainText('FSR 2x');
  await page.locator('nav').getByRole('button',{name:'Lancement',exact:true}).click();await expect(page.locator('.profile-line input:checked')).toHaveValue('Auto');
  await page.locator('nav').getByRole('button',{name:'Benchmark',exact:true}).click();await expect(page.locator('.benchmark-custom')).toContainText('FSR 2x');
  await page.getByRole('button',{name:'Configurer le benchmark',exact:true}).click();
  await modal.getByRole('button',{name:'Moteur',exact:true}).click();await modal.getByRole('combobox',{name:'Benchmark : Compatibilité graphique',exact:true}).click();await page.getByRole('option',{name:'Stabilité',exact:true}).click();
  await modal.getByRole('button',{name:'Affichage',exact:true}).click();await expect(generation).toBeDisabled();await expect(generation).toHaveValue('Désactivé');
  await modal.getByRole('button',{name:'Annuler',exact:true}).click();await expect(page.locator('.benchmark-custom')).toContainText('FSR 2x');
 });
}

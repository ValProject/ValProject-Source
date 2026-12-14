import {test, expect} from '@playwright/test';
import fs from 'node:fs';
import path from 'node:path';

const dictionaries = Object.fromEntries(['fr','en','ru','pt','de','es'].map(lang =>
  [lang, JSON.parse(fs.readFileSync(path.resolve('src/locales',lang+'.json'),'utf8')) as Record<string,string>]));
test.use({launchOptions:{args:['--disable-gpu']}});

test('all six dictionaries cover every phrase and preserve interpolation tokens', async () => {
  const keys=Object.keys(dictionaries.fr).sort();
  for(const [lang,dict] of Object.entries(dictionaries)){
    expect(Object.keys(dict).sort(),lang).toEqual(keys);
    for(const key of keys){
      expect(dict[key].trim(),`${lang}: ${key}`).not.toBe('');
      expect(dict[key],`${lang}: ${key}`).not.toMatch(/\[\[|\]\]/);
      expect((dict[key].match(/\{\d+\}/g)||[]).sort(),`${lang}: ${key}`).toEqual((key.match(/\{\d+\}/g)||[]).sort());
    }
    for(const brand of ['Val','Project','ValProject','VALPROJECT','ValMod','Benchmark','by Squirr'])expect(dict[brand],lang).toBe(brand);
  }
});

for(const [locale,language] of [['fr-FR','fr'],['en-US','en'],['ru-RU','ru'],['pt-BR','pt'],['pt-PT','pt'],['de-DE','de'],['es-MX','es'],['it-IT','en'],['ja-JP','en']]){
  test(`automatic language ${locale} -> ${language}; all pages and setting values`, async({browser})=>{
    const context=await browser.newContext({locale,viewport:{width:980,height:640}});
    const page=await context.newPage();const errors:string[]=[];
    page.on('pageerror',e=>errors.push(e.message));
    await page.goto('/');
    const d=dictionaries[language];
    await expect(page.locator('html')).toHaveAttribute('lang',language);
    await expect(page.locator('nav>button').first()).toHaveText(d.Lancement);
    await expect(page.getByRole('radio',{name:d['Mode histoire'],exact:true})).toBeChecked();
    for(let i=0;i<9;i++){
      await page.locator('nav>button').nth(i).click();
      await expect(page.locator('.page-content')).toBeVisible();
      expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth&&document.documentElement.scrollHeight<=innerHeight)).toBe(true);
      const clipped=await page.locator('.page-content').evaluate(root=>{
        const outer=root.getBoundingClientRect();return [...root.querySelectorAll('button,input,textarea,.panel')].filter(el=>{
          const r=el.getBoundingClientRect();return r.width>0&&r.height>0&&(r.right>outer.right+1||r.left<outer.left-1||r.top<outer.top-1||r.bottom>outer.bottom+1);
        }).map(el=>el.getAttribute('aria-label')||el.textContent?.slice(0,70));
      });
      expect(clipped,`clipped controls ${locale}, page ${i}`).toEqual([]);
    }
    await page.locator('nav>button').nth(1).click();
    const resolution=page.locator('[data-setting="Resolution"] input[role="combobox"]');
    await resolution.click();
    await page.getByRole('option',{name:'1080p',exact:true}).click();
    await page.locator('nav>button').first().click();
    await expect(page.locator('[data-setting="Resolution"] input[role="combobox"]')).toHaveValue('1080p');
    await page.getByText(d['Partie moddée'],{exact:true}).click();
    await page.locator('nav>button').nth(3).click();
    await page.getByRole('button',{name:d['Point de départ'],exact:true}).click();
    await expect(page.getByRole('dialog')).toBeVisible();
    await expect(page.locator('[data-save-slot="1"] strong')).toHaveText(d['Partie moddée']+' 1');
    const name=page.locator('[data-save-slot="1"] input');
    await name.fill('Graphismes');
    await page.locator('[data-save-slot="1"] .save-profile-name button').click();
    await expect(page.locator('[data-save-slot="1"] strong')).toHaveText('Graphismes');
    if(['fr-FR','en-US','ru-RU','pt-BR','de-DE','es-MX'].includes(locale))
      await page.screenshot({path:`test-results/language-${language}.png`});
    expect(errors).toEqual([]);
    await context.close();
  });
}

test('Windows language wins over browser language; unsupported and failed detection use English',async({page})=>{
  await page.goto('/');
  const results=await page.evaluate(async()=>{
    const i=await import('/src/i18n.ts'  );
    const result=[];
    for(const value of ['FR_ca','pt-PT','de-AT','es-AR','ru-RU','it-IT','',undefined])result.push(i.resolveLanguage(value));
    await i.initializeLanguage(true,async()=> 'ru'); result.push(i.language);
    await i.initializeLanguage(true,async()=> 'ja-JP');result.push(i.language);
    await i.initializeLanguage(true,async()=> {throw new Error('test failure')});result.push(i.language);
    result.push(i.t('Lancement'));
    return result;
  });
  expect(results).toEqual(['fr','pt','de','es','ru','en','en','en','ru','en','en','Launch']);
});

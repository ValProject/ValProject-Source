import {chromium,expect} from '@playwright/test';
import {spawn} from 'node:child_process';
import {readFile,mkdir} from 'node:fs/promises';
import path from 'node:path';
const product=path.resolve(process.argv[2]||''),out=path.resolve(process.argv[3]||'');
if(!product.includes('tauri-native-test-languages'))throw Error('Use an isolated language-test installation.');
const fixture=JSON.parse(await readFile(path.join(product,'fixture.json'),'utf8'));
const dict=JSON.parse(await readFile(new URL('../src/locales/'+fixture.language+'.json',import.meta.url),'utf8'));
const version=fixture.version||'2.11.0';
const before=await readFile(path.join(fixture.state,'ValProject.ini'));
await mkdir(out,{recursive:true});
const child=spawn(path.join(product,'ValProject.exe'),[],{cwd:product,windowsHide:true,env:{...process.env,
 LOCALAPPDATA:path.dirname(fixture.state),WEBVIEW2_USER_DATA_FOLDER:path.join(out,'webview'),
 WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:'--remote-debugging-port=9369 --lang=ja-JP'},stdio:'ignore'});
let browser;
try{
 for(let i=0;i<60;i++){try{browser=await chromium.connectOverCDP('http://127.0.0.1:9369');break}catch{await new Promise(r=>setTimeout(r,500))}}
 if(!browser)throw Error('Native WebView unavailable');
 let page;
 for(let i=0;i<60;i++){page=browser.contexts().flatMap(c=>c.pages()).find(p=>p.url().includes('tauri.localhost'));if(page)break;await new Promise(r=>setTimeout(r,500))}
 if(!page)throw Error('Native application page unavailable');
 const errors=[];page.on('pageerror',e=>errors.push(e.message));
 await expect(page.locator('html')).toHaveAttribute('lang',fixture.language);
 await expect(page.locator('.edition')).toContainText(version);
 await expect(page.locator('.page-content')).toHaveAttribute('aria-busy','false',{timeout:30000});
 expect(await page.evaluate(()=>window.__TAURI_INTERNALS__.invoke('system_language'))).toBe(fixture.language);
 await expect(page.locator('nav>button').first()).toHaveText(dict.Lancement);
 const setup=page.getByRole('dialog',{name:dict['Fichiers du jeu absents'],exact:true});
 await expect(setup).toBeVisible({timeout:15000});
 await setup.getByRole('button',{name:dict['Plus tard'],exact:true}).click();
 await expect(setup).toBeHidden();
 await page.locator('nav>button').nth(2).click();
 await page.getByRole('button',{name:dict['Modifier les touches'],exact:true}).click();
 await expect(page.getByRole('dialog',{name:dict['Touches clavier et souris'],exact:true})).toBeVisible();
 await expect(page.getByRole('button',{name:dict['Attribuer : {0}'].replace('{0}',dict['Avancer / accélérer']),exact:true})).toBeVisible();
 await page.screenshot({path:path.join(out,'native-language.png')});
 await page.getByRole('button',{name:dict.Annuler,exact:true}).click();
 const result={version,nativeLanguage:fixture.language,windowsLangId:fixture.langid,
   browserLanguage:await page.evaluate(()=>navigator.language),compiledAppVerified:true,settingsUnchanged:true,gameLaunched:false};
 if(!(await readFile(path.join(fixture.state,'ValProject.ini'))).equals(before))throw Error('Private settings changed');
 expect(errors).toEqual([]);
 await page.locator('.window-controls>button').last().click();
 console.log(JSON.stringify(result,null,2));
}finally{
 if(browser)await browser.close().catch(()=>{});
 if(child.exitCode===null)child.kill();  
}

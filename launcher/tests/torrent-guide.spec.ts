import {test,expect} from '@playwright/test';
import {suppliedMagnet} from '../src/TorrentGuide';
for(const size of [{width:1040,height:680},{width:980,height:640}]){
 test(`illustrated torrent guide fits and preserves its link at ${size.width}x${size.height}`,async({page})=>{
  await page.setViewportSize(size);await page.goto('/');
  await page.locator('nav').getByRole('button',{name:'Installation',exact:true}).click();
  await page.getByRole('button',{name:'Assistant torrent',exact:true}).click();
  const dialog=page.getByRole('dialog',{name:'Assistant de téléchargement',exact:true});
  await expect(dialog.getByRole('img',{name:'Repère : installer qBittorrent depuis le lanceur',exact:true})).toHaveAttribute('aria-label','Repère : installer qBittorrent depuis le lanceur');
  await expect(dialog.getByRole('button',{name:'Installer qBittorrent',exact:true})).toBeDisabled();
  for(let step=0;step<3;step++){
   const outside=await dialog.evaluate(root=>[...root.querySelectorAll('button,input,textarea')].filter(el=>{const r=el.getBoundingClientRect();return r.width>0&&r.height>0&&(r.left<0||r.top<0||r.right>innerWidth||r.bottom>innerHeight)}).map(el=>el.textContent));
   expect(outside).toEqual([]);
   if(step===1){
    await expect(dialog.getByRole('textbox',{name:'Lien magnet à copier',exact:true})).toHaveValue(suppliedMagnet);
    await expect(dialog).toContainText('GTA6.Xbox.v1.0.2.1-CYBERLEEK');
    await expect(dialog).toContainText('Ctrl');await expect(dialog).toContainText('Maj');
    await page.evaluate(()=>Object.defineProperty(navigator,'clipboard',{configurable:true,value:{writeText:async(text:string)=>{(window as any).__torrentCopied=text}}}));
    await dialog.getByRole('button',{name:'Copier le lien',exact:true}).click();
    expect(await page.evaluate(()=>(window as any).__torrentCopied)).toBe(suppliedMagnet);
    await expect(dialog.getByRole('button',{name:'Lien copié',exact:true})).toBeVisible();
   }
   if(step<2)await dialog.getByRole('button',{name:'Suivant',exact:true}).click();
  }
  await expect(dialog).toContainText('MicrosoftGame.Config');
  await dialog.getByRole('button',{name:'Terminer',exact:true}).click();
  await expect(dialog).not.toBeVisible();
 });
}
test('invalid links cannot be copied and closing the guide preserves the installation path',async({page})=>{
 await page.goto('/');const initial=await page.getByRole('textbox',{name:'Dossier du jeu',exact:true}).inputValue();
 await page.locator('nav').getByRole('button',{name:'Installation',exact:true}).click();await page.getByRole('button',{name:'Assistant torrent',exact:true}).click();
 const dialog=page.getByRole('dialog',{name:'Assistant de téléchargement',exact:true});await dialog.getByRole('button',{name:'Suivant',exact:true}).click();
 await dialog.getByRole('textbox',{name:'Lien magnet à copier',exact:true}).fill('https://example.com/not-a-magnet');
 await expect(dialog.getByRole('button',{name:'Copier le lien',exact:true})).toBeDisabled();
 await page.keyboard.press('Escape');await page.locator('nav').getByRole('button',{name:'Lancement',exact:true}).click();
 await expect(page.getByRole('textbox',{name:'Dossier du jeu',exact:true})).toHaveValue(initial);
});

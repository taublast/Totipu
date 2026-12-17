const {chromium}=require('playwright')
const http=require('node:http'), fs=require('node:fs'), assert=require('node:assert/strict')
const pages=require('./web/pages.json')
const server=http.createServer((req,res)=>{
  const path=new URL(req.url,'http://localhost').pathname
  const file='dist'+path+(path.endsWith('/')?'index.html':'')
  if(!fs.existsSync(file)){res.writeHead(404);res.end();return}
  res.setHeader('Content-Type',({wasm:'application/wasm',js:'text/javascript',css:'text/css',png:'image/png'})[file.split('.').pop()]||'text/html; charset=utf-8')
  fs.createReadStream(file).pipe(res)
})
server.listen(0,'localhost',async()=>{
  let browser
  try{
    browser=await chromium.launch({channel:'chrome',headless:true})
    const page=await browser.newPage({viewport:{width:440,height:780}})
    const errors=[]
    page.on('pageerror',e=>{console.error(e);errors.push(e)})
    page.on('console',msg=>{if(msg.type()==='error')console.log(msg.text().slice(0,200))})
    const sitemap=fs.readFileSync('dist/sitemap.xml','utf8')
    const origin='http://localhost:'+server.address().port
    for(const [width,height] of [[390,844],[1280,720]]){
      const preview=await browser.newPage({viewport:{width,height}})
      let release
      const held = new Promise(resolve=>{release=resolve})
      await preview.route('**/*.wasm',async route=>{await held; await route.continue()})
      await preview.goto(origin+'/',{waitUntil:'domcontentloaded'})
      await preview.locator('#boot img').evaluate(img=>img.decode())
      assert(await preview.locator('#boot').isVisible())
      if(process.env.TOTIPU_SCREENSHOTS)await preview.screenshot({path:process.env.TOTIPU_SCREENSHOTS+'/boot'+width+'.png'})
      release()
      await preview.waitForSelector('#boot.done',{state:'attached',timeout:15000})
      assert(await preview.evaluate(()=>window.duiStats.frames>0))
      await preview.close()
    }
    // Legacy preferences must not hide desktop prompt or expose it on mobile.
    const prompts=[]
    for (const mobile of [false,true]) {
      const device = await browser.newPage({viewport:{width:440,height:780},isMobile:mobile,hasTouch:mobile})
      await device.addInitScript(()=>{
        window.callCount=0
        // Sound goes through drawnui-audio (Web Audio): count audio outputs it opens.
        for (const name of ['AudioContext','webkitAudioContext']) {
          const Real=window[name]; if (!Real) continue
          window[name]=class extends Real { constructor(...a){ super(...a); window.callCount++ } }
        }
        localStorage.setItem('Totipu-v1.settings','en false '+new URLSearchParams(location.search).get('tips')+' false')
      })
      const renders = []
      for (const tips of [false,true]) {
        await device.goto(origin+'/?tips='+tips)
        await device.waitForSelector('#boot',{state:'detached'})
        renders.push(await device.screenshot({clip:{x:90,y:740,width:260,height:30}}))
        assert.equal(await device.evaluate(()=>window.callCount),0)
        await device.mouse.click(47,688)
        assert.equal(await device.evaluate(()=>window.callCount),0)
        await device.mouse.click(399,39)
        await device.mouse.click(220,607)
        await device.mouse.click(220,692)
        await device.mouse.click(47,688)
        assert.ok(await device.evaluate(()=>window.callCount)>=1) // toggle preview starts sound
      }
      assert(renders[0].equals(renders[1]),'Legacy preference changed prompt')
      prompts.push(renders[0])
      await device.close()
    }
    assert(!prompts[0].equals(prompts[1]),"Desktop and mobile prompts should differ")
    // Shuffle plays the reveal chime through drawnui-audio: its Web Audio output must be running.
    // The chime's own samples are checked by the Rust tests (sparkle_buffers).
    const audioPage=await browser.newPage({viewport:{width:440,height:780}})
    await audioPage.addInitScript(()=>{
      window.contexts=[]
      for (const name of ['AudioContext','webkitAudioContext']) {
        const Real=window[name]; if (!Real) continue
        window[name]=class extends Real { constructor(...a){ super(...a); window.contexts.push(this) } }
      }
    })
    await audioPage.goto(origin+'/')
    await audioPage.waitForSelector('#boot',{state:'detached'})
    await audioPage.mouse.click(47,688)
    await audioPage.waitForFunction(()=>window.contexts.some(c=>c.state==='running'))
    await audioPage.close()
    for(const [lang,name,genre,desc] of pages){
      const code=lang.slice(0,2), dir=code==='en'?'':code+'/'
      const url=new URL(dir,process.env.TOTIPU_URL||'https://totipu.drawnui.net/').href
      assert(sitemap.includes('<loc>'+url+'</loc>'))
      const html=await (await fetch(origin+'/'+dir)).text()
      assert(html.includes('<h1>TOTIPU · '+genre+'</h1>') && html.includes('<p>'+desc+'</p>'))
      assert(html.includes('rel="canonical" href="'+url+'"'))
      assert.equal(html.match(/rel="alternate"/g).length,7)
      assert.equal(JSON.parse(html.match(/application\/ld\+json">(.*?)<\/script>/)[1]).inLanguage,lang)
      await page.goto(origin+'/'+dir)
      await page.waitForSelector('#boot',{state:'detached',timeout:15000})
      await page.waitForTimeout(850)
      if(process.env.TOTIPU_SCREENSHOTS)await page.screenshot({path:process.env.TOTIPU_SCREENSHOTS+'/'+code+'.png'})
      const key='Totipu-v1'+(dir?'.'+code:'')+'.save'
      const save=()=>page.evaluate(k=>localStorage.getItem(k),key)
      await page.mouse.click(393,689)
      await page.waitForTimeout(300)
      const first=await save()
      console.log(lang,first)
      assert(first && first.split(' ')[3]==='-1')
      if(!dir){
        await page.mouse.move(130,633)
        await page.mouse.down()
        for (const [x,y] of [[310,633],[220,477]]) await page.mouse.move(x,y,{steps:4})
        await page.mouse.up()
        await page.waitForTimeout(300)
        assert(Number((await save()).split(' ')[1]) & 1,'CAT should be placed')
        await page.reload()
        await page.waitForSelector('#boot',{state:'detached'})
        await page.mouse.click(393,689)
        await page.waitForTimeout(300)
        assert.equal((await save()).split(' ')[3],'-2')
      }
      await page.evaluate(()=>localStorage.clear())
    }
    await page.mouse.click(399,39)
    await page.mouse.click(220,305)
    await page.waitForURL(origin+'/fr/',{timeout:5000})
    await page.waitForSelector('#boot',{state:'detached'})
    assert.equal(await page.locator('html').getAttribute('lang'),'fr')
    assert.deepEqual(errors,[])
  }catch(e){console.error(e);process.exitCode=1}
  finally{await browser?.close();server.close()}
})

const fs = require('node:fs')
const path = require('node:path')
const {execFileSync} = require('node:child_process')
const pages = require('./web/pages.json')
const base = new URL(process.env.TOTIPU_URL || 'https://totipu.drawnui.net/')
if (base.protocol !== 'https:' || base.search || base.hash || base.username || base.password)
  throw Error('Expected public HTTPS base URL')
if (!base.pathname.endsWith('/')) base.pathname += '/'
const target = 'wasm32-unknown-emscripten'
const meta = JSON.parse(execFileSync('cargo',['metadata','--locked','--format-version','1','--filter-platform',target],{maxBuffer:32*1024*1024}))
const engine = meta.packages.find(p=>p.name==='drawnui')
const copy = file => fs.copyFileSync(file,path.join('dist',path.basename(file)))
fs.mkdirSync('dist',{recursive:true})
fs.mkdirSync('dist/privacy',{recursive:true})
fs.copyFileSync('web/privacy/index.html','dist/privacy/index.html')
for (const file of ['totipu.js','totipu.wasm']) copy(path.join(meta.target_directory,target,'release',file))
copy(path.join(path.dirname(engine.manifest_path),'web','drawnui_host.js'))
for (const file of ['DrawnUI-LICENSE.txt','fonts/nunito-OFL.txt','fonts/lobster-OFL.txt','web/start.js','web/style.css']) copy(file)
execFileSync(path.join(meta.target_directory,'release',process.platform==='win32'?'totipu.exe':'totipu'),[],
  {env:{...process.env,TOTIPU_ART_DIR:path.resolve('dist')}})

// Icons: favicon.ico wraps the 256 px PNG (PNG-in-ICO), the same PNG is the Apple touch icon.
const icon = fs.readFileSync('dist/icon.png')
const ico = Buffer.alloc(22); ico.writeUInt16LE(1,2); ico.writeUInt16LE(1,4); ico.writeUInt16LE(1,10); ico.writeUInt16LE(32,12)
ico.writeUInt32LE(icon.length,14); ico.writeUInt32LE(22,18)
fs.writeFileSync('dist/favicon.ico',Buffer.concat([ico,icon]))
fs.writeFileSync('dist/site.webmanifest',JSON.stringify({name:'TOTIPU',short_name:'TOTIPU',start_url:'/',display:'standalone',
  background_color:'#070b22',theme_color:'#0c1034',icons:[{src:'icon.png',sizes:'256x256',type:'image/png'}]}))
// Version stamps: a new build gets new script and wasm addresses, so browsers never mix old and new files.
const hash = file => require('node:crypto').createHash('sha256').update(fs.readFileSync(file)).digest('hex').slice(0,10)
const glue = fs.readFileSync('dist/totipu.js','utf8')
if (!glue.includes('"totipu.wasm"')) throw Error('wasm name not found in glue')
fs.writeFileSync('dist/totipu.js',glue.replace('"totipu.wasm"','"totipu.wasm?v='+hash('dist/totipu.wasm')+'"'))
const v = Object.fromEntries(['totipu.js','drawnui_host.js','start.js','style.css'].map(f=>[f,hash('dist/'+f)]))
const esc = str => str.replaceAll('&','&amp;').replaceAll('"','&quot;').replaceAll('<','&lt;')
const routes = pages.map(([lang,name])=>{
  const dir = lang==='en' ? '' : lang.slice(0,2)+'/'
  return {lang,name,dir,url:new URL(dir,base).href}
})
const alternates = [...routes,{lang:'x-default',url:base.href}].map(({lang,url})=>
  '<link rel="alternate" hreflang="'+lang+'" href="'+esc(url)+'">').join('\n')
const image = new URL('og.jpg',base).href
for (const [i,[lang,name,genre,description,how,loading,nojs,error]] of pages.entries()){
  const {dir,url} = routes[i]
  const prefix = dir ? '../' : './'
  const title = 'TOTIPU · '+genre
  const game = {'@context':'https://schema.org','@type':'VideoGame',name:'TOTIPU',url,image,
    description,genre,gamePlatform:'Web browser',applicationCategory:'GameApplication',
    inLanguage:lang,isAccessibleForFree:true}
  const links = routes.map(r=>'<a lang="'+r.lang+'" hreflang="'+r.lang+'" href="'+prefix+r.dir+'">'+esc(r.name)+'</a>').join(' ')
  fs.mkdirSync('dist/'+dir,{recursive:true})
  fs.writeFileSync('dist/'+dir+'index.html',`<!doctype html>
<html lang="${lang}"><head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<title>${esc(title)}</title>
<meta name="description" content="${esc(description)}">
<link rel="canonical" href="${esc(url)}">
${alternates}
<meta property="og:type" content="website">
<meta property="og:site_name" content="TOTIPU">
<meta property="og:url" content="${esc(url)}">
<meta property="og:title" content="${esc(title)}">
<meta property="og:description" content="${esc(description)}">
<meta property="og:image" content="${esc(image)}">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:image:alt" content="${esc(title)}">
<meta name="twitter:card" content="summary_large_image">
<meta name="twitter:title" content="${esc(title)}">
<meta name="twitter:description" content="${esc(description)}">
<meta name="twitter:image" content="${esc(image)}">
<meta name="twitter:image:alt" content="${esc(title)}">
<meta name="theme-color" content="#0c1034">
<link rel="icon" href="${prefix}favicon.ico" sizes="any">
<link rel="icon" href="${prefix}icon.png" type="image/png">
<link rel="apple-touch-icon" href="${prefix}icon.png">
<link rel="manifest" href="${prefix}site.webmanifest">
<link rel="stylesheet" href="${prefix}style.css?v=${v["style.css"]}">
<script type="application/ld+json">${JSON.stringify(game).replaceAll('<','\\u003c')}</script>
</head><body>
<main>
<div id="play">
<canvas id="canvas" aria-label="${esc(title)}"></canvas>
<div id="boot" class="drawnui-loader" data-wasm-bytes="${fs.statSync('dist/totipu.wasm').size}" role="progressbar" aria-label="${esc(loading)}">
<picture><source media="(orientation:portrait)" srcset="${prefix}splash.jpg">
<img src="${prefix}og.jpg" alt="TOTIPU" fetchpriority="high"></picture>
<noscript>${esc(nojs)}</noscript>
<div class="loading"><i></i><span data-error="${esc(error)}">${esc(loading)}</span></div></div>
</div>
<section><h1>${esc(title)}</h1><p>${esc(description)}</p><p>${esc(how)}</p>
<nav>${links}</nav></section>
</main>
<script src="${prefix}totipu.js?v=${v["totipu.js"]}"></script>
<script src="${prefix}drawnui_host.js?v=${v["drawnui_host.js"]}"></script>
<script src="${prefix}start.js?v=${v["start.js"]}"></script>
</body></html>`)
}
fs.writeFileSync('dist/sitemap.xml','<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n'+
  routes.map(r=>'  <url><loc>'+esc(r.url)+'</loc></url>').join('\n')+'\n</urlset>\n')
fs.writeFileSync('dist/robots.txt','User-agent: *\nDisallow: /*.wasm\nSitemap: '+base.href+'sitemap.xml\n')

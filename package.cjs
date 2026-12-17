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
for (const file of ['totipu.js','totipu.wasm']) copy(path.join(meta.target_directory,target,'release',file))
copy(path.join(path.dirname(engine.manifest_path),'web','drawnui_host.js'))
for (const file of ['DrawnUI-LICENSE.txt','fonts/nunito-OFL.txt','fonts/lobster-OFL.txt','web/start.js','web/style.css']) copy(file)
execFileSync(path.join(meta.target_directory,'release',process.platform==='win32'?'totipu.exe':'totipu'),[],
  {env:{...process.env,TOTIPU_ART_DIR:path.resolve('dist')}})

const esc = str => str.replaceAll('&','&amp;').replaceAll('"','&quot;').replaceAll('<','&lt;')
const routes = pages.map(([lang,name])=>{
  const dir = lang==='en' ? '' : lang.slice(0,2)+'/'
  return {lang,name,dir,url:new URL(dir,base).href}
})
const alternates = [...routes,{lang:'x-default',url:base.href}].map(({lang,url})=>
  '<link rel="alternate" hreflang="'+lang+'" href="'+esc(url)+'">').join('\n')
const image = new URL('og.png',base).href
for (const [i,[lang,name,genre,description,how,loading,nojs,error]] of pages.entries()){
  const {dir,url} = routes[i]
  const prefix = dir ? '../' : './'
  const title = 'Totipu · '+genre
  const game = {'@context':'https://schema.org','@type':'VideoGame',name:'Totipu',url,image,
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
<meta property="og:site_name" content="Totipu">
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
<link rel="icon" href="${prefix}icon.png">
<link rel="stylesheet" href="${prefix}style.css">
<script type="application/ld+json">${JSON.stringify(game).replaceAll('<','\\u003c')}</script>
</head><body>
<main>
<div id="play">
<canvas id="canvas" aria-label="${esc(title)}"></canvas>
<div id="boot" class="drawnui-loader" data-wasm-bytes="${fs.statSync('dist/totipu.wasm').size}" role="progressbar" aria-label="${esc(loading)}">
<picture><source media="(orientation:portrait)" srcset="${prefix}splash.png">
<img src="${prefix}og.png" alt="Totipu" fetchpriority="high"></picture>
<noscript>${esc(nojs)}</noscript>
<div class="loading"><i></i><span data-error="${esc(error)}">${esc(loading)}</span></div></div>
</div>
<section><h1>${esc(title)}</h1><p>${esc(description)}</p><p>${esc(how)}</p>
<nav>${links}</nav></section>
</main>
<script src="${prefix}totipu.js"></script>
<script src="${prefix}drawnui_host.js"></script>
<script src="${prefix}start.js"></script>
</body></html>`)
}
fs.writeFileSync('dist/sitemap.xml','<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n'+
  routes.map(r=>'  <url><loc>'+esc(r.url)+'</loc></url>').join('\n')+'\n</urlset>\n')
fs.writeFileSync('dist/robots.txt','User-agent: *\nDisallow: /*.wasm\nSitemap: '+base.href+'sitemap.xml\n')

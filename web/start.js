const languageLinks = [...document.querySelectorAll('nav a')]
const browserCode = navigator.language.split('-')[0]
window.totipuSystem = languageLinks.findIndex(a=>a.lang.slice(0,2)===browserCode) + 1 || 1
window.totipuLanguage = code => {
  if (code === 'auto') code = languageLinks[window.totipuSystem-1].lang.slice(0,2)
  const link = languageLinks.find(a=>a.lang.slice(0,2)===code)
  if (link && link.pathname !== location.pathname) location.replace(link.href)
}
const boot = document.getElementById('boot')
// Let browser paint mascot before synchronous shader initialization.
// DrawnUI fades loader only when first game frame has been drawn.
const painted = () => new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)))
DrawnUi.start({canvas:document.getElementById('canvas'),create:async()=>{
  const [module] = await Promise.all([createDrawnUi(), boot.querySelector('img').decode().catch(()=>{}).then(painted)])
  return module
}})
  .then(()=>{
    // Custom canvas games bypass DrawnUI control-tree readiness. Count presented frames.
    const reveal = () => {
      if (!window.duiStats.frames) return requestAnimationFrame(reveal)
      // Keep fallback content available until gameplay actually starts.
      document.querySelector('#play + section').hidden = true
      document.documentElement.style.overscrollBehavior = 'none'
      boot.classList.add('done')
      setTimeout(()=>boot.remove(),400)
    }
    requestAnimationFrame(reveal)
  })
  .catch(error=>{
    const status = boot.querySelector('span')
    boot.classList.add('failed')
    boot.setAttribute('role','alert')
    boot.removeAttribute('aria-label')
    status.textContent = status.dataset.error
    console.error(error)
  })

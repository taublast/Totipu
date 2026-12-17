addToLibrary({
  // iPadOS may report desktop Safari even when connected to a keyboard.
  totipu_mobile: () => Number(
    navigator.userAgentData?.mobile ||
    /Android|iPhone|iPad|iPod|Mobile|Tablet|Silk/i.test(navigator.userAgent) ||
    (navigator.platform === 'MacIntel' && navigator.maxTouchPoints > 1) ||
    matchMedia('(pointer: coarse) and (hover: none)').matches
  ),
  totipu_language: () => window.totipuSystem,
  totipu_read__deps: ['$UTF8ToString', '$stringToUTF8'],
  totipu_read: (key, buf, size) => {
    const name = UTF8ToString(key)
    let data = ''
    try { data = localStorage.getItem(name) || '' } catch {}
    // Each localized URL starts in its own language while retaining other preferences.
    if (name.endsWith('.settings')) {
      data = data.replace(/^\S*/, document.documentElement.lang.slice(0,2))
    }
    return stringToUTF8(data, buf, size)
  },
  totipu_write__deps: ['$UTF8ToString'],
  totipu_write: (key, value) => {
    const name = UTF8ToString(key), data = UTF8ToString(value)
    try { localStorage.setItem(name, data) } catch {}
    if (name.endsWith('.settings')) window.totipuLanguage(data.split(' ')[0])
  },
  totipu_audio: (data, len) => {
    // One player prevents trailing speech from overlapping letter reveals.
    const audio = window.totipuPlayer || (window.totipuPlayer = new Audio())
    audio.pause()
    let binary = ''
    for (let i=0; i<len; i+=8192) {
      binary += String.fromCharCode(...HEAPU8.subarray(data+i, data+Math.min(len,i+8192)))
    }
    audio.src = 'data:audio/wav;base64,' + btoa(binary)
    // First load may be silent until browser allows playback after user input.
    audio.play().catch(()=>{})
  }
})

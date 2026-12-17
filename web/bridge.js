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
    const url = URL.createObjectURL(new Blob([HEAPU8.slice(data, data + len)], {type:'audio/wav'}))
    const audio = new Audio(url)
    audio.onended = audio.onerror = () => URL.revokeObjectURL(url)
    audio.play().catch(audio.onerror)
  }
})

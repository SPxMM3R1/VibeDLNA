import type { Theme } from './dlna'

const STORAGE_KEY = 'vibedlna-theme'

export function getInitialTheme(): Theme {
  if (typeof window === 'undefined') {
    return 'dark'
  }

  const requested = new URLSearchParams(window.location.search).get('theme')
  if (requested === 'light' || requested === 'dark') {
    return requested
  }

  try {
    const stored = window.localStorage.getItem(STORAGE_KEY)
    if (stored === 'light' || stored === 'dark') {
      return stored
    }
  } catch {
    // Almacenamiento bloqueado: seguimos con la preferencia del prototipo.
  }

  return 'dark'
}

export function applyTheme(theme: Theme): void {
  document.documentElement.classList.toggle('dark', theme === 'dark')
  document.documentElement.style.colorScheme = theme
}

export function persistTheme(theme: Theme): void {
  try {
    window.localStorage.setItem(STORAGE_KEY, theme)
  } catch {
    // Sin persistencia si el navegador la bloquea.
  }
}

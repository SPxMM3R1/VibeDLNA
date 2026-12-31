export type PageId = 'inicio' | 'carpetas' | 'reproductores' | 'actividad' | 'opciones'
export type Theme = 'dark' | 'light'
export type ActivityKind = 'play' | 'nav' | 'sys' | 'err'
export type ActivityFilter = 'all' | ActivityKind

export interface FolderItem {
  id: string
  path: string
  videos: number
  audio: number
  images: number
  size: string
  status: 'ready' | 'scanning'
  missingThumbnails?: number
}

export interface ActivityEntry {
  id: string
  time: string
  kind: ActivityKind
  message: string
}

export interface PlayerView {
  id: string
  name: string
  meta: string
  lastSeen: string
}

export interface WatchingEntry {
  id: string
  title: string
  player: string
  playerId: string
  percent: number
  position: string
}

export interface ResumeEntry {
  id: string
  title: string
  path: string
  player: string
  percent: number
}

export interface ShareState {
  videos: boolean
  audio: boolean
  images: boolean
  watch: boolean
}

export interface PreferenceState {
  autoStart: boolean
  startWithWindows: boolean
  minimizeToTray: boolean
  keepAwake: boolean
}

export interface LibraryTotals {
  videos: number
  audio: number
  images: number
  thumbnailsTotal: number
  thumbnailsReady: number
}

export const SERVER_ADDRESS = 'http://192.168.1.20:8210/description.xml'
export const SERVER_HOST = '192.168.1.20:8210'
export const LOG_PATH = '%APPDATA%\\VibeDLNA\\VibeDLNA.log'
export const APP_VERSION = '1.1.1'
export const DEFAULT_DEVICE_NAME = 'VibeDLNA - Sala'

export const PAGE_LABELS: Record<PageId, string> = {
  inicio: 'Inicio',
  carpetas: 'Carpetas',
  reproductores: 'Reproductores',
  actividad: 'Actividad',
  opciones: 'Opciones',
}

export const ACTIVITY_KIND_LABELS: Record<ActivityKind, string> = {
  play: 'Reproduce',
  nav: 'Navega',
  sys: 'Servidor',
  err: 'Error',
}

export const ACTIVITY_FILTERS: { value: ActivityFilter; label: string }[] = [
  { value: 'all', label: 'Todo' },
  { value: 'play', label: 'Reproducción' },
  { value: 'nav', label: 'Navegación' },
  { value: 'sys', label: 'Servidor' },
  { value: 'err', label: 'Errores' },
]

export const initialFolders: FolderItem[] = [
  {
    id: 'folder-multimedia',
    path: 'D:\\Multimedia',
    videos: 3,
    audio: 2,
    images: 3,
    size: '14,8 GB',
    status: 'ready',
    missingThumbnails: 1,
  },
  {
    id: 'folder-series',
    path: 'D:\\Series',
    videos: 2,
    audio: 0,
    images: 0,
    size: '38,2 GB',
    status: 'ready',
    missingThumbnails: 0,
  },
]

export const initialPlayers: PlayerView[] = [
  {
    id: 'hisense-65a6',
    name: 'Hisense 65A6',
    meta: 'TV · VibeDLNA Player · 192.168.1.42',
    lastSeen: 'hace 4 min',
  },
  {
    id: 'kodi-salon',
    name: 'Kodi (Salón)',
    meta: 'Windows · Kodi 20.1 · 192.168.1.31',
    lastSeen: 'hace 2 días',
  },
]

export const initialWatching: WatchingEntry[] = [
  {
    id: 'dune',
    title: 'Dune: Parte dos',
    player: 'Hisense 65A6',
    playerId: 'hisense-65a6',
    percent: 42,
    position: '1:12:08 / 2:46:00',
  },
]

export const initialResume: ResumeEntry[] = [
  {
    id: 'dune',
    title: 'Dune: Parte dos',
    path: 'D:\\Multimedia\\Películas',
    player: 'Hisense 65A6',
    percent: 42,
  },
  {
    id: 'severance',
    title: 'Severance · T1E03',
    path: 'D:\\Series\\Severance',
    player: 'Kodi (Salón)',
    percent: 68,
  },
]

export const initialActivity: ActivityEntry[] = [
  {
    id: 'log-1',
    time: '13:44:20',
    kind: 'play',
    message: 'Hisense 65A6 reproduce Dune: Parte dos (2160p HEVC · E-AC3 5.1)',
  },
  {
    id: 'log-2',
    time: '13:44:12',
    kind: 'nav',
    message: 'Hisense 65A6 abrió D:\\Multimedia\\Películas (8 de 642)',
  },
  {
    id: 'log-3',
    time: '13:42:10',
    kind: 'sys',
    message: 'Anuncio DLNA enviado en la red local.',
  },
  {
    id: 'log-4',
    time: '13:42:10',
    kind: 'sys',
    message: 'Servidor iniciado en http://192.168.1.20:8210/description.xml',
  },
  {
    id: 'log-5',
    time: '13:42:09',
    kind: 'sys',
    message: 'Iniciando el servidor con 2 carpeta(s)…',
  },
  {
    id: 'log-6',
    time: '13:42:08',
    kind: 'sys',
    message: 'App lista.',
  },
]

export const defaultShareState: ShareState = {
  videos: true,
  audio: true,
  images: true,
  watch: true,
}

export const defaultPreferences: PreferenceState = {
  autoStart: true,
  startWithWindows: true,
  minimizeToTray: true,
  keepAwake: false,
}

export function nowTime(): string {
  return new Intl.DateTimeFormat('es-ES', {
    hour: '2-digit',
    minute: '2-digit',
    second: '2-digit',
    hour12: false,
  }).format(new Date())
}

export function normalizeText(value: string): string {
  return value
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase()
    .trim()
}

export function formatThousands(value: number): string {
  return new Intl.NumberFormat('es-ES').format(value)
}

export function folderTotal(folder: FolderItem): number {
  return folder.videos + folder.audio + folder.images
}

export function folderSummary(folder: FolderItem): string {
  const parts: string[] = []
  if (folder.videos > 0) {
    parts.push(`${formatThousands(folder.videos)} ${folder.videos === 1 ? 'video' : 'videos'}`)
  }
  if (folder.audio > 0) {
    parts.push(`${formatThousands(folder.audio)} ${folder.audio === 1 ? 'canción' : 'canciones'}`)
  }
  if (folder.images > 0) {
    parts.push(`${formatThousands(folder.images)} ${folder.images === 1 ? 'imagen' : 'imágenes'}`)
  }
  if (parts.length === 0) {
    parts.push('Sin archivos compatibles')
  }
  if (folder.size && folder.size !== '—') {
    parts.push(folder.size)
  }
  return parts.join(' · ')
}

export function libraryTotals(folders: FolderItem[], share: ShareState): LibraryTotals {
  const raw = folders.reduce(
    (acc, folder) => ({
      videos: acc.videos + folder.videos,
      audio: acc.audio + folder.audio,
      images: acc.images + folder.images,
      missing: acc.missing + (folder.missingThumbnails ?? 0),
    }),
    { videos: 0, audio: 0, images: 0, missing: 0 },
  )

  const videos = share.videos ? raw.videos : 0
  const audio = share.audio ? raw.audio : 0
  const images = share.images ? raw.images : 0
  const thumbnailsTotal = videos + audio + images
  const missing = share.videos ? raw.missing : 0

  return {
    videos,
    audio,
    images,
    thumbnailsTotal,
    thumbnailsReady: Math.max(0, thumbnailsTotal - missing),
  }
}

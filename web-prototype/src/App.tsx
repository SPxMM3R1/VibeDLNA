import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import {
  ArrowDownToLine,
  Copy,
  Folder,
  FolderPlus,
  LayoutDashboard,
  Moon,
  Power,
  RefreshCw,
  ScrollText,
  Settings2,
  Square,
  Sun,
  Tv,
} from 'lucide-react'
import { toast } from 'sonner'

import { CommandMenu, type CommandAction } from '@/components/command-menu'
import { ConsoleFooter, Masthead } from '@/components/chrome'
import { AddFolderDialog, RemoveFolderDialog } from '@/components/folder-dialogs'
import { ActivityPage } from '@/components/pages/activity-page'
import { FoldersPage } from '@/components/pages/folders-page'
import { OverviewPage } from '@/components/pages/overview-page'
import { PlayersPage } from '@/components/pages/players-page'
import { SettingsPage } from '@/components/pages/settings-page'
import { TooltipProvider } from '@/components/ui/tooltip'
import { Toaster } from '@/components/ui/sonner'
import {
  APP_VERSION,
  DEFAULT_DEVICE_NAME,
  PAGE_LABELS,
  SERVER_ADDRESS,
  defaultPreferences,
  defaultShareState,
  initialActivity,
  initialFolders,
  initialPlayers,
  initialResume,
  initialWatching,
  libraryTotals,
  nowTime,
} from '@/lib/dlna'
import type {
  ActivityEntry,
  ActivityKind,
  FolderItem,
  PageId,
  PreferenceState,
  ShareState,
  Theme,
} from '@/lib/dlna'
import { applyTheme, getInitialTheme, persistTheme } from '@/lib/theme'

const PAGE_ORDER: PageId[] = ['inicio', 'carpetas', 'reproductores', 'actividad', 'opciones']

async function copyToClipboard(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text)
    return true
  } catch {
    // Seguimos con el método clásico si el portapapeles moderno está bloqueado.
  }

  try {
    const area = document.createElement('textarea')
    area.value = text
    area.setAttribute('readonly', '')
    area.style.position = 'fixed'
    area.style.opacity = '0'
    document.body.appendChild(area)
    area.focus()
    area.select()
    const copied = document.execCommand('copy')
    area.remove()
    return copied
  } catch {
    return false
  }
}

function App() {
  const [page, setPage] = useState<PageId>('inicio')
  const [theme, setTheme] = useState<Theme>(getInitialTheme)
  const [running, setRunning] = useState(true)
  const [folders, setFolders] = useState<FolderItem[]>(initialFolders)
  const [activity, setActivity] = useState<ActivityEntry[]>(initialActivity)
  const [share, setShare] = useState<ShareState>(defaultShareState)
  const [preferences, setPreferences] = useState<PreferenceState>(defaultPreferences)
  const [deviceName, setDeviceName] = useState(DEFAULT_DEVICE_NAME)
  const [commandOpen, setCommandOpen] = useState(false)
  const [addFolderOpen, setAddFolderOpen] = useState(false)
  const [pendingRemoval, setPendingRemoval] = useState<FolderItem | null>(null)
  const [updateStatus, setUpdateStatus] = useState('Revisado hoy a las 13:42 · estás al día')
  const [updateChecking, setUpdateChecking] = useState(false)

  const logSeq = useRef(100)
  const folderSeq = useRef(10)
  const updateTimer = useRef<number | null>(null)
  const commandOpener = useRef<HTMLElement | null>(null)
  const addFolderOpener = useRef<HTMLElement | null>(null)
  const removeFolderOpener = useRef<HTMLElement | null>(null)

  const totals = useMemo(() => libraryTotals(folders, share), [folders, share])
  const watching = initialWatching
  const players = initialPlayers
  const resume = initialResume
  const displayName = deviceName.trim().length > 0 ? deviceName.trim() : 'VibeDLNA'

  useEffect(() => {
    applyTheme(theme)
    persistTheme(theme)
  }, [theme])

  useEffect(() => {
    document.title = `${PAGE_LABELS[page]} · VibeDLNA`
    window.scrollTo(0, 0)
  }, [page])

  useEffect(() => {
    const handleShortcut = (event: KeyboardEvent) => {
      if (!event.altKey || event.ctrlKey || event.metaKey || commandOpen) {
        return
      }

      const match = /^Digit([1-5])$/.exec(event.code)
      if (!match) {
        return
      }

      event.preventDefault()
      setPage(PAGE_ORDER[Number(match[1]) - 1])
    }

    window.addEventListener('keydown', handleShortcut)
    return () => window.removeEventListener('keydown', handleShortcut)
  }, [commandOpen])

  useEffect(() => {
    const rememberOpener = () => {
      commandOpener.current =
        document.activeElement instanceof HTMLElement ? document.activeElement : null
    }

    const handleKeyDown = (event: KeyboardEvent) => {
      if ((event.ctrlKey || event.metaKey) && !event.altKey && event.key.toLowerCase() === 'k') {
        event.preventDefault()
        if (commandOpen) {
          setCommandOpen(false)
        } else {
          rememberOpener()
          setCommandOpen(true)
        }
      }
    }

    window.addEventListener('keydown', handleKeyDown)
    return () => window.removeEventListener('keydown', handleKeyDown)
  }, [commandOpen])

  const openCommand = useCallback(() => {
    commandOpener.current =
      document.activeElement instanceof HTMLElement ? document.activeElement : null
    setCommandOpen(true)
  }, [])

  const restoreCommandFocus = useCallback(() => {
    window.requestAnimationFrame(() => {
      if (document.querySelector('[role="dialog"], [role="alertdialog"]')) {
        return
      }

      const opener = commandOpener.current
      if (
        opener &&
        opener !== document.body &&
        opener.isConnected &&
        opener.offsetParent !== null
      ) {
        opener.focus()
        return
      }

      const fallback = Array.from(
        document.querySelectorAll<HTMLElement>('button[aria-label^="Buscar o ejecutar"]'),
      ).find((element) => element.offsetParent !== null)
      fallback?.focus()
    })
  }, [])

  const rememberDialogOpener = useCallback((target: { current: HTMLElement | null }) => {
    const active = document.activeElement
    if (
      active instanceof HTMLElement &&
      active !== document.body &&
      active.offsetParent !== null &&
      !active.closest('[role="dialog"], [role="alertdialog"]')
    ) {
      target.current = active
      return
    }

    const paletteOpener = commandOpener.current
    if (
      paletteOpener &&
      paletteOpener !== document.body &&
      paletteOpener.isConnected &&
      paletteOpener.offsetParent !== null
    ) {
      target.current = paletteOpener
      return
    }

    target.current = null
  }, [])

  const openAddFolder = useCallback(() => {
    rememberDialogOpener(addFolderOpener)
    setAddFolderOpen(true)
  }, [rememberDialogOpener])

  const requestRemoveFolder = useCallback(
    (folder: FolderItem) => {
      rememberDialogOpener(removeFolderOpener)
      setPendingRemoval(folder)
    },
    [rememberDialogOpener],
  )

  const restoreAddFolderFocus = useCallback(() => {
    window.requestAnimationFrame(() => {
      const opener = addFolderOpener.current
      if (opener && opener.isConnected && opener.offsetParent !== null) {
        opener.focus()
        return
      }

      const fallback =
        Array.from(document.querySelectorAll<HTMLElement>('main button')).find(
          (element) => element.offsetParent !== null && element.textContent?.includes('Agregar carpeta'),
        ) ??
        Array.from(
          document.querySelectorAll<HTMLElement>('button[aria-label^="Buscar o ejecutar"]'),
        ).find((element) => element.offsetParent !== null)
      fallback?.focus()
    })
  }, [])

  const restoreRemoveFocus = useCallback(() => {
    window.setTimeout(() => {
      const opener = removeFolderOpener.current
      if (opener && opener.isConnected && opener.offsetParent !== null) {
        opener.focus()
        return
      }

      const undo = Array.from(
        document.querySelectorAll<HTMLElement>('[data-sonner-toast] button'),
      ).find((element) => element.textContent?.trim() === 'Deshacer')
      if (undo) {
        undo.focus()
        return
      }

      const fallback =
        Array.from(document.querySelectorAll<HTMLElement>('main button')).find(
          (element) => element.offsetParent !== null && element.textContent?.includes('Agregar carpeta'),
        ) ??
        Array.from(
          document.querySelectorAll<HTMLElement>('button[aria-label^="Buscar o ejecutar"]'),
        ).find((element) => element.offsetParent !== null)
      fallback?.focus()
    }, 90)
  }, [])

  useEffect(
    () => () => {
      if (updateTimer.current !== null) {
        window.clearTimeout(updateTimer.current)
      }
    },
    [],
  )

  const addLog = useCallback((kind: ActivityKind, message: string) => {
    const entry: ActivityEntry = {
      id: `log-${logSeq.current++}`,
      time: nowTime(),
      kind,
      message,
    }
    setActivity((previous) => [entry, ...previous])
  }, [])

  const toggleTheme = useCallback(() => {
    setTheme((current) => (current === 'dark' ? 'light' : 'dark'))
  }, [])

  const toggleServer = useCallback(() => {
    if (!running && folders.length === 0) {
      toast.warning('Agrega una carpeta antes de iniciar el servidor.', {
        description: 'La TV necesita al menos una carpeta compartida.',
      })
      return
    }

    const next = !running
    setRunning(next)
    if (next) {
      addLog('sys', `Servidor iniciado en ${SERVER_ADDRESS}`)
      toast.success('Servidor iniciado', {
        description: 'Las TVs de la casa ya pueden ver la biblioteca.',
      })
    } else {
      addLog('sys', 'Servidor detenido.')
      toast('Servidor detenido', {
        description: 'Las TVs dejan de ver el servidor en unos segundos.',
      })
    }
  }, [addLog, folders.length, running])

  const copyAddress = useCallback(async () => {
    const copied = await copyToClipboard(SERVER_ADDRESS)
    if (copied) {
      toast.success('Dirección copiada', { description: SERVER_ADDRESS })
    } else {
      toast.error('No se pudo copiar la dirección', {
        description: 'El navegador bloqueó el portapapeles.',
      })
    }
  }, [])

  const handleRescan = useCallback(() => {
    if (!running) {
      toast.warning('Inicia el servidor para reescanear.', {
        description: 'Las carpetas se publican cuando el servidor está encendido.',
      })
      return
    }

    const folderLabel = folders.length === 1 ? '1 carpeta' : `${folders.length} carpetas`
    addLog('sys', `Biblioteca reescaneada: ${folderLabel}.`)
    toast.success('Reescaneando biblioteca', {
      description: 'Los cambios aparecerán en la TV en unos segundos.',
    })
  }, [addLog, folders.length, running])

  const handleShareChange = useCallback(
    (key: keyof ShareState, value: boolean) => {
      if (key !== 'watch' && !value) {
        const anotherTypeEnabled = (['videos', 'audio', 'images'] as const).some(
          (mediaKey) => mediaKey !== key && share[mediaKey],
        )
        if (!anotherTypeEnabled) {
          toast.warning('Deja al menos un tipo de archivo activo.', {
            description: 'La TV necesita al menos un tipo de medio para compartir.',
          })
          return
        }
      }

      setShare((previous) => ({ ...previous, [key]: value }))
    },
    [share],
  )

  const handlePreferenceChange = useCallback((key: keyof PreferenceState, value: boolean) => {
    setPreferences((previous) => ({ ...previous, [key]: value }))
  }, [])

  const handleAddFolder = useCallback(
    (rawPath: string): string | null => {
      const path = rawPath.trim()
      if (folders.some((folder) => folder.path.toLowerCase() === path.toLowerCase())) {
        return 'Esa carpeta ya se comparte.'
      }

      const folder: FolderItem = {
        id: `folder-${folderSeq.current++}`,
        path,
        videos: 0,
        audio: 0,
        images: 0,
        size: '—',
        status: 'ready',
        missingThumbnails: 0,
      }

      setFolders((previous) => [...previous, folder])
      addLog('sys', `Carpeta agregada: ${path}`)
      toast.success('Carpeta agregada', { description: path })
      return null
    },
    [addLog, folders],
  )

  const confirmRemoveFolder = useCallback(() => {
    if (!pendingRemoval) {
      return
    }

    const removed = pendingRemoval
    const removedIndex = folders.findIndex((folder) => folder.id === removed.id)
    if (removedIndex === -1) {
      setPendingRemoval(null)
      return
    }

    const nextFolders = folders.filter((folder) => folder.id !== removed.id)
    const stoppedAutomatically = nextFolders.length === 0 && running
    setFolders(nextFolders)
    setPendingRemoval(null)
    addLog('sys', `Carpeta quitada: ${removed.path}`)

    if (stoppedAutomatically) {
      setRunning(false)
      addLog('sys', 'Servidor detenido: no quedan carpetas compartidas.')
    }

    toast.success('Carpeta quitada', {
      description: removed.path,
      duration: 6500,
      action: {
        label: 'Deshacer',
        onClick: () => {
          setFolders((previous) => {
            if (previous.some((folder) => folder.id === removed.id)) {
              return previous
            }
            const restored = [...previous]
            restored.splice(Math.min(removedIndex, restored.length), 0, removed)
            return restored
          })
          addLog('sys', `Carpeta restaurada: ${removed.path}`)
          if (stoppedAutomatically) {
            setRunning(true)
            addLog('sys', 'Servidor reiniciado al restaurar la última carpeta.')
            toast.success('Carpeta restaurada', {
              description: `${removed.path} · el servidor vuelve a compartir.`,
            })
          } else {
            toast.success('Carpeta restaurada', { description: removed.path })
          }
          window.setTimeout(() => {
            const restoredRow = Array.from(document.querySelectorAll<HTMLElement>('main li')).find(
              (item) => item.textContent?.includes(removed.path),
            )
            const trigger = restoredRow?.querySelector<HTMLElement>('button')
            if (trigger && trigger.offsetParent !== null) {
              trigger.focus()
            }
          }, 120)
        },
      },
    })
  }, [addLog, folders, pendingRemoval, running])

  const checkUpdates = useCallback(() => {
    if (updateChecking) {
      return
    }

    setUpdateChecking(true)
    setUpdateStatus('Comprobando actualizaciones en GitHub…')
    if (updateTimer.current !== null) {
      window.clearTimeout(updateTimer.current)
    }

    updateTimer.current = window.setTimeout(() => {
      const time = nowTime()
      setUpdateChecking(false)
      setUpdateStatus(`Revisado hoy a las ${time} · estás al día`)
      addLog('sys', 'Actualizaciones comprobadas: estás al día.')
      toast.success('Estás al día', {
        description: `VibeDLNA ${APP_VERSION} es la última versión disponible.`,
      })
      updateTimer.current = null
    }, 900)
  }, [addLog, updateChecking])

  const commands: CommandAction[] = useMemo(
    () => [
      {
        id: 'nav-inicio',
        group: 'Ir',
        label: 'Inicio',
        keywords: 'inicio hogar principal resumen estado',
        icon: LayoutDashboard,
        onSelect: () => setPage('inicio'),
      },
      {
        id: 'nav-carpetas',
        group: 'Ir',
        label: 'Carpetas',
        keywords: 'carpetas biblioteca archivos compartir',
        icon: Folder,
        onSelect: () => setPage('carpetas'),
      },
      {
        id: 'nav-reproductores',
        group: 'Ir',
        label: 'Reproductores',
        keywords: 'reproductores television tv equipos clientes',
        icon: Tv,
        onSelect: () => setPage('reproductores'),
      },
      {
        id: 'nav-actividad',
        group: 'Ir',
        label: 'Actividad',
        keywords: 'actividad registro historial eventos movimientos',
        icon: ScrollText,
        onSelect: () => setPage('actividad'),
      },
      {
        id: 'nav-opciones',
        group: 'Ir',
        label: 'Opciones',
        keywords: 'opciones ajustes configuracion preferencias',
        icon: Settings2,
        onSelect: () => setPage('opciones'),
      },
      {
        id: 'server-toggle',
        group: 'Servidor',
        label: running ? 'Detener servidor' : 'Iniciar servidor',
        keywords: running
          ? 'servidor detener apagar parar'
          : 'servidor iniciar encender prender compartir',
        icon: running ? Square : Power,
        onSelect: toggleServer,
      },
      {
        id: 'server-copy',
        group: 'Servidor',
        label: 'Copiar dirección',
        keywords: 'copiar direccion url enlace servidor',
        icon: Copy,
        onSelect: () => {
          void copyAddress()
        },
      },
      {
        id: 'server-rescan',
        group: 'Servidor',
        label: 'Reescanear biblioteca',
        keywords: 'reescanear escanear actualizar biblioteca archivos',
        icon: RefreshCw,
        onSelect: handleRescan,
      },
      {
        id: 'folders-add',
        group: 'Servidor',
        label: 'Agregar carpeta',
        keywords: 'agregar anadir carpeta compartir biblioteca',
        icon: FolderPlus,
        onSelect: openAddFolder,
      },
      {
        id: 'theme-toggle',
        group: 'Sistema',
        label: theme === 'dark' ? 'Cambiar a tema claro' : 'Cambiar a tema oscuro',
        keywords:
          theme === 'dark'
            ? 'tema claro apariencia color cambiar aclarar'
            : 'tema oscuro apariencia color cambiar oscurecer',
        icon: theme === 'dark' ? Sun : Moon,
        onSelect: toggleTheme,
      },
      {
        id: 'updates-check',
        group: 'Sistema',
        label: 'Buscar actualizaciones',
        keywords: 'buscar actualizaciones actualizar version github',
        icon: ArrowDownToLine,
        onSelect: () => {
          setPage('opciones')
          checkUpdates()
        },
      },
    ],
    [checkUpdates, copyAddress, handleRescan, openAddFolder, running, theme, toggleServer, toggleTheme],
  )

  return (
    <TooltipProvider delayDuration={250}>
      <div className="flex min-h-dvh flex-col bg-background text-foreground">
        <Masthead
          page={page}
          running={running}
          folderCount={folders.length}
          playerCount={players.length}
          deviceName={displayName}
          theme={theme}
          onNavigate={setPage}
          onOpenCommand={openCommand}
          onToggleTheme={toggleTheme}
        />

        <main className="flex-1">
          {page === 'inicio' ? (
            <OverviewPage
              running={running}
              deviceName={displayName}
              folders={folders}
              totals={totals}
              watching={watching}
              activity={activity}
              onToggleServer={toggleServer}
              onCopyAddress={() => {
                void copyAddress()
              }}
              onRescan={handleRescan}
              onNavigate={setPage}
            />
          ) : (
            <div className="mx-auto w-full max-w-[1320px] px-4 pb-12 pt-8 sm:px-7 sm:pb-14 sm:pt-10">
              {page === 'carpetas' && (
                <FoldersPage
                  folders={folders}
                  share={share}
                  onShareChange={handleShareChange}
                  onAddFolder={openAddFolder}
                  onRequestRemove={requestRemoveFolder}
                />
              )}
              {page === 'reproductores' && (
                <PlayersPage players={players} resume={resume} watching={watching} running={running} />
              )}
              {page === 'actividad' && <ActivityPage activity={activity} />}
              {page === 'opciones' && (
                <SettingsPage
                  deviceName={deviceName}
                  preferences={preferences}
                  updateStatus={updateStatus}
                  updateChecking={updateChecking}
                  onDeviceNameChange={setDeviceName}
                  onPreferenceChange={handlePreferenceChange}
                  onCheckUpdates={checkUpdates}
                />
              )}
            </div>
          )}
        </main>

        <ConsoleFooter />

        <CommandMenu
          open={commandOpen}
          onOpenChange={setCommandOpen}
          commands={commands}
          onRestoreFocus={restoreCommandFocus}
        />
        <AddFolderDialog
          open={addFolderOpen}
          onOpenChange={setAddFolderOpen}
          onAdd={handleAddFolder}
          onRestoreFocus={restoreAddFolderFocus}
        />
        <RemoveFolderDialog
          folder={pendingRemoval}
          onOpenChange={(open) => {
            if (!open) {
              setPendingRemoval(null)
            }
          }}
          onConfirm={confirmRemoveFolder}
          onRestoreFocus={restoreRemoveFocus}
        />
        <Toaster theme={theme} position="bottom-right" richColors={false} />
      </div>
    </TooltipProvider>
  )
}

export default App

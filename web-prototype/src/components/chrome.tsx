import { useEffect, useRef, useState } from 'react'
import type { LucideIcon } from 'lucide-react'
import {
  Activity,
  Folder,
  LayoutDashboard,
  LockKeyhole,
  Moon,
  Search,
  Settings2,
  Sun,
  Tv,
} from 'lucide-react'

import { BrandMark } from '@/components/brand'
import { Kbd } from '@/components/ui/kbd'
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip'
import { cn } from '@/lib/utils'
import { APP_VERSION } from '@/lib/dlna'
import type { PageId, Theme } from '@/lib/dlna'

interface NavItem {
  id: PageId
  label: string
  icon: LucideIcon
}

const NAV_ITEMS: NavItem[] = [
  { id: 'inicio', label: 'Inicio', icon: LayoutDashboard },
  { id: 'carpetas', label: 'Carpetas', icon: Folder },
  { id: 'reproductores', label: 'Reproductores', icon: Tv },
  { id: 'actividad', label: 'Actividad', icon: Activity },
  { id: 'opciones', label: 'Opciones', icon: Settings2 },
]

function NavTabs({
  page,
  counts,
  onNavigate,
  compact = false,
}: {
  page: PageId
  counts: Partial<Record<PageId, number>>
  onNavigate: (page: PageId) => void
  compact?: boolean
}) {
  const navRef = useRef<HTMLElement>(null)
  const activeRef = useRef<HTMLButtonElement>(null)
  const [overflowRight, setOverflowRight] = useState(false)

  useEffect(() => {
    if (!compact) {
      return
    }

    const nav = navRef.current
    const active = activeRef.current
    if (!nav || !active) {
      return
    }

    const navRect = nav.getBoundingClientRect()
    const activeRect = active.getBoundingClientRect()
    if (activeRect.left < navRect.left || activeRect.right > navRect.right) {
      nav.scrollLeft += activeRect.left - navRect.left - 8
    }
  }, [compact, page])

  useEffect(() => {
    if (!compact) {
      return
    }

    const nav = navRef.current
    if (!nav) {
      return
    }

    const updateOverflow = () => {
      setOverflowRight(nav.scrollLeft + nav.clientWidth < nav.scrollWidth - 12)
    }

    updateOverflow()
    nav.addEventListener('scroll', updateOverflow, { passive: true })
    window.addEventListener('resize', updateOverflow)
    return () => {
      nav.removeEventListener('scroll', updateOverflow)
      window.removeEventListener('resize', updateOverflow)
    }
  }, [compact, page])

  const buttons = NAV_ITEMS.map((item, index) => {
    const active = item.id === page
    const count = counts[item.id]
    const Icon = item.icon
    return (
      <button
        key={item.id}
        ref={active ? activeRef : undefined}
        type="button"
        aria-current={active ? 'page' : undefined}
        aria-keyshortcuts={`Alt+${index + 1}`}
        title={`${item.label} · Alt+${index + 1}`}
        onClick={() => onNavigate(item.id)}
        className={cn(
          'inline-flex shrink-0 items-center gap-2 whitespace-nowrap rounded-[4px] text-[11px] font-bold uppercase leading-none tracking-[0.06em] transition-colors duration-150',
          compact ? 'h-11 px-2.5' : 'h-9 px-3',
          active
            ? 'bg-brand text-brand-foreground'
            : 'text-muted-foreground hover:bg-muted hover:text-foreground',
        )}
      >
        {compact ? null : (
          <Icon className="size-3.5 shrink-0" strokeWidth={1.9} aria-hidden="true" />
        )}
        <span>{item.label}</span>
        {count !== undefined ? (
          <span
            className={cn(
              'font-mono text-[11px] font-medium tabular-nums',
              active ? 'text-brand-foreground' : 'text-muted-foreground',
            )}
          >
            {count}
          </span>
        ) : null}
      </button>
    )
  })

  if (compact) {
    return (
      <div className="relative">
        <nav
          ref={navRef}
          aria-label="Secciones"
          className="no-scrollbar flex w-full items-center gap-1 overflow-x-auto"
        >
          {buttons}
        </nav>
        {overflowRight ? (
          <span
            aria-hidden="true"
            className="pointer-events-none absolute inset-y-0 right-0 w-9 bg-linear-to-l from-card via-card/85 to-transparent"
          />
        ) : null}
      </div>
    )
  }

  return (
    <nav
      aria-label="Secciones"
      className="mx-auto hidden h-11 items-center gap-1 min-[1280px]:flex"
    >
      {buttons}
    </nav>
  )
}

interface MastheadProps {
  page: PageId
  running: boolean
  folderCount: number
  playerCount: number
  deviceName: string
  theme: Theme
  onNavigate: (page: PageId) => void
  onOpenCommand: () => void
  onToggleTheme: () => void
}

export function Masthead({
  page,
  running,
  folderCount,
  playerCount,
  deviceName,
  theme,
  onNavigate,
  onOpenCommand,
  onToggleTheme,
}: MastheadProps) {
  const counts: Partial<Record<PageId, number>> = {
    carpetas: folderCount,
    reproductores: playerCount,
  }
  const nextThemeLabel = theme === 'dark' ? 'Cambiar a tema claro' : 'Cambiar a tema oscuro'

  return (
    <header className="z-40 border-b border-border bg-card min-[1280px]:sticky min-[1280px]:top-0">
      <div className="mx-auto w-full max-w-[1320px] px-4 sm:px-7">
        <div className="flex h-16 items-center gap-3 min-[1280px]:h-[72px] min-[1280px]:gap-5">
          <button
            type="button"
            onClick={() => onNavigate('inicio')}
            aria-label="VibeDLNA, ir a Inicio"
            className="flex min-w-0 flex-1 items-center gap-2.5 rounded-[6px] text-left min-[1280px]:flex-none"
          >
            <BrandMark className="size-9 shrink-0 text-foreground" />
            <span className="min-w-0">
              <span className="flex items-center gap-2">
                <span className="text-[19px] font-extrabold leading-none tracking-[-0.022em] text-foreground">
                  VibeDLNA
                </span>
                <span className="hidden rounded-[3px] border border-border px-1.5 py-0.5 font-mono text-[11px] font-medium leading-none text-muted-foreground min-[360px]:inline-block">
                  {APP_VERSION}
                </span>
              </span>
              <span className="mt-1.5 block max-w-[170px] truncate font-mono text-[11px] leading-none tracking-[0.01em] text-muted-foreground">
                {deviceName}
              </span>
            </span>
          </button>

          <NavTabs page={page} counts={counts} onNavigate={onNavigate} />

          <div className="ml-auto flex shrink-0 items-center gap-1.5 sm:gap-2">
            <span
              role="status"
              aria-label={running ? 'Servidor al aire' : 'Servidor en espera'}
              className={cn(
                'inline-flex h-9 items-center gap-2 rounded-[4px] border px-2.5',
                running
                  ? 'border-link/35 bg-link-soft text-link'
                  : 'border-border bg-background text-muted-foreground',
              )}
            >
              <span
                className={cn(
                  'size-1.5 shrink-0 rounded-full',
                  running ? 'tally-live bg-link' : 'bg-muted-foreground/50',
                )}
                aria-hidden="true"
              />
              <span className="micro hidden leading-none sm:inline">
                {running ? 'Al aire' : 'En espera'}
              </span>
            </span>

            <button
              type="button"
              onClick={onOpenCommand}
              aria-label="Buscar o ejecutar. Atajo Ctrl K"
              className="inline-flex h-9 items-center gap-2 rounded-[4px] border border-border bg-background px-2.5 text-[12px] text-muted-foreground transition-colors duration-150 hover:border-muted-foreground/60 hover:text-foreground"
            >
              <Search className="size-4 shrink-0" aria-hidden="true" />
              <span className="hidden md:inline">Buscar o ejecutar…</span>
              <Kbd className="hidden sm:inline-flex">Ctrl K</Kbd>
            </button>

            <Tooltip>
              <TooltipTrigger asChild>
                <button
                  type="button"
                  onClick={onToggleTheme}
                  aria-label={nextThemeLabel}
                  className="inline-flex size-9 shrink-0 items-center justify-center rounded-[4px] border border-transparent text-muted-foreground transition-colors duration-150 hover:border-border hover:bg-background hover:text-foreground"
                >
                  {theme === 'dark' ? (
                    <Sun className="size-4" aria-hidden="true" />
                  ) : (
                    <Moon className="size-4" aria-hidden="true" />
                  )}
                </button>
              </TooltipTrigger>
              <TooltipContent side="bottom">{nextThemeLabel}</TooltipContent>
            </Tooltip>
          </div>
        </div>

        <div className="border-t border-border py-2 min-[1280px]:hidden">
          <NavTabs page={page} counts={counts} onNavigate={onNavigate} compact />
        </div>
      </div>
    </header>
  )
}

export function ConsoleFooter() {
  return (
    <footer className="border-t border-border bg-card">
      <div className="mx-auto flex w-full max-w-[1320px] flex-col gap-2 px-4 py-5 text-[12px] text-muted-foreground sm:flex-row sm:items-center sm:justify-between sm:gap-6 sm:px-7">
        <div className="flex flex-wrap items-center gap-x-3 gap-y-2">
          <span className="inline-flex items-center gap-2 text-foreground">
            <LockKeyhole className="size-3.5 shrink-0 text-link" aria-hidden="true" />
            Todo se queda en tu red local.
          </span>
          <span className="hidden h-3 w-px bg-border sm:block" aria-hidden="true" />
          <span className="font-mono text-[11px]">
            Prototipo · datos de ejemplo
          </span>
        </div>
        <span className="font-mono text-[11px]">
          VibeDLNA {APP_VERSION} · sin conexión al servidor real
        </span>
      </div>
    </footer>
  )
}

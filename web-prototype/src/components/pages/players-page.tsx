import { Film, PowerOff, Tv, Tv2 } from 'lucide-react'

import { Badge } from '@/components/ui/badge'
import { EmptyState, PageHeader, Panel, PanelRail } from '@/components/ui-bits'
import { cn } from '@/lib/utils'
import type { PlayerView, ResumeEntry, WatchingEntry } from '@/lib/dlna'

interface PlayersPageProps {
  players: PlayerView[]
  resume: ResumeEntry[]
  watching: WatchingEntry[]
  running: boolean
}

export function PlayersPage({ players, resume, watching, running }: PlayersPageProps) {
  const activePlayerIds = new Set(running ? watching.map((item) => item.playerId) : [])
  const current = running ? watching[0] : undefined

  return (
    <>
      <PageHeader
        title="Reproductores"
        description="Los equipos que han pedido algo a este servidor y lo que dejaron a medias. Se reconocen por su identidad, no por el nombre."
      />

      <Panel className="mb-5" aria-labelledby="now-playing-heading">
        <PanelRail
          id="now-playing-heading"
          title="Ahora en pantalla"
          meta={running ? (current ? '1 sesión activa' : 'sin sesiones') : 'servidor en espera'}
        />
        {current ? (
          <div className="flex flex-col gap-5 p-5 sm:p-6 lg:flex-row lg:items-end lg:gap-10">
            <div className="min-w-0 lg:w-[42%]">
              <div className="flex flex-wrap items-center gap-x-3 gap-y-2">
                <h2 className="text-[28px] font-bold leading-tight tracking-[-0.02em] text-foreground sm:text-[32px]">
                  {current.title}
                </h2>
                <Badge tone="brand">
                  <span aria-hidden="true" className="tally-live size-1.5 rounded-full bg-brand-text" />
                  En reproducción
                </Badge>
              </div>
              <p className="mt-2 text-[12.5px] text-muted-foreground">{current.player}</p>
            </div>
            <div className="min-w-0 flex-1">
              <div className="flex items-end justify-between gap-4">
                <span className="font-mono text-[11px] tabular-nums text-muted-foreground">
                  {current.position}
                </span>
                <span className="font-mono text-[28px] font-semibold leading-none tabular-nums text-foreground">
                  {current.percent}
                  <span className="ml-0.5 text-[13px] text-muted-foreground">%</span>
                </span>
              </div>
              <div className="relative mt-3 h-2.5 border border-border bg-background">
                <div
                  className="h-full w-full origin-left bg-brand transition-transform duration-700 ease-out"
                  style={{ transform: `scaleX(${current.percent / 100})` }}
                />
                <div
                  aria-hidden="true"
                  className="pointer-events-none absolute inset-0 grid grid-cols-10"
                >
                  {Array.from({ length: 10 }, (_, index) => (
                    <span key={index} className="border-r border-background/60 last:border-r-0" />
                  ))}
                </div>
              </div>
              <p className="mt-2.5 text-[12px] text-muted-foreground">
                El avance lo guarda el reproductor para retomarlo más tarde.
              </p>
            </div>
          </div>
        ) : (
          <EmptyState
            icon={running ? <Tv2 className="size-[18px]" /> : <PowerOff className="size-[18px]" />}
            title={running ? 'Ahora mismo no hay nada en pantalla.' : 'El servidor está en espera.'}
            description={
              running
                ? 'Cuando una TV reproduzca algo, aparecerá aquí con su avance.'
                : 'Enciende el servidor para ver qué está reproduciendo la TV.'
            }
            className="py-9"
          />
        )}
      </Panel>

      <div className="grid gap-5 lg:grid-cols-12">
        <Panel className="lg:col-span-6" aria-labelledby="seen-players-heading">
          <PanelRail
            id="seen-players-heading"
            title="Equipos vistos"
            meta={`${players.length} ${players.length === 1 ? 'equipo' : 'equipos'} · ${
              running ? 'servidor al aire' : 'servidor en espera'
            }`}
          />
          {players.length > 0 ? (
            <ul className="divide-y divide-border">
              {players.map((player) => {
                const isWatching = activePlayerIds.has(player.id)
                return (
                  <li key={player.id} className="flex items-center gap-3.5 px-4 py-4 sm:px-5">
                    <span
                      className={cn(
                        'grid size-9 shrink-0 place-items-center rounded-[4px] border',
                        isWatching
                          ? 'border-brand/40 bg-brand-soft text-brand-text'
                          : 'border-border bg-background text-muted-foreground',
                      )}
                    >
                      <Tv className="size-[17px]" aria-hidden="true" />
                    </span>
                    <div className="min-w-0 flex-1">
                      <p className="truncate text-[13.5px] font-semibold leading-5 text-foreground">
                        {player.name}
                      </p>
                      <p className="mt-1 truncate font-mono text-[11px] leading-4 text-muted-foreground">
                        {player.meta}
                      </p>
                    </div>
                    {isWatching ? (
                      <Badge tone="brand" className="shrink-0">
                        <span
                          aria-hidden="true"
                          className="tally-live size-1.5 rounded-full bg-brand-text"
                        />
                        Viendo
                      </Badge>
                    ) : (
                      <span className="shrink-0 font-mono text-[11px] text-muted-foreground">
                        {player.lastSeen}
                      </span>
                    )}
                  </li>
                )
              })}
            </ul>
          ) : (
            <EmptyState
              icon={<Tv className="size-[18px]" />}
              title="Ningún reproductor ha pedido nada todavía."
              description="Cuando una TV o un reproductor abra el servidor, aparecerá aquí."
              className="py-12 sm:py-14"
            />
          )}
        </Panel>

        <Panel className="lg:col-span-6" aria-labelledby="resume-heading">
          <PanelRail id="resume-heading" title="Seguir viendo" meta="lo guarda cada reproductor" />
          {resume.length > 0 ? (
            <ul className="divide-y divide-border">
              {resume.map((entry) => (
                <li key={`${entry.id}-${entry.player}`} className="px-4 py-4 sm:px-5">
                  <div className="flex items-start gap-3.5">
                    <span className="mt-0.5 grid size-9 shrink-0 place-items-center rounded-[4px] border border-border bg-background text-muted-foreground">
                      <Film className="size-[17px]" aria-hidden="true" />
                    </span>
                    <div className="min-w-0 flex-1">
                      <div className="flex items-start justify-between gap-4">
                        <div className="min-w-0">
                          <p className="truncate text-[13.5px] font-semibold leading-5 text-foreground">
                            {entry.title}
                          </p>
                          <p
                            className="mt-1 break-words text-[12px] leading-relaxed text-muted-foreground"
                            title={`${entry.path} · en ${entry.player}`}
                          >
                            {entry.path} · en {entry.player}
                          </p>
                        </div>
                        <span className="shrink-0 font-mono text-[18px] font-semibold leading-none tabular-nums text-foreground">
                          {entry.percent}
                          <span className="ml-0.5 text-[11px] text-muted-foreground">%</span>
                        </span>
                      </div>
                      <div className="mt-3.5 h-1.5 bg-muted">
                        <div
                          className="h-full w-full origin-left bg-brand transition-transform duration-700 ease-out"
                          style={{ transform: `scaleX(${entry.percent / 100})` }}
                        />
                      </div>
                    </div>
                  </div>
                </li>
              ))}
            </ul>
          ) : (
            <EmptyState
              icon={<Film className="size-[18px]" />}
              title="Nadie ha dejado nada a medio ver."
              description="Los avances que guardan los reproductores aparecerán aquí."
              className="py-12 sm:py-14"
            />
          )}
        </Panel>
      </div>
    </>
  )
}

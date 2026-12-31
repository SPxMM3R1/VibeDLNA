import type { ReactNode } from 'react'
import NumberFlow from '@number-flow/react'
import {
  ArrowUpRight,
  Copy,
  Monitor,
  Power,
  PowerOff,
  RotateCw,
  ScrollText,
  Tv,
  Tv2,
} from 'lucide-react'

import { BrandMark } from '@/components/brand'
import { BorderBeam } from '@/components/ui/border-beam'
import { Button } from '@/components/ui/button'
import { EmptyState, LogRows, Panel, PanelRail } from '@/components/ui-bits'
import { cn } from '@/lib/utils'
import { SERVER_ADDRESS, SERVER_HOST } from '@/lib/dlna'
import type {
  ActivityEntry,
  FolderItem,
  LibraryTotals,
  PageId,
  WatchingEntry,
} from '@/lib/dlna'

interface OverviewPageProps {
  running: boolean
  deviceName: string
  folders: FolderItem[]
  totals: LibraryTotals
  watching: WatchingEntry[]
  activity: ActivityEntry[]
  onToggleServer: () => void
  onCopyAddress: () => void
  onRescan: () => void
  onNavigate: (page: PageId) => void
}

function SignalCable({ live, orientation }: { live: boolean; orientation: 'h' | 'v' }) {
  if (orientation === 'h') {
    return (
      <span
        aria-hidden="true"
        className={cn(
          'relative hidden h-[2px] min-w-8 flex-1 overflow-hidden min-[1160px]:block',
          live ? 'bg-well-brand' : 'bg-transparent',
        )}
      >
        {!live && (
          <span className="absolute inset-x-0 top-1/2 block -translate-y-1/2 border-t border-dashed border-well-line" />
        )}
        {live && (
          <>
            <span className="signal-runner-x absolute top-0 h-full w-[18%] bg-well-foreground/85" />
            <span className="signal-runner-x absolute top-0 h-full w-[18%] bg-well-foreground/55 [animation-delay:-1.25s]" />
          </>
        )}
      </span>
    )
  }

  return (
    <span
      aria-hidden="true"
      className={cn(
        'relative mx-auto block h-7 w-[2px] overflow-hidden min-[1160px]:hidden',
        live ? 'bg-well-brand' : 'bg-transparent',
      )}
    >
      {!live && (
        <span className="absolute inset-y-0 left-1/2 block -translate-x-1/2 border-l border-dashed border-well-line" />
      )}
      {live && (
        <>
          <span className="signal-runner-y absolute left-0 h-[18%] w-full bg-well-foreground/85" />
          <span className="signal-runner-y absolute left-0 h-[18%] w-full bg-well-foreground/55 [animation-delay:-1.25s]" />
        </>
      )}
    </span>
  )
}

function Readout({
  label,
  value,
  active,
  suffix,
  children,
}: {
  label: string
  value: number
  active: boolean
  suffix?: string
  children?: ReactNode
}) {
  return (
    <div className="flex h-full flex-col gap-1.5 bg-well-2 px-4 py-4 sm:px-5">
      <span className="micro text-well-muted">{label}</span>
      <div className="relative flex h-10 items-baseline gap-1.5" aria-hidden={!active}>
        <NumberFlow
          value={active ? value : 0}
          locales="es-ES"
          format={{ useGrouping: true }}
          className={cn(
            'font-mono text-[34px] font-semibold leading-none tracking-[-0.035em] text-well-foreground tabular-nums transition-opacity duration-200',
            !active && 'opacity-0',
          )}
        />
        {suffix ? (
          <span
            className={cn(
              'font-mono text-[13px] leading-none text-well-muted transition-opacity duration-200',
              !active && 'opacity-0',
            )}
          >
            {suffix}
          </span>
        ) : null}
        {!active ? (
          <span
            aria-hidden="true"
            className="absolute inset-0 flex items-center font-mono text-[30px] font-medium leading-none text-well-muted/45"
          >
            —
          </span>
        ) : null}
      </div>
      {!active ? <span className="sr-only">Sin datos mientras el servidor está en espera.</span> : null}
      {children}
    </div>
  )
}

export function OverviewPage({
  running,
  deviceName,
  folders,
  totals,
  watching,
  activity,
  onToggleServer,
  onCopyAddress,
  onRescan,
  onNavigate,
}: OverviewPageProps) {
  const current = watching[0]
  const outputName = current?.player ?? 'TV de la casa'
  const folderLabel = folders.length === 1 ? '1 carpeta' : `${folders.length} carpetas`
  const folderPaths = folders.length > 0 ? folders.map((folder) => folder.path).join(' · ') : 'Sin carpetas'
  const thumbnailSegments = Array.from({ length: 10 }, (_, index) => {
    const threshold = totals.thumbnailsTotal > 0 ? (totals.thumbnailsReady / totals.thumbnailsTotal) * 10 : 0
    return index < Math.round(threshold)
  })

  return (
    <>
      <section
        aria-labelledby="hero-title"
        className={cn(
          'border-b border-well-line transition-colors duration-300',
          running ? 'bg-brand text-brand-foreground' : 'bg-well text-well-foreground',
        )}
      >
        <div className="mx-auto flex w-full max-w-[1320px] flex-col gap-8 px-4 py-8 sm:px-7 sm:py-10 lg:flex-row lg:items-stretch lg:justify-between lg:gap-12 lg:py-11">
          <div className="flex min-w-0 flex-1 flex-col justify-between gap-5">
            <h1
              id="hero-title"
              className={cn(
                'text-[32px] font-extrabold uppercase leading-[0.88] tracking-[-0.025em] min-[360px]:text-[38px] sm:text-[58px] lg:text-[70px] xl:text-[78px]',
                running ? 'text-brand-foreground' : 'text-well-foreground',
              )}
            >
              <span className="block">{running ? 'Compartiendo' : 'Servidor'}</span>
              <span className="block">{running ? 'en la red.' : 'en espera.'}</span>
            </h1>
            <p
              className={cn(
                'max-w-[58ch] text-[13.5px] leading-relaxed sm:text-[14.5px]',
                running ? 'text-brand-foreground' : 'text-well-muted',
              )}
            >
              {running
                ? `«${deviceName}» ya se anuncia en tu red local. Abre la TV y elige el servidor para ver la biblioteca.`
                : 'La TV no ve la biblioteca mientras el servidor esté en espera. Tus carpetas compartidas siguen configuradas.'}
            </p>
          </div>

          <button
            type="button"
            onClick={onToggleServer}
            aria-pressed={running}
            aria-label={running ? 'Detener servidor' : 'Iniciar servidor'}
            className={cn(
              'group flex min-h-[160px] w-full shrink-0 flex-col justify-between gap-5 rounded-[6px] border p-5 text-left transition-[background-color,border-color,transform,box-shadow] duration-200 active:translate-y-px sm:min-h-[176px] sm:p-6 lg:w-[264px] lg:self-stretch',
              running
                ? 'focus-ink border-white/15 bg-[#15130f] text-[#f6f1e6] shadow-[inset_0_1px_0_rgb(255_255_255/0.10)] hover:bg-[#1d1a15]'
                : 'focus-paper border-transparent bg-brand text-brand-foreground shadow-[inset_0_1px_0_rgb(255_255_255/0.25)] hover:brightness-95',
            )}
          >
            <span className="flex w-full items-center justify-between gap-3">
              <span
                className={cn(
                  'micro',
                  running ? 'text-[#f6f1e6]/70' : 'text-brand-foreground',
                )}
              >
                {running ? 'En emisión' : 'En espera'}
              </span>
              <span
                aria-hidden="true"
                className={cn(
                  'size-2 rounded-full',
                  running ? 'tally-live bg-well-link' : 'bg-brand-foreground/35',
                )}
              />
            </span>
            <span className="flex items-center gap-3">
              <Power className="size-8 shrink-0" strokeWidth={2.1} aria-hidden="true" />
              <span className="text-[24px] font-extrabold uppercase leading-none tracking-[0.005em]">
                {running ? 'Detener' : 'Encender'}
              </span>
            </span>
            <span
              className={cn(
                'text-[12px] leading-snug',
                running ? 'text-[#f6f1e6]/70' : 'text-brand-foreground',
              )}
            >
              {running
                ? 'La TV dejará de ver la biblioteca.'
                : 'La TV volverá a ver la biblioteca.'}
            </span>
          </button>
        </div>
      </section>

      <section
        aria-label="Recorrido de la señal y resumen de la biblioteca"
        className="border-b border-border bg-well text-well-foreground"
      >
        <div className="mx-auto w-full max-w-[1320px] px-4 py-5 sm:px-7 sm:py-6">
          <div className="flex flex-wrap items-center justify-between gap-x-5 gap-y-3">
            <div className="flex flex-wrap items-center gap-x-3 gap-y-2">
              <h2 className="micro text-well-muted">Recorrido de la señal</h2>
              <span
                aria-live="polite"
                className={cn(
                  'inline-flex items-center gap-2 rounded-[3px] border px-2 py-1 text-[11px] font-bold uppercase leading-none tracking-[0.08em]',
                  running
                    ? 'border-well-link/35 bg-well-link/10 text-well-link'
                    : 'border-well-line bg-well-2 text-well-muted',
                )}
              >
                <span
                  aria-hidden="true"
                  className={cn(
                    'size-1.5 rounded-full',
                    running ? 'tally-live bg-well-link' : 'bg-well-muted/45',
                  )}
                />
                {running ? 'Enlace activo' : 'Enlace cortado'}
              </span>
            </div>

            <div className="flex w-full min-w-0 flex-wrap items-center gap-2 sm:w-auto sm:flex-1 sm:justify-end">
              <code
                title={SERVER_ADDRESS}
                className="min-w-0 basis-full truncate rounded-[4px] border border-well-line bg-well-2 px-2.5 py-2 font-mono text-[11px] leading-none text-well-foreground sm:max-w-[360px] sm:flex-1 sm:basis-auto"
              >
                {SERVER_ADDRESS}
              </code>
              <Button variant="well" size="sm" onClick={onCopyAddress} className="h-10 sm:h-9">
                <Copy className="size-3.5" aria-hidden="true" />
                Copiar
              </Button>
              <Button variant="well" size="sm" onClick={onRescan} disabled={!running} className="h-10 sm:h-9">
                <RotateCw className="size-3.5" aria-hidden="true" />
                Reescanear
              </Button>
            </div>
          </div>

          <div className="mt-4 flex flex-col gap-4 border-t border-well-line py-5 sm:py-6 min-[1160px]:flex-row min-[1160px]:items-center min-[1160px]:gap-3">
              <div className="flex min-w-0 items-center gap-3 min-[1160px]:w-[31%] min-[1160px]:max-w-[290px] min-[1160px]:shrink-0">
                <span className="grid size-10 shrink-0 place-items-center rounded-[4px] border border-well-line bg-well-2 text-well-muted">
                  <Monitor className="size-[18px]" aria-hidden="true" />
                </span>
                <span className="min-w-0">
                  <span className="micro block text-well-muted">Entrada · este PC</span>
                  <span className="mt-1 block truncate text-[14px] font-semibold text-well-foreground">
                    {folderLabel}
                  </span>
                  <span className="mt-0.5 block truncate font-mono text-[12px] text-well-muted">
                    {folderPaths}
                  </span>
                </span>
              </div>

              <SignalCable live={running} orientation="h" />
              <SignalCable live={running} orientation="v" />

              <div
                className={cn(
                  'relative w-full overflow-hidden rounded-[6px] border bg-well-2 p-3.5 min-[1160px]:mx-1 min-[1160px]:w-[31%] min-[1160px]:max-w-[320px] min-[1160px]:shrink-0',
                  running ? 'border-well-brand/75' : 'border-well-line',
                )}
              >
                {running ? (
                  <BorderBeam
                    size={120}
                    duration={8}
                    colorFrom="var(--well-brand)"
                    colorTo="var(--well-warning)"
                    borderWidth={1.5}
                  />
                ) : null}
                <div className="relative flex items-center gap-3">
                  <BrandMark
                    className={cn(
                      'size-10 shrink-0',
                      running ? 'text-well-foreground' : 'text-well-muted',
                    )}
                  />
                  <span className="min-w-0">
                    <span className="micro block text-well-muted">Servidor</span>
                    <span className="mt-1 block truncate text-[14px] font-semibold text-well-foreground">
                      {deviceName}
                    </span>
                    <span className="mt-0.5 block truncate font-mono text-[12px] text-well-muted">
                      {SERVER_HOST} · DLNA
                    </span>
                  </span>
                </div>
              </div>

              <SignalCable live={running} orientation="h" />
              <SignalCable live={running} orientation="v" />

              <div className="flex min-w-0 items-center gap-3 min-[1160px]:w-[31%] min-[1160px]:max-w-[290px] min-[1160px]:shrink-0">
                <span
                  className={cn(
                    'grid size-10 shrink-0 place-items-center rounded-[4px] border bg-well-2',
                    running
                      ? 'border-well-brand/50 text-well-brand'
                      : 'border-well-line text-well-muted',
                  )}
                >
                  <Tv className="size-[18px]" aria-hidden="true" />
                </span>
                <span className="min-w-0">
                  <span className="micro block text-well-muted">Salida · reproductor</span>
                  <span className="mt-1 block truncate text-[14px] font-semibold text-well-foreground">
                    {outputName}
                  </span>
                  <span
                    className={cn(
                      'mt-0.5 block truncate font-mono text-[12px]',
                      running && current ? 'text-well-link' : 'text-well-muted',
                    )}
                  >
                    {running
                      ? current
                        ? `${current.title} · ${current.percent} %`
                        : 'Sin reproducción ahora'
                      : 'Sin enlace'}
                  </span>
                </span>
              </div>
          </div>

          <div className="grid grid-cols-2 gap-px border-y border-well-line bg-well-line md:grid-cols-4">
              <Readout label="Videos" value={totals.videos} active={running} />
              <Readout label="Canciones" value={totals.audio} active={running} />
              <Readout label="Imágenes" value={totals.images} active={running} />
              <Readout
                label="Miniaturas listas"
                value={totals.thumbnailsReady}
                suffix={`/ ${totals.thumbnailsTotal}`}
                active={running}
              >
                <div
                  className="mt-auto flex gap-1 pt-1"
                  aria-hidden="true"
                  title={`${totals.thumbnailsReady} de ${totals.thumbnailsTotal} miniaturas listas`}
                >
                  {thumbnailSegments.map((filled, index) => (
                    <span
                      key={index}
                      className={cn(
                        'h-1.5 flex-1 rounded-[1px]',
                        filled && running ? 'bg-well-link' : 'bg-well-line',
                      )}
                    />
                  ))}
                </div>
              </Readout>
          </div>
        </div>
      </section>

      <div className="mx-auto w-full max-w-[1320px] px-4 pb-10 pt-7 sm:px-7 sm:pb-12 sm:pt-8">
        <div className="grid gap-5 lg:grid-cols-12">
          <Panel
            className="lg:col-span-5"
            aria-labelledby="watching-heading"
          >
            <PanelRail
              id="watching-heading"
              title="Ahora en pantalla"
              meta={running ? (current ? '1 sesión activa' : 'sin sesiones') : 'en espera'}
              action={
                <button
                  type="button"
                  onClick={() => onNavigate('reproductores')}
                  className="inline-flex items-center gap-1.5 text-[11px] font-bold uppercase tracking-[0.05em] text-brand-text transition-colors hover:text-foreground"
                >
                  Ver reproductores
                  <ArrowUpRight className="size-3.5" aria-hidden="true" />
                </button>
              }
            />
            {running && current ? (
              <div className="p-5 sm:p-6">
                <div className="flex items-start justify-between gap-4">
                  <div className="min-w-0">
                <h3 className="text-[24px] font-bold leading-tight tracking-[-0.02em] text-foreground sm:text-[28px]">
                  {current.title}
                </h3>
                    <p className="mt-1.5 text-[12.5px] text-muted-foreground">{current.player}</p>
                  </div>
                  <div className="shrink-0 text-right">
                    <p className="font-mono text-[26px] font-semibold leading-none tabular-nums text-foreground">
                      {current.percent}
                      <span className="ml-0.5 text-[13px] text-muted-foreground">%</span>
                    </p>
                    <p className="micro mt-1.5 text-muted-foreground">visto</p>
                  </div>
                </div>

                <div className="mt-6">
                  <div className="relative h-2.5 border border-border bg-background">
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
                  <div className="mt-2.5 font-mono text-[11px] tabular-nums text-muted-foreground">
                    <span>{current.position}</span>
                  </div>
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
                className="py-10 sm:py-12"
              />
            )}
          </Panel>

          <Panel className="lg:col-span-7" aria-labelledby="latest-heading">
            <PanelRail
              id="latest-heading"
              title="Últimos movimientos"
              meta={`${activity.length} ${activity.length === 1 ? 'línea' : 'líneas'} en esta sesión`}
              action={
                <button
                  type="button"
                  onClick={() => onNavigate('actividad')}
                  className="inline-flex items-center gap-1.5 text-[11px] font-bold uppercase tracking-[0.05em] text-brand-text transition-colors hover:text-foreground"
                >
                  Ver registro
                  <ArrowUpRight className="size-3.5" aria-hidden="true" />
                </button>
              }
            />
            {activity.length > 0 ? (
              <LogRows entries={activity.slice(0, 4)} compact />
            ) : (
              <EmptyState
                icon={<ScrollText className="size-[18px]" />}
                title="Todavía no hay movimientos."
                description="La actividad de esta sesión aparecerá aquí."
              />
            )}
          </Panel>
        </div>
      </div>
    </>
  )
}

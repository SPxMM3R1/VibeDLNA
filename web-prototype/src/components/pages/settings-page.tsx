import { ExternalLink, LoaderCircle, Monitor, RotateCw, Tv } from 'lucide-react'

import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { Switch } from '@/components/ui/switch'
import { PageHeader, Panel, PanelRail } from '@/components/ui-bits'
import { APP_VERSION, SERVER_HOST } from '@/lib/dlna'
import type { PreferenceState } from '@/lib/dlna'

const PROTOTYPE_LIBRARIES = [
  { label: 'shadcn/ui', href: 'https://ui.shadcn.com' },
  { label: 'Radix', href: 'https://www.radix-ui.com' },
  { label: 'Sonner', href: 'https://sonner.emilkowal.ski' },
  { label: 'cmdk', href: 'https://cmdk.paco.me' },
  { label: 'NumberFlow', href: 'https://number-flow.barvian.me' },
  { label: 'Magic UI', href: 'https://magicui.design' },
]

type ToggleKey = Exclude<keyof PreferenceState, 'autoStart'>

const WINDOWS_ROWS: { key: ToggleKey; label: string; note?: string }[] = [
  {
    key: 'startWithWindows',
    label: 'Abrir con Windows',
    note: 'Abre minimizada en la bandeja.',
  },
  {
    key: 'minimizeToTray',
    label: 'Cerrar la ventana la deja en la bandeja',
  },
  {
    key: 'keepAwake',
    label: 'Evitar que el PC se suspenda mientras alguien ve algo',
    note: 'Solo mientras alguien está viendo algo; el resto del tiempo manda tu plan de energía.',
  },
]

interface SettingsPageProps {
  deviceName: string
  preferences: PreferenceState
  updateStatus: string
  updateChecking: boolean
  onDeviceNameChange: (value: string) => void
  onPreferenceChange: (key: keyof PreferenceState, value: boolean) => void
  onCheckUpdates: () => void
}

export function SettingsPage({
  deviceName,
  preferences,
  updateStatus,
  updateChecking,
  onDeviceNameChange,
  onPreferenceChange,
  onCheckUpdates,
}: SettingsPageProps) {
  const displayName = deviceName.trim().length > 0 ? deviceName.trim() : 'VibeDLNA'

  return (
    <>
      <PageHeader
        title="Opciones"
        description="El nombre con el que te ve la TV, lo que hace VibeDLNA en Windows y la versión instalada. Se guardan solas al cambiarlas."
      />

      <div className="grid gap-5 xl:grid-cols-12">
        <div className="flex min-w-0 flex-col gap-5 xl:col-span-7">
          <Panel aria-labelledby="identity-heading">
            <PanelRail id="identity-heading" title="Identidad" meta="nombre y dirección" />
            <div className="divide-y divide-border">
              <div className="px-4 py-4 sm:px-5 sm:py-5">
                <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between sm:gap-6">
                  <div className="min-w-0">
                    <Label htmlFor="device-name" className="text-[12.5px] font-semibold">
                      Nombre en la TV
                    </Label>
                    <p className="mt-1.5 text-[12px] leading-relaxed text-muted-foreground">
                      Cambiarlo no hace perder el avance: la TV reconoce el servidor por su
                      identidad.
                    </p>
                  </div>
                  <Input
                    id="device-name"
                    value={deviceName}
                    maxLength={48}
                    onChange={(event) => onDeviceNameChange(event.target.value)}
                    aria-label="Nombre en la TV"
                    className="h-10 w-full bg-background font-mono text-[12.5px] sm:w-[250px]"
                  />
                </div>

                <div className="mt-4 flex items-center justify-between gap-4 rounded-[6px] border border-well-line bg-well px-4 py-3 text-well-foreground">
                  <div className="min-w-0">
                    <span className="micro block text-well-muted">Así te verá la TV</span>
                    <p className="mt-1.5 truncate text-[19px] font-bold leading-tight tracking-[-0.01em]">
                      {displayName}
                    </p>
                  </div>
                  <Tv className="size-5 shrink-0 text-well-muted" aria-hidden="true" />
                </div>
              </div>

              <div className="flex flex-col gap-2 px-4 py-4 sm:flex-row sm:items-center sm:justify-between sm:gap-6 sm:px-5">
                <div className="min-w-0">
                  <p className="text-[12.5px] font-semibold text-foreground">Dirección</p>
                  <p className="mt-1.5 text-[12px] text-muted-foreground">
                    Puerto fijo 8210 · red local
                  </p>
                </div>
                <code className="w-fit rounded-[4px] border border-border bg-background px-2.5 py-1.5 font-mono text-[11px] text-foreground">
                  {SERVER_HOST}
                </code>
              </div>

              <div className="flex items-start justify-between gap-6 px-4 py-4 sm:items-center sm:px-5">
                <div className="min-w-0">
                  <Label
                    htmlFor="pref-autoStart"
                    className="cursor-pointer text-[12.5px] font-semibold leading-snug text-foreground"
                  >
                    Compartir al abrir la app
                  </Label>
                </div>
                <Switch
                  id="pref-autoStart"
                  aria-label="Compartir al abrir la app"
                  checked={preferences.autoStart}
                  onCheckedChange={(checked) => onPreferenceChange('autoStart', checked)}
                  className="shrink-0"
                />
              </div>
            </div>
          </Panel>

          <Panel aria-labelledby="windows-heading">
            <PanelRail
              id="windows-heading"
              title="En Windows"
              meta="se aplica en la app de escritorio"
            />
            <div className="divide-y divide-border">
              {WINDOWS_ROWS.map((row) => (
                <div
                  key={row.key}
                  className="flex items-start justify-between gap-6 px-4 py-4 sm:items-center sm:px-5"
                >
                  <div className="min-w-0">
                    <Label
                      htmlFor={`pref-${row.key}`}
                      className="cursor-pointer text-[12.5px] font-semibold leading-snug text-foreground"
                    >
                      {row.label}
                    </Label>
                    {row.note ? (
                      <p className="mt-1.5 text-[12px] leading-relaxed text-muted-foreground">
                        {row.note}
                      </p>
                    ) : null}
                  </div>
                  <Switch
                    id={`pref-${row.key}`}
                    aria-label={row.label}
                    checked={preferences[row.key]}
                    onCheckedChange={(checked) => onPreferenceChange(row.key, checked)}
                    className="shrink-0"
                  />
                </div>
              ))}
            </div>
          </Panel>
        </div>

        <div className="flex min-w-0 flex-col gap-5 xl:col-span-5">
          <Panel aria-labelledby="updates-heading">
            <PanelRail id="updates-heading" title="Actualizaciones" meta="GitHub" />
            <div className="p-4 sm:p-5">
              <div className="flex flex-wrap items-start justify-between gap-4">
                <div className="min-w-0">
                  <span className="micro block text-muted-foreground">
                    Versión instalada
                  </span>
                  <p className="mt-2 text-[24px] font-bold leading-none tracking-[-0.02em] text-foreground">
                    VibeDLNA {APP_VERSION}
                  </p>
                </div>
                <Badge tone={updateChecking ? 'neutral' : 'success'}>
                  {updateChecking ? 'Revisando' : 'Al día'}
                </Badge>
              </div>
              <p
                id="update-status"
                className="mt-4 min-h-5 text-[12px] leading-relaxed text-muted-foreground"
              >
                {updateStatus}
              </p>
              <div className="mt-4 flex items-center gap-2 border-t border-border pt-4">
                <Button
                  variant="secondary"
                  size="sm"
                  onClick={onCheckUpdates}
                  disabled={updateChecking}
                >
                  {updateChecking ? (
                    <LoaderCircle className="size-3.5 animate-spin" aria-hidden="true" />
                  ) : (
                    <RotateCw className="size-3.5" aria-hidden="true" />
                  )}
                  {updateChecking ? 'Revisando…' : 'Buscar ahora'}
                </Button>
                <span className="text-[12px] text-muted-foreground">
                  Comprobación simulada en este prototipo.
                </span>
              </div>
            </div>
          </Panel>

          <Panel aria-labelledby="prototype-heading">
            <PanelRail id="prototype-heading" title="Acerca de este prototipo" />
            <div className="p-4 sm:p-5">
              <div className="flex items-start gap-3">
                <span className="mt-0.5 grid size-8 shrink-0 place-items-center rounded-[4px] border border-border bg-background text-muted-foreground">
                  <Monitor className="size-4" aria-hidden="true" />
                </span>
                <p className="text-[12px] leading-relaxed text-muted-foreground">
                  Interfaz de ejemplo: los datos viven en memoria y no hay conexión con el
                  servidor WinForms ni con la red DLNA. Este rediseño no forma parte del
                  ejecutable de escritorio.
                </p>
              </div>

              <div className="mt-5 border-t border-border pt-4">
                <span className="micro block text-muted-foreground">Base técnica</span>
                <div className="mt-2.5 flex flex-wrap gap-1.5">
                  {PROTOTYPE_LIBRARIES.map((library) => (
                    <a
                      key={library.label}
                      href={library.href}
                      target="_blank"
                      rel="noreferrer"
                      className="inline-flex h-7 items-center gap-1.5 rounded-[3px] border border-border bg-background px-2 text-[11px] font-medium text-muted-foreground transition-colors duration-150 hover:border-muted-foreground/60 hover:text-foreground"
                    >
                      {library.label}
                      <ExternalLink className="size-2.5" aria-hidden="true" />
                      <span className="sr-only"> (se abre en otra pestaña)</span>
                    </a>
                  ))}
                </div>
              </div>
            </div>
          </Panel>
        </div>
      </div>
    </>
  )
}

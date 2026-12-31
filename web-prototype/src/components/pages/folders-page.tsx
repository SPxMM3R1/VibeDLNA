import type { LucideIcon } from 'lucide-react'
import {
  Check,
  Film,
  Folder,
  Images,
  Info,
  LoaderCircle,
  Music2,
  Plus,
  RefreshCw,
  Trash2,
} from 'lucide-react'

import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Label } from '@/components/ui/label'
import { Switch } from '@/components/ui/switch'
import { EmptyState, PageHeader, Panel, PanelRail } from '@/components/ui-bits'
import { folderSummary, folderTotal } from '@/lib/dlna'
import type { FolderItem, ShareState } from '@/lib/dlna'

type ShareKey = keyof ShareState

const SHARE_ROWS: { key: ShareKey; label: string; note: string; icon: LucideIcon }[] = [
  {
    key: 'videos',
    label: 'Video',
    note: 'mkv, mp4, m4v, avi, ts, webm. Se comparte el archivo original, sin convertir.',
    icon: Film,
  },
  {
    key: 'audio',
    label: 'Música',
    note: 'mp3, flac, m4a, ogg, wav.',
    icon: Music2,
  },
  {
    key: 'images',
    label: 'Imágenes',
    note: 'jpg, png, webp.',
    icon: Images,
  },
  {
    key: 'watch',
    label: 'Detectar cambios automáticamente',
    note: 'Un archivo nuevo aparece en la TV sin reescanear.',
    icon: RefreshCw,
  },
]

const PUBLICATION_ROWS = [
  { label: 'Puerto HTTP', value: '8210 · fijo con respaldo' },
  { label: 'Descubrimiento', value: 'SSDP · red local' },
  { label: 'Transcodificación', value: 'Desactivada' },
  { label: 'Miniaturas', value: 'Caché SHA-256' },
]

interface FoldersPageProps {
  folders: FolderItem[]
  share: ShareState
  onShareChange: (key: ShareKey, value: boolean) => void
  onAddFolder: () => void
  onRequestRemove: (folder: FolderItem) => void
}

export function FoldersPage({
  folders,
  share,
  onShareChange,
  onAddFolder,
  onRequestRemove,
}: FoldersPageProps) {
  return (
    <>
      <PageHeader
        title="Carpetas"
        description="Cada carpeta aparece como una entrada en la TV. Agregar o quitar una no cambia las demás ni su avance."
        action={
          <Button onClick={onAddFolder} size="lg">
            <Plus className="size-4" aria-hidden="true" />
            Agregar carpeta
          </Button>
        }
      />

      <div className="grid gap-5 xl:grid-cols-12">
          <Panel
            className="order-1 xl:col-span-8 xl:row-start-1"
            aria-labelledby="shared-heading"
          >
            <PanelRail
              id="shared-heading"
              title="Fuentes compartidas"
              meta={
                folders.length === 1
                  ? '1 carpeta compartida'
                  : `${folders.length} carpetas compartidas`
              }
            />
            {folders.length > 0 ? (
              <ul className="divide-y divide-border">
                {folders.map((folder) => {
                  const total = folderTotal(folder)
                  return (
                    <li
                      key={folder.id}
                      className="grid grid-cols-[36px_minmax(0,1fr)] items-start gap-x-3 gap-y-3 px-4 py-4 transition-colors duration-150 hover:bg-muted/45 sm:grid-cols-[36px_minmax(0,1fr)_auto] sm:items-center sm:gap-x-4 sm:px-5"
                    >
                      <span className="grid size-9 place-items-center rounded-[4px] border border-border bg-background text-muted-foreground">
                        <Folder className="size-[17px]" aria-hidden="true" />
                      </span>

                      <div className="min-w-0">
                        <div className="flex flex-wrap items-center gap-x-2.5 gap-y-1.5">
                          <p
                            className="truncate font-mono text-[13px] font-medium leading-5 text-foreground"
                            title={folder.path}
                          >
                            {folder.path}
                          </p>
                          {folder.status === 'scanning' ? (
                            <Badge tone="warning">
                              <LoaderCircle className="animate-spin" aria-hidden="true" />
                              Escaneando
                            </Badge>
                          ) : total > 0 ? (
                            <Badge tone="success">
                              <Check aria-hidden="true" />
                              Lista
                            </Badge>
                          ) : (
                            <Badge tone="neutral">Vacía</Badge>
                          )}
                        </div>
                        <p className="mt-1.5 text-[12px] leading-relaxed text-muted-foreground">
                          {folderSummary(folder)}
                        </p>
                      </div>

                      <div className="col-start-2 sm:col-start-auto sm:justify-self-end">
                        <Button
                          variant="ghost"
                          size="sm"
                          onClick={() => onRequestRemove(folder)}
                          aria-label={`Quitar ${folder.path}`}
                          className="hover:bg-destructive/10 hover:text-destructive"
                        >
                          <Trash2 className="size-3.5" aria-hidden="true" />
                          Quitar
                        </Button>
                      </div>
                    </li>
                  )
                })}
              </ul>
            ) : (
              <EmptyState
                icon={<Folder className="size-[18px]" />}
                title="No hay carpetas compartidas."
                description="Agrega una carpeta para que la TV tenga algo que mostrar."
                action={
                  <Button onClick={onAddFolder} size="sm">
                    <Plus className="size-3.5" aria-hidden="true" />
                    Agregar carpeta
                  </Button>
                }
                className="py-12 sm:py-14"
              />
            )}
          </Panel>

          <Panel
            className="order-2 xl:col-span-4 xl:row-span-2 xl:row-start-1 xl:self-start"
            aria-labelledby="share-settings-heading"
          >
            <PanelRail
              id="share-settings-heading"
              title="Qué se comparte"
              meta="al iniciar o reescanear"
            />
            <div className="divide-y divide-border">
              {SHARE_ROWS.map((row) => {
                const Icon = row.icon
                return (
                  <div
                    key={row.key}
                    className="flex items-start justify-between gap-4 px-4 py-4 sm:px-5"
                  >
                    <div className="flex min-w-0 items-start gap-3">
                      <span className="mt-0.5 grid size-8 shrink-0 place-items-center rounded-[4px] border border-border bg-background text-muted-foreground">
                        <Icon className="size-4" aria-hidden="true" />
                      </span>
                      <div className="min-w-0">
                        <Label
                          htmlFor={`share-${row.key}`}
                          className="cursor-pointer text-[12.5px] font-semibold leading-snug text-foreground"
                        >
                          {row.label}
                        </Label>
                        <p className="mt-1.5 text-[12px] leading-relaxed text-muted-foreground">
                          {row.note}
                        </p>
                      </div>
                    </div>
                    <Switch
                      id={`share-${row.key}`}
                      aria-label={row.label}
                      checked={share[row.key]}
                      onCheckedChange={(checked) => onShareChange(row.key, checked)}
                      className="mt-0.5 shrink-0"
                    />
                  </div>
                )
              })}
            </div>
          </Panel>

          <Panel
            className="order-3 xl:col-span-8 xl:row-start-2"
            aria-labelledby="publication-heading"
          >
            <PanelRail id="publication-heading" title="Publicación" />
            <div className="px-4 py-4 sm:px-5">
              <dl>
                {PUBLICATION_ROWS.map((row, index) => (
                  <div
                    key={row.label}
                    className={
                      index > 0
                        ? 'flex items-baseline justify-between gap-4 border-t border-border/80 py-3'
                        : 'flex items-baseline justify-between gap-4 pb-3'
                    }
                  >
                    <dt className="text-[12px] text-muted-foreground">{row.label}</dt>
                    <dd className="text-right font-mono text-[11px] text-foreground">
                      {row.value}
                    </dd>
                  </div>
                ))}
              </dl>
              <div className="mt-1 flex gap-2.5 border-t border-border pt-4">
                <Info className="mt-0.5 size-3.5 shrink-0 text-brand-text" aria-hidden="true" />
                <p className="text-[12px] leading-relaxed text-muted-foreground">
                  La TV reproduce el archivo original. El contenedor y el códec tienen que ser
                  compatibles con el reproductor.
                </p>
              </div>
            </div>
          </Panel>
      </div>
    </>
  )
}

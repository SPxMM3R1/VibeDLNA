import { useMemo, useState } from 'react'
import { ScrollText, Search } from 'lucide-react'

import { Input } from '@/components/ui/input'
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs'
import { EmptyState, LogRows, PageHeader, Panel, PanelRail } from '@/components/ui-bits'
import { ACTIVITY_FILTERS, LOG_PATH, normalizeText } from '@/lib/dlna'
import type { ActivityEntry, ActivityFilter } from '@/lib/dlna'

interface ActivityPageProps {
  activity: ActivityEntry[]
}

export function ActivityPage({ activity }: ActivityPageProps) {
  const [filter, setFilter] = useState<ActivityFilter>('all')
  const [query, setQuery] = useState('')

  const normalizedQuery = normalizeText(query)
  const filtered = useMemo(
    () =>
      activity.filter((entry) => {
        if (filter !== 'all' && entry.kind !== filter) {
          return false
        }
        if (normalizedQuery.length === 0) {
          return true
        }
        return normalizeText(entry.message).includes(normalizedQuery)
      }),
    [activity, filter, normalizedQuery],
  )

  return (
    <>
      <PageHeader
        title="Actividad"
        description={
          <>
            Registro de esta sesión. El completo queda en{' '}
            <span className="break-all font-mono text-[12px] text-foreground">{LOG_PATH}</span>.
          </>
        }
      />

      <Tabs
        value={filter}
        onValueChange={(value) => setFilter(value as ActivityFilter)}
        className="gap-4"
      >
        <div className="flex flex-col gap-3 lg:flex-row lg:items-center lg:justify-between">
          <TabsList aria-label="Filtrar actividad">
            {ACTIVITY_FILTERS.map((option) => (
              <TabsTrigger key={option.value} value={option.value}>
                {option.label}
              </TabsTrigger>
            ))}
          </TabsList>

          <div className="relative w-full lg:w-[300px]">
            <Search
              className="pointer-events-none absolute left-3 top-1/2 size-4 -translate-y-1/2 text-muted-foreground"
              aria-hidden="true"
            />
            <Input
              type="search"
              value={query}
              onChange={(event) => setQuery(event.target.value)}
              placeholder="Buscar en el registro"
              aria-label="Buscar en el registro"
              className="h-10 rounded-[4px] bg-card pl-9 pr-3 text-[12.5px]"
            />
          </div>
        </div>

        {ACTIVITY_FILTERS.map((option) => (
          <TabsContent key={option.value} value={option.value} className="mt-0">
            <Panel
              className="min-h-[240px] sm:min-h-[420px]"
              aria-labelledby={`log-heading-${option.value}`}
            >
              <PanelRail
                id={`log-heading-${option.value}`}
                title="Registro de sesión"
                meta={`${filtered.length} de ${activity.length} ${
                  activity.length === 1 ? 'línea' : 'líneas'
                }`}
              />
              {filtered.length > 0 ? (
                <LogRows entries={filtered} />
              ) : (
                <EmptyState
                  icon={<ScrollText className="size-[18px]" />}
                  title={
                    normalizedQuery.length > 0
                      ? `Sin resultados para «${query.trim()}»`
                      : `Sin actividad en «${option.label}»`
                  }
                  description={
                    normalizedQuery.length > 0
                      ? 'Prueba con otro término o cambia el filtro.'
                      : 'Las acciones de esta categoría aparecerán aquí durante la sesión.'
                  }
                  className="py-14"
                />
              )}
            </Panel>
          </TabsContent>
        ))}
      </Tabs>
    </>
  )
}

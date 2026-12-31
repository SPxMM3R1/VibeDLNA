import { useState } from 'react'
import { Command as CommandPrimitive } from 'cmdk'
import { ArrowDown, ArrowUp, CornerDownLeft, Search, SearchX } from 'lucide-react'
import type { LucideIcon } from 'lucide-react'

import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog'
import { Kbd } from '@/components/ui/kbd'
import { normalizeText } from '@/lib/dlna'

export type CommandGroupName = 'Ir' | 'Servidor' | 'Sistema'

export interface CommandAction {
  id: string
  group: CommandGroupName
  label: string
  keywords: string
  icon: LucideIcon
  onSelect: () => void
}

const GROUP_ORDER: CommandGroupName[] = ['Ir', 'Servidor', 'Sistema']

function filterCommand(value: string, search: string, keywords?: string[]): number {
  const query = normalizeText(search)
  if (query.length === 0) {
    return 1
  }

  const title = normalizeText(value)
  const titleWords = title.split(/\s+/).filter(Boolean)
  const keywordWords = (keywords ?? []).flatMap((keyword) =>
    normalizeText(keyword).split(/\s+/).filter(Boolean),
  )

  let score = 1
  for (const token of query.split(/\s+/).filter(Boolean)) {
    let tokenScore = 0
    if (title === token) {
      tokenScore = 1
    } else if (title.startsWith(token)) {
      tokenScore = 0.9
    } else if (titleWords.some((word) => word.startsWith(token))) {
      tokenScore = 0.8
    } else if (keywordWords.some((word) => word.startsWith(token))) {
      tokenScore = 0.6
    } else if (token.length >= 4 && title.includes(token)) {
      tokenScore = 0.45
    } else {
      return 0
    }

    score = Math.min(score, tokenScore)
  }

  return score
}

interface CommandMenuProps {
  open: boolean
  onOpenChange: (open: boolean) => void
  commands: CommandAction[]
  onRestoreFocus: () => void
}

export function CommandMenu({ open, onOpenChange, commands, onRestoreFocus }: CommandMenuProps) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent
        showCloseButton={false}
        onCloseAutoFocus={(event) => {
          event.preventDefault()
          onRestoreFocus()
        }}
        className="top-[12vh] translate-y-0 gap-0 overflow-hidden rounded-[10px] border-border bg-popover p-0 shadow-[0_30px_80px_rgb(0_0_0/0.5)] sm:max-w-[660px]"
      >
        <DialogHeader className="sr-only">
          <DialogTitle>Menú de comandos</DialogTitle>
          <DialogDescription>
            Busca una sección o una acción de VibeDLNA. Usa las flechas para moverte y Enter
            para ejecutar.
          </DialogDescription>
        </DialogHeader>

        <CommandPaletteBody commands={commands} onOpenChange={onOpenChange} />
      </DialogContent>
    </Dialog>
  )
}

function CommandPaletteBody({
  commands,
  onOpenChange,
}: {
  commands: CommandAction[]
  onOpenChange: (open: boolean) => void
}) {
  const [query, setQuery] = useState('')

  const grouped = GROUP_ORDER.map((group) => ({
    group,
    items: commands.filter((command) => command.group === group),
  })).filter((entry) => entry.items.length > 0)
  const visibleCount = commands.filter(
    (command) => filterCommand(command.label, query, command.keywords.split(' ')) > 0,
  ).length
  const countLabel =
    query.trim().length > 0
      ? `${visibleCount} de ${commands.length} comandos`
      : `${commands.length} comandos`

  return (
    <CommandPrimitive
      label="Menú de comandos"
      loop
      filter={filterCommand}
      className="flex w-full flex-col overflow-hidden bg-transparent text-popover-foreground"
    >
      <div className="flex items-center gap-3 border-b border-border bg-background/55 px-4 focus-within:bg-background/80">
        <Search className="size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
        <CommandPrimitive.Input
          autoFocus
          value={query}
          onValueChange={setQuery}
          placeholder="Buscar una sección o una acción…"
          className="h-14 min-w-0 flex-1 bg-transparent font-sans text-[15px] text-foreground outline-none placeholder:text-muted-foreground"
        />
        <Kbd className="hidden sm:inline-flex">Esc</Kbd>
      </div>

      <CommandPrimitive.List className="max-h-[min(560px,62vh)] overflow-x-hidden overflow-y-auto scroll-py-1 p-2">
        <CommandPrimitive.Empty className="flex flex-col items-center justify-center gap-2 px-4 py-12 text-center">
          <span className="grid size-11 place-items-center rounded-[6px] border border-border bg-background text-muted-foreground">
            <SearchX className="size-[18px]" aria-hidden="true" />
          </span>
          <span className="text-[13.5px] font-semibold text-foreground">
            {query.trim().length > 0
              ? `Sin resultados para «${query.trim()}»`
              : 'No hay comandos disponibles.'}
          </span>
          <span className="text-[12px] text-muted-foreground">
            Prueba con «carpetas», «servidor» o «tema».
          </span>
        </CommandPrimitive.Empty>

        {grouped.map((entry) => (
          <CommandPrimitive.Group
            key={entry.group}
            heading={entry.group}
            className="p-0 [&+&]:mt-1 [&_[cmdk-group-heading]]:px-2.5 [&_[cmdk-group-heading]]:pb-1.5 [&_[cmdk-group-heading]]:pt-3 [&_[cmdk-group-heading]]:font-sans [&_[cmdk-group-heading]]:text-[11px] [&_[cmdk-group-heading]]:font-bold [&_[cmdk-group-heading]]:uppercase [&_[cmdk-group-heading]]:tracking-[0.11em] [&_[cmdk-group-heading]]:text-muted-foreground"
          >
            {entry.items.map((command) => {
              const Icon = command.icon
              return (
                <CommandPrimitive.Item
                  key={command.id}
                  value={command.label}
                  keywords={command.keywords.split(' ').filter(Boolean)}
                  onSelect={() => {
                    onOpenChange(false)
                    command.onSelect()
                  }}
                  className="group flex cursor-default select-none items-center gap-3 rounded-[4px] px-2.5 py-2.5 text-[13px] text-foreground outline-none transition-colors duration-100 data-[selected=true]:bg-brand data-[selected=true]:text-brand-foreground"
                >
                  <Icon
                    className="size-4 shrink-0 text-muted-foreground transition-colors group-data-[selected=true]:text-brand-foreground"
                    aria-hidden="true"
                  />
                  <span className="min-w-0 flex-1 truncate font-medium">{command.label}</span>
                </CommandPrimitive.Item>
              )
            })}
          </CommandPrimitive.Group>
        ))}
      </CommandPrimitive.List>

      <div className="flex items-center justify-between gap-3 border-t border-border px-4 py-2.5 font-mono text-[11px] uppercase tracking-[0.06em] text-muted-foreground">
        <div className="flex flex-wrap items-center gap-x-3 gap-y-1.5">
          <span className="inline-flex items-center gap-1.5">
            <Kbd className="size-5 p-0">
              <ArrowUp className="size-2.5" aria-hidden="true" />
            </Kbd>
            <Kbd className="size-5 p-0">
              <ArrowDown className="size-2.5" aria-hidden="true" />
            </Kbd>
            navegar
          </span>
          <span className="inline-flex items-center gap-1.5">
            <Kbd className="h-5 px-1.5">
              <CornerDownLeft className="size-2.5" aria-hidden="true" />
            </Kbd>
            ejecutar
          </span>
        </div>
        <span className="hidden shrink-0 text-[11px] sm:inline">{countLabel}</span>
      </div>
    </CommandPrimitive>
  )
}

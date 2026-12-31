import type { ComponentProps, ReactNode } from 'react'

import { Badge, type BadgeTone } from '@/components/ui/badge'
import { cn } from '@/lib/utils'
import { ACTIVITY_KIND_LABELS } from '@/lib/dlna'
import type { ActivityEntry, ActivityKind } from '@/lib/dlna'

export function Panel({ className, ...props }: ComponentProps<'section'>) {
  return (
    <section
      className={cn('min-w-0 rounded-[10px] border border-border bg-card text-card-foreground', className)}
      {...props}
    />
  )
}

export function PanelRail({
  title,
  id,
  meta,
  action,
  className,
}: {
  title: ReactNode
  id?: string
  meta?: ReactNode
  action?: ReactNode
  className?: string
}) {
  return (
    <div
      className={cn(
        'flex min-h-[52px] flex-wrap items-center justify-between gap-x-4 gap-y-2 border-b border-border px-4 py-3 sm:px-5',
        className,
      )}
    >
      <div className="flex min-w-0 flex-wrap items-baseline gap-x-3 gap-y-1">
        <h2 id={id} className="micro text-foreground">
          {title}
        </h2>
        {meta ? <span className="text-[12px] text-muted-foreground">{meta}</span> : null}
      </div>
      {action}
    </div>
  )
}

export function PageHeader({
  title,
  description,
  action,
}: {
  title: string
  description: ReactNode
  action?: ReactNode
}) {
  return (
    <header className="mb-7 flex flex-wrap items-end justify-between gap-x-6 gap-y-5">
      <div className="min-w-0">
        <h1 className="text-[30px] font-extrabold uppercase leading-[0.88] tracking-[-0.025em] text-foreground min-[360px]:text-[36px] sm:text-[46px] lg:text-[58px]">
          {title}
        </h1>
        <p className="mt-4 max-w-[66ch] text-[13.5px] leading-relaxed text-muted-foreground text-pretty">
          {description}
        </p>
      </div>
      {action}
    </header>
  )
}

const KIND_TONE: Record<ActivityKind, BadgeTone> = {
  play: 'brand',
  nav: 'neutral',
  sys: 'success',
  err: 'danger',
}

export function KindBadge({ kind }: { kind: ActivityKind }) {
  return (
    <Badge tone={KIND_TONE[kind]} className="w-fit">
      {ACTIVITY_KIND_LABELS[kind]}
    </Badge>
  )
}

export function LogRows({
  entries,
  compact = false,
}: {
  entries: ActivityEntry[]
  compact?: boolean
}) {
  return (
    <ul className="divide-y divide-border/80">
      {entries.map((entry) => (
        <li
          key={entry.id}
          className={cn(
            'grid grid-cols-[56px_96px_minmax(0,1fr)] items-start gap-x-3 px-4 sm:px-5',
            compact
              ? 'py-2.5'
              : 'py-3.5',
          )}
        >
          <time className="font-mono text-[11px] leading-5 tabular-nums text-muted-foreground">
            {entry.time}
          </time>
          <span className="self-start">
            <KindBadge kind={entry.kind} />
          </span>
          <span
            className={cn(
              'min-w-0 font-mono text-[12px] leading-5 text-foreground/90',
              compact ? 'truncate' : 'whitespace-pre-wrap break-words',
            )}
            title={compact ? entry.message : undefined}
          >
            {entry.message}
          </span>
        </li>
      ))}
    </ul>
  )
}

export function EmptyState({
  icon,
  title,
  description,
  action,
  className,
}: {
  icon?: ReactNode
  title: string
  description?: string
  action?: ReactNode
  className?: string
}) {
  return (
    <div className={cn('flex flex-col items-center justify-center px-5 py-10 text-center', className)}>
      {icon ? (
        <span className="mb-3 grid size-11 place-items-center rounded-[6px] border border-border bg-background text-muted-foreground">
          {icon}
        </span>
      ) : null}
      <p className="text-[13px] font-semibold text-foreground">{title}</p>
      {description ? (
        <p className="mt-1 max-w-[40ch] text-[12px] leading-relaxed text-muted-foreground">
          {description}
        </p>
      ) : null}
      {action ? <div className="mt-4">{action}</div> : null}
    </div>
  )
}

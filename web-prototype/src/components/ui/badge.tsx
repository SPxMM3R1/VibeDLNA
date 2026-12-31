import type { ComponentProps } from "react"

import { cn } from "@/lib/utils"

export type BadgeTone = "neutral" | "brand" | "success" | "warning" | "danger" | "outline"

const TONES: Record<BadgeTone, string> = {
  neutral: "bg-muted text-muted-foreground",
  brand: "bg-brand-soft text-brand-text",
  success: "bg-link-soft text-link",
  warning: "bg-warning-soft text-warning",
  danger: "bg-destructive/12 text-destructive",
  outline: "bg-transparent text-foreground shadow-[inset_0_0_0_1px_var(--border)]",
}

function Badge({
  className,
  tone = "neutral",
  ...props
}: ComponentProps<"span"> & { tone?: BadgeTone }) {
  return (
    <span
      data-slot="badge"
      data-tone={tone}
      className={cn(
        "inline-flex h-6 w-fit shrink-0 items-center justify-center gap-1.5 whitespace-nowrap rounded-[3px] px-2 text-[11px] font-bold uppercase leading-none tracking-[0.07em] [&_svg]:size-3 [&_svg]:shrink-0",
        TONES[tone],
        className,
      )}
      {...props}
    />
  )
}

export { Badge }

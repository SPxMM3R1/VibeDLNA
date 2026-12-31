import { cn } from "@/lib/utils"

export type ButtonVariant = "primary" | "secondary" | "ghost" | "danger" | "well" | "well-ghost"
export type ButtonSize = "sm" | "md" | "lg" | "icon" | "iconSm"

const VARIANTS: Record<ButtonVariant, string> = {
  primary:
    "border-transparent bg-primary text-primary-foreground shadow-[inset_0_1px_0_rgb(255_255_255/0.18)] hover:bg-primary/88",
  secondary:
    "border-border bg-card text-foreground hover:border-muted-foreground/55 hover:bg-muted",
  ghost:
    "border-transparent bg-transparent text-muted-foreground hover:bg-muted hover:text-foreground",
  danger:
    "border-transparent bg-destructive text-destructive-foreground shadow-[inset_0_1px_0_rgb(255_255_255/0.14)] hover:brightness-110",
  well: "border-well-line bg-well-2 text-well-foreground hover:border-well-muted/70 hover:bg-[#1b211d]",
  "well-ghost":
    "border-transparent bg-transparent text-well-muted hover:bg-white/6 hover:text-well-foreground",
}

const SIZES: Record<ButtonSize, string> = {
  sm: "h-8 gap-1.5 px-3 text-[11px]",
  md: "h-9 gap-2 px-3.5 text-[12px]",
  lg: "h-11 gap-2 px-4 text-[12.5px]",
  icon: "size-9 p-0",
  iconSm: "size-8 p-0",
}

export function buttonStyles({
  variant = "primary",
  size = "md",
  className,
}: {
  variant?: ButtonVariant
  size?: ButtonSize
  className?: string
} = {}) {
  return cn(
    "inline-flex shrink-0 select-none items-center justify-center whitespace-nowrap rounded-[4px] border font-sans font-bold uppercase leading-none tracking-[0.05em] transition-[background-color,border-color,color,transform,box-shadow] duration-150 active:translate-y-px disabled:pointer-events-none disabled:opacity-45 disabled:active:translate-y-0",
    "[&_svg]:pointer-events-none [&_svg]:shrink-0",
    VARIANTS[variant],
    SIZES[size],
    className,
  )
}

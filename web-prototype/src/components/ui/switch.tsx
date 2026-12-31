"use client"

import type { ComponentProps } from "react"
import { Switch as SwitchPrimitive } from "radix-ui"

import { cn } from "@/lib/utils"

function Switch({ className, ...props }: ComponentProps<typeof SwitchPrimitive.Root>) {
  return (
    <SwitchPrimitive.Root
      data-slot="switch"
      className={cn(
        "group/switch relative inline-flex h-[28px] w-[50px] shrink-0 cursor-pointer items-center rounded-[4px] border border-input bg-well p-[3px] shadow-[inset_0_2px_5px_rgb(0_0_0/0.5)] transition-colors duration-150 after:absolute after:-inset-x-2 after:-inset-y-2 after:content-[''] hover:border-muted-foreground/70 data-[state=checked]:border-brand data-[state=checked]:bg-brand disabled:cursor-not-allowed disabled:opacity-50",
        className,
      )}
      {...props}
    >
      <SwitchPrimitive.Thumb
        data-slot="switch-thumb"
        className="pointer-events-none block size-[20px] rounded-[2px] bg-well-foreground shadow-[0_1px_2px_rgb(0_0_0/0.5)] transition-transform duration-150 ease-out group-data-[state=checked]/switch:translate-x-[22px] group-data-[state=checked]/switch:bg-brand-foreground group-data-[state=unchecked]/switch:translate-x-0"
      />
    </SwitchPrimitive.Root>
  )
}

export { Switch }

import type { ComponentProps } from "react"

import { buttonStyles, type ButtonSize, type ButtonVariant } from "@/components/ui/button-styles"

function Button({
  className,
  variant = "primary",
  size = "md",
  type = "button",
  ...props
}: ComponentProps<"button"> & {
  variant?: ButtonVariant
  size?: ButtonSize
}) {
  return (
    <button
      type={type}
      data-slot="button"
      data-variant={variant}
      data-size={size}
      className={buttonStyles({ variant, size, className })}
      {...props}
    />
  )
}

export { Button }

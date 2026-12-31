export function BrandMark({
  className,
  title,
}: {
  className?: string
  title?: string
}) {
  return (
    <svg
      viewBox="0 0 64 64"
      fill="none"
      role={title ? 'img' : undefined}
      aria-label={title}
      aria-hidden={title ? undefined : true}
      focusable="false"
      data-brand="vibedlna"
      className={className}
    >
      {title ? <title>{title}</title> : null}
      <path
        d="M9 22 24 54 39 23"
        stroke="currentColor"
        strokeWidth="7.2"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <circle cx="9" cy="22" r="4.6" fill="currentColor" />
      <circle cx="39" cy="23" r="4.6" fill="currentColor" />
      <path
        d="M46.7 13.8A12 12 0 0 1 50.8 25.1"
        stroke="currentColor"
        strokeWidth="4.4"
        strokeLinecap="round"
      />
      <path
        d="M51.2 8.4A19 19 0 0 1 57.7 26.3"
        stroke="currentColor"
        strokeWidth="4.4"
        strokeLinecap="round"
      />
    </svg>
  )
}

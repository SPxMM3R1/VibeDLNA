import { useState, type FormEvent } from 'react'
import { Trash2 } from 'lucide-react'

import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogMedia,
  AlertDialogTitle,
} from '@/components/ui/alert-dialog'
import { Button } from '@/components/ui/button'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import type { FolderItem } from '@/lib/dlna'

interface AddFolderDialogProps {
  open: boolean
  onOpenChange: (open: boolean) => void
  onAdd: (path: string) => string | null
  onRestoreFocus: () => void
}

export function AddFolderDialog({ open, onOpenChange, onAdd, onRestoreFocus }: AddFolderDialogProps) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent
        showCloseButton={false}
        onCloseAutoFocus={(event) => {
          event.preventDefault()
          onRestoreFocus()
        }}
        className="gap-0 overflow-hidden rounded-[10px] border-border bg-popover p-0 text-left shadow-[0_30px_80px_rgb(0_0_0/0.5)] sm:max-w-[500px]"
      >
        <DialogHeader className="gap-1.5 border-b border-border px-5 py-5 text-left sm:px-6 sm:py-6">
          <DialogTitle className="text-[24px] font-bold leading-tight tracking-[-0.025em]">
            Agregar carpeta
          </DialogTitle>
          <DialogDescription className="text-[12.5px] leading-relaxed text-muted-foreground">
            Se publicará como una entrada en la TV. En este prototipo la ruta se simula: no se
            leen archivos reales del disco.
          </DialogDescription>
        </DialogHeader>

        <AddFolderForm onAdd={onAdd} onOpenChange={onOpenChange} />
      </DialogContent>
    </Dialog>
  )
}

function AddFolderForm({
  onAdd,
  onOpenChange,
}: {
  onAdd: (path: string) => string | null
  onOpenChange: (open: boolean) => void
}) {
  const [path, setPath] = useState('')
  const [error, setError] = useState<string | null>(null)

  const handleSubmit = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault()
    const trimmed = path.trim()
    if (trimmed.length === 0) {
      setError('Escribe la ruta de una carpeta.')
      return
    }

    const nextError = onAdd(trimmed)
    if (nextError) {
      setError(nextError)
      return
    }

    onOpenChange(false)
  }

  return (
    <form onSubmit={handleSubmit} noValidate>
      <div className="px-5 py-5 sm:px-6">
        <Label htmlFor="folder-path" className="text-[12.5px] font-semibold">
          Ruta de la carpeta
        </Label>
        <Input
          id="folder-path"
          value={path}
          autoFocus
          spellCheck={false}
          autoComplete="off"
          onChange={(event) => {
            setPath(event.target.value)
            if (error) {
              setError(null)
            }
          }}
          placeholder="D:\Documentales"
          aria-invalid={error ? true : undefined}
          aria-describedby={error ? 'folder-path-error' : undefined}
          className="mt-2 h-11 font-mono text-[13px] aria-invalid:border-destructive"
        />
        {error ? (
          <p id="folder-path-error" className="mt-2 text-[12px] text-destructive" role="alert">
            {error}
          </p>
        ) : (
          <p className="mt-2 text-[12px] leading-relaxed text-muted-foreground">
            Puedes probar con <span className="font-mono text-foreground">D:\Documentales</span> o
            cualquier otra ruta.
          </p>
        )}
      </div>

      <div className="flex flex-wrap justify-end gap-2 border-t border-border bg-card/55 px-5 py-4 sm:px-6">
        <Button type="button" variant="secondary" onClick={() => onOpenChange(false)}>
          Cancelar
        </Button>
        <Button type="submit">Agregar carpeta</Button>
      </div>
    </form>
  )
}

interface RemoveFolderDialogProps {
  folder: FolderItem | null
  onOpenChange: (open: boolean) => void
  onConfirm: () => void
  onRestoreFocus: () => void
}

export function RemoveFolderDialog({
  folder,
  onOpenChange,
  onConfirm,
  onRestoreFocus,
}: RemoveFolderDialogProps) {
  return (
    <AlertDialog open={folder !== null} onOpenChange={onOpenChange}>
      <AlertDialogContent
        onCloseAutoFocus={(event) => {
          event.preventDefault()
          onRestoreFocus()
        }}
        className="gap-0 overflow-hidden rounded-[10px] border-border bg-popover p-0 text-left shadow-[0_30px_80px_rgb(0_0_0/0.5)] sm:max-w-[460px]"
      >
        <AlertDialogHeader className="gap-2.5 px-5 pb-4 pt-5 sm:px-6 sm:pt-6">
          <AlertDialogMedia>
            <Trash2 aria-hidden="true" />
          </AlertDialogMedia>
          <AlertDialogTitle>¿Quitar la carpeta?</AlertDialogTitle>
          <AlertDialogDescription>
            Dejará de publicarse en la TV. No se borran archivos del disco.
          </AlertDialogDescription>
        </AlertDialogHeader>

        <div className="px-5 pb-5 sm:px-6">
          <div className="break-all rounded-[4px] border border-border bg-background px-3 py-2.5 font-mono text-[11px] leading-relaxed text-muted-foreground">
            {folder?.path}
          </div>
        </div>

        <AlertDialogFooter className="border-t border-border bg-card/55 px-5 py-4 sm:px-6">
          <AlertDialogCancel>Cancelar</AlertDialogCancel>
          <AlertDialogAction onClick={onConfirm}>Quitar</AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  )
}

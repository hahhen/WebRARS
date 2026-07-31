import { Button } from "@/components/ui/button"
import { Separator } from "@/components/ui/separator"
import { useEmulatorStore } from "@/lib/store";
import {
  File,
  FolderOpen,
  Save,
  SaveAll,
  Binary,
  Undo,
  Redo,
  Scissors,
  Copy,
  ClipboardPaste,
  FileSearch,
  Wrench,
  Play,
  StepForward,
  StepBack,
  Pause,
  Square,
  Rewind,
  HelpCircle,
  GripVertical
} from "lucide-react"

export default function Toolbar() {
  const { assemble } = useEmulatorStore.getState();

  return (
    <div className="flex items-center gap-0.5 p-1 border-b bg-muted/80 rounded-lg">
      {/* Grip / Drag handle (Simulação dos pontilhados na lateral esquerda) */}
      <div className="flex items-center justify-center px-1 text-muted-foreground cursor-grab opacity-50">
        <GripVertical className="h-4 w-4" />
      </div>

      {/* Grupo 1: Arquivos */}
      <Button variant="ghost" size="icon" title="New" className="h-8 w-8">
        <File className="h-4 w-4 text-foreground" />
      </Button>
      <Button variant="ghost" size="icon" title="Open" className="h-8 w-8">
        <FolderOpen className="h-4 w-4" />
      </Button>
      <Button variant="ghost" size="icon" title="Save" disabled className="h-8 w-8">
        <Save className="h-4 w-4" />
      </Button>
      <Button variant="ghost" size="icon" title="Save As" disabled className="h-8 w-8">
        <SaveAll className="h-4 w-4" />
      </Button>
      <Button variant="ghost" size="icon" title="Dump Memory" disabled className="h-8 w-8">
        <Binary className="h-4 w-4" />
      </Button>

      <Separator orientation="vertical" className="h-5 mx-1" />

      {/* Grupo 2: Edição */}
      <Button variant="ghost" size="icon" title="Undo" disabled className="h-8 w-8">
        <Undo className="h-4 w-4" />
      </Button>
      <Button variant="ghost" size="icon" title="Redo" disabled className="h-8 w-8">
        <Redo className="h-4 w-4" />
      </Button>
      <Button variant="ghost" size="icon" title="Cut" disabled className="h-8 w-8">
        <Scissors className="h-4 w-4" />
      </Button>
      <Button variant="ghost" size="icon" title="Copy" disabled className="h-8 w-8">
        <Copy className="h-4 w-4" />
      </Button>
      <Button variant="ghost" size="icon" title="Paste" disabled className="h-8 w-8">
        <ClipboardPaste className="h-4 w-4" />
      </Button>
      <Button variant="ghost" size="icon" title="Find/Replace" disabled className="h-8 w-8">
        <FileSearch className="h-4 w-4" />
      </Button>

      <Separator orientation="vertical" className="h-5 mx-1" />

      {/* Grupo 3: Execução (Run) */}
      <Button variant="ghost" size="icon" title="Assemble" onClick={assemble} className="h-8 w-8">
        <Wrench className="h-4 w-4" />
      </Button>
      <Button variant="ghost" size="icon" title="Go" disabled className="h-8 w-8">
        <Play className="h-4 w-4" />
      </Button>
      <Button variant="ghost" size="icon" title="Step" disabled className="h-8 w-8">
        <StepForward className="h-4 w-4" />
      </Button>
      <Button variant="ghost" size="icon" title="Backstep" disabled className="h-8 w-8">
        <StepBack className="h-4 w-4" />
      </Button>
      <Button variant="ghost" size="icon" title="Pause" disabled className="h-8 w-8">
        <Pause className="h-4 w-4" />
      </Button>
      <Button variant="ghost" size="icon" title="Stop" disabled className="h-8 w-8">
        <Square className="h-4 w-4" />
      </Button>
      <Button variant="ghost" size="icon" title="Reset" disabled className="h-8 w-8">
        <Rewind className="h-4 w-4" />
      </Button>

      <Separator orientation="vertical" className="h-5 mx-1" />

      {/* Grupo 4: Ajuda */}
      <Button variant="ghost" size="icon" title="Help" className="h-8 w-8">
        <HelpCircle className="h-4 w-4 text-blue-500 fill-blue-50" />
      </Button>
    </div>
  )
}
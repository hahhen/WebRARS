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
import { useEmulatorLoop } from "@/hooks/useEmulatorLoop";

export default function Toolbar() {
  const { assemble, setMode, instructionCode, stepOnce, isRunning, setIsRunning } = useEmulatorStore();

  useEmulatorLoop();

  return (
    <div className="flex items-center gap-0.5 p-1 border-b bg-muted/80 rounded-lg">
      {/* Grip / Drag handle (Simulação dos pontilhados na lateral esquerda) */}
      <div className="flex items-center justify-center px-1 text-muted-foreground cursor-grab opacity-50">
        <GripVertical className="h-4 w-4" />
      </div>

      {/* Grupo 1: Execução (Run) */}
      <Button variant="ghost" size="icon" title="Assemble" onClick={() => {
        assemble()
        setMode("execute")
      }} className="h-8 w-8">
        <Wrench className="h-4 w-4" />
      </Button>
      <Button variant="ghost" size="icon" title="Go" onClick={() => setIsRunning(true)}
        {...(instructionCode.length === 0 || isRunning ? { disabled: true } : {})} className="h-8 w-8">
        <Play className="h-4 w-4" />
      </Button>
      <Button variant="ghost" size="icon" title="Step Once" onClick={stepOnce}
        {...(instructionCode.length === 0 || isRunning ? { disabled: true } : {})} className="h-8 w-8">
        <StepForward className="h-4 w-4" />
      </Button>
      <Button variant="ghost" size="icon" title="Backstep"
        {...(instructionCode.length === 0 ? { disabled: true } : {})} className="h-8 w-8">
        <StepBack className="h-4 w-4" />
      </Button>
      <Button variant="ghost" size="icon" title="Pause" onClick={() => setIsRunning(false)} {...(!isRunning ? { disabled: true } : {})} className="h-8 w-8">
        <Pause className="h-4 w-4" />
      </Button>
      <Button variant="ghost" size="icon" title="Stop" onClick={() => setIsRunning(false)} {...(!isRunning ? { disabled: true } : {})} className="h-8 w-8">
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
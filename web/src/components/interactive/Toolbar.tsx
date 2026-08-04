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
  GripVertical,
  Moon,
  Sun
} from "lucide-react"
import { useTheme } from "../theme-provider";

export default function Toolbar() {
  const assemble = useEmulatorStore((state) => state.assemble);
  const setMode = useEmulatorStore((state) => state.setMode);
  const hasInstructions = useEmulatorStore((state) => state.instructionCode.length > 0);
  const stepOnce = useEmulatorStore((state) => state.stepOnce);
  const isRunning = useEmulatorStore((state) => state.isRunning);
  const setIsRunning = useEmulatorStore((state) => state.setIsRunning);
  const { theme, setTheme } = useTheme();

  return (
    <div className="flex items-center gap-0.5 p-1 border-b bg-muted/80 rounded-lg">
      {/* Grip / Drag handle (Simulação dos pontilhados na lateral esquerda) */}
      <div className="flex items-center justify-center px-1 text-muted-foreground cursor-grab opacity-50">
        <GripVertical className="h-4 w-4" />
      </div>

      {/* Grupo 1: Execução (Run) */}
      <Button variant="ghost" size="icon" title="Assemble" aria-label="Assemble" onClick={() => {
        assemble()
        setMode("execute")
      }} className="h-8 w-8">
        <Wrench className="h-4 w-4" />
      </Button>
      <Button variant="ghost" size="icon" title="Go" aria-label="Go" onClick={() => setIsRunning(true)}
        {...(!hasInstructions || isRunning ? { disabled: true } : {})} className="h-8 w-8">
        <Play className="h-4 w-4" />
      </Button>
      <Button variant="ghost" size="icon" title="Step Once" aria-label="Step Once" onClick={stepOnce}
        {...(!hasInstructions || isRunning ? { disabled: true } : {})} className="h-8 w-8">
        <StepForward className="h-4 w-4" />
      </Button>
      <Button variant="ghost" size="icon" title="Backstep" aria-label="Backstep"
        {...(!hasInstructions ? { disabled: true } : {})} className="h-8 w-8">
        <StepBack className="h-4 w-4" />
      </Button>
      <Button variant="ghost" size="icon" title="Pause" aria-label="Pause" onClick={() => setIsRunning(false)} {...(!isRunning ? { disabled: true } : {})} className="h-8 w-8">
        <Pause className="h-4 w-4" />
      </Button>
      <Button variant="ghost" size="icon" title="Stop" aria-label="Stop" onClick={() => setIsRunning(false)} {...(!isRunning ? { disabled: true } : {})} className="h-8 w-8">
        <Square className="h-4 w-4" />
      </Button>
      <Button variant="ghost" size="icon" title="Reset" aria-label="Reset" onClick={() => {
        setIsRunning(false);
        assemble();
      }} {...(!hasInstructions ? { disabled: true } : {})} className="h-8 w-8">
        <Rewind className="h-4 w-4" />
      </Button>

      <Separator orientation="vertical" className="h-5 mx-1" />

      {/* Grupo 4: Ajuda */}
      <Button variant="ghost" size="icon" title="Help" aria-label="Help" className="h-8 w-8">
        <HelpCircle className="h-4 w-4 text-blue-500 fill-blue-50" />
      </Button>

      <Separator orientation="vertical" className="h-5 mx-1" />
      <Button size={"icon"} variant={"ghost"} aria-label="Theme" onClick={() => {
        setTheme(theme === "dark" ? "light" : "dark");
      }}>
        {theme === "dark" ? <Sun /> : <Moon />}
      </Button>
    </div>
  )
}
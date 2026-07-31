import { Slider } from "@/components/ui/slider"
import { useEmulatorStore } from "@/lib/store"

export default function RunSpeedSlider() {
  // 1. Subscribe ONLY to the specific state and actions this component needs.
  // This ensures the slider doesn't re-render when registers or PC change.
  const runSpeed = useEmulatorStore((state) => state.runSpeed)
  const setRunSpeed = useEmulatorStore((state) => state.setRunSpeed)

  const getLabelText = (val: number) => {
    if (val >= 100) {
      return "Run speed at max (no interaction)"
    }
    return `Run speed: ${val.toFixed(0)} inst/sec`
  }

  return (
    <div className="flex flex-col w-[300px] gap-1">
      <label className="text-[13px] font-semibold text-[#005599]">
        {getLabelText(runSpeed)}
      </label>

      <div className="relative pt-1 pb-4">
        <Slider
          value={[runSpeed]} // Wrap the Zustand number in an array for Shadcn
          onValueChange={(val) => setRunSpeed(val[0])} // Extract the first number to save to Zustand
          max={100}
          step={12.5}
          className="relative z-10 cursor-pointer"
        />

        <div 
          className="absolute left-0 right-0 bottom-1 flex justify-between px-2.5 pointer-events-none"
          aria-hidden="true"
        >
          {Array.from({ length: 9 }).map((_, i) => (
            <div 
              key={i} 
              className="h-1.5 w-[1px] bg-blue-900/30" 
            />
          ))}
        </div>
      </div>
    </div>
  )
}
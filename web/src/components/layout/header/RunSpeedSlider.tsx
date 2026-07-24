import { useState } from "react"
import { Slider } from "@/components/ui/slider"

export default function RunSpeedSlider() {
  // Value ranges from 1 to 40 (standard MARS steps) or 0 to 100 as a percentage. 
  // We'll use 0 to 100 for this example, with 8 segments (9 ticks).
  const [speed, setSpeed] = useState([100]) 

  // Dynamically change the label text based on the slider's value
  const getLabelText = (val: number) => {
    if (val >= 100) {
      return "Run speed at max (no interaction)"
    }
    // Example of dynamic text for lower speeds
    return `Run speed: ${val.toFixed(0)} inst/sec`
  }

  return (
    <div className="flex flex-col w-[300px] gap-1">
      {/* Label styled to match the blue text in the image */}
      <label className="text-[13px] font-semibold text-[#005599]">
        {getLabelText(speed[0])}
      </label>

      <div className="relative pt-1 pb-4">
        {/* Shadcn Slider */}
        <Slider
          value={speed}
          onValueChange={setSpeed}
          max={100}
          step={12.5} // 100 / 8 segments = 12.5 to get exactly 9 ticks
          className="relative z-10 cursor-pointer"
        />

        {/* Tick marks mimicking the Java Swing UI */}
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
import { X } from "lucide-react"

export default function MiddlePane() {
  return (
    <div className="flex-1 flex flex-col min-w-0 bg-white">
      {/* Env Selector */}
      <div className="flex items-center gap-2 p-1.5 bg-[#e8eaed] border-b border-gray-300">
        <button className="px-4 py-1 text-xs font-bold rounded-full bg-blue-100 text-[#005599] border border-blue-200 shadow-sm">
          Edit
        </button>
        <button className="px-4 py-1 text-xs font-bold rounded-full bg-gray-200 text-gray-600 border border-gray-300 shadow-sm hover:bg-gray-300">
          Execute
        </button>
      </div>

      {/* Navbar (File Tabs) */}
      <div className="flex bg-[#f1f3f4] border-b border-gray-300">
        <div className="flex items-center gap-2 px-3 py-1 bg-white text-xs text-gray-800 border-r border-gray-300 font-medium">
          file1.asm
          <X className="h-3 w-3 cursor-pointer text-gray-400 hover:text-red-500" />
        </div>
      </div>

      {/* Editor */}
      <div className="flex-1 flex overflow-hidden">
        {/* Line Numbers */}
        <div className="w-10 bg-[#f8f9fa] border-r border-gray-200 text-right pr-2 py-1 text-xs text-gray-400 select-none font-mono">
          {Array.from({ length: 15 }).map((_, i) => (
            <div key={i}>{i + 1}</div>
          ))}
        </div>
        {/* Code Area */}
        <div className="flex-1 p-1 overflow-auto bg-white">
          <pre className="text-[13px] font-mono text-gray-800 leading-snug">
            <code>
              {`impl RiscvCpu {
    // Constructor for JS
    #[wasm_bindgen(constructor)]
    pub fn new() -> RiscvCpu {
        RiscvCpu {
            registers: [0; 32],
            pc: 0,
            memory: vec![0; 1024 * 1024],
        }
    }
}`}
            </code>
          </pre>
        </div>
      </div>

      {/* Console */}
      <div className="h-48 flex flex-col border-t border-gray-300 bg-white">
        {/* Console Navbar/Tabs */}
        <div className="flex bg-[#e8eaed] border-b border-gray-300 text-xs font-semibold">
          <div className="px-4 py-1 bg-white text-gray-800 border-r border-gray-300">
            Messages
          </div>
          <div className="px-4 py-1 text-gray-600 hover:bg-gray-200 cursor-pointer">
            Run I/O
          </div>
        </div>
        {/* Console Output */}
        <div className="flex-1 p-2 overflow-y-auto bg-white text-xs font-mono text-gray-800">
          <p>Assemble: assembling C:\Users\Pichau\Downloads\riscv1.asm</p>
          <br />
          <p className="text-red-600">Error in C:\Users\Pichau\Downloads\riscv1.asm line 2 column 7: ""Heyy"" is not a valid integer constant or label</p>
          <p className="text-red-600">Error in C:\Users\Pichau\Downloads\riscv1.asm line 3 column 10: ""Hiii"" is not a valid integer constant or label</p>
          <p>Assemble: operation completed with errors.</p>
        </div>
      </div>
    </div>
  )
}
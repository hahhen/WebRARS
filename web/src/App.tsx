import { Button } from "@/components/ui/button"
import { useState, useEffect } from 'react';
import init, { RiscvCpu } from 'rars-core';
import Header from "@/components/layout/header/Header.tsx";
import MainLayout from "@/components/layout/main/MainLayout.tsx";

// RISC-V ABI register names mapping
const REG_NAMES = [
  "zero", "ra", "sp", "gp", "tp", "t0", "t1", "t2",
  "s0", "s1", "a0", "a1", "a2", "a3", "a4", "a5",
  "a6", "a7", "s2", "s3", "s4", "s5", "s6", "s7",
  "s8", "s9", "s10", "s11", "t3", "t4", "t5", "t6"
];

export function App() {
  const [cpu, setCpu] = useState<RiscvCpu | null>(null);
  const [fetchedInstruction, setFetchedInstruction] = useState<string>("None");
  // State to hold all 32 registers
  const [registers, setRegisters] = useState<number[]>(new Array(32).fill(0));

  useEffect(() => {
    async function loadWasm() {
      await init();
      const newCpu = new RiscvCpu();

      // Load ADDI x1, x0, 5
      const program = new Uint8Array([0x93, 0x00, 0x50, 0x00]);
      newCpu.load_program(program);

      setCpu(newCpu);
    }
    loadWasm();
  }, []);

  const handleStep = () => {
    if (!cpu) return;

    // 1. Step the CPU
    const instruction = cpu.step();
    setFetchedInstruction("0x" + instruction.toString(16).padStart(8, '0'));

    // 2. Poll all 32 registers from Wasm and update React state
    const currentRegisters = [];
    for (let i = 0; i < 32; i++) {
      currentRegisters.push(cpu.get_register(i));
    }

    // Creating a new array triggers React to re-render the grid
    setRegisters(currentRegisters);
  };
  return (
    <main className="flex flex-col h-screen w-screen overflow-hidden">
      <Header />
      <MainLayout />
    </main>
  )
}

export default App

import { useEffect, useRef } from 'react';
import { useEmulatorStore } from './store'; // Adjust path as needed

export function useEmulatorLoop() {
  const isRunning = useEmulatorStore((state) => state.isRunning);
  const runSpeed = useEmulatorStore((state) => state.runSpeed);
  const syncUI = useEmulatorStore((state) => state.syncUI);
  const cpu = useEmulatorStore((state) => state.cpu);

  // We use refs to keep track of time across animation frames
  // without triggering React re-renders.
  const lastTimeRef = useRef<number>(0);
  const accumulatorRef = useRef<number>(0);
  const requestRef = useRef<number>(0);

  useEffect(() => {
    // If the emulator is paused or not loaded, stop the loop.
    if (!isRunning || !cpu) {
      if (requestRef.current) cancelAnimationFrame(requestRef.current);
      return;
    }

    const loop = (currentTime: number) => {
      // Calculate how many milliseconds passed since the last frame
      const deltaTime = currentTime - (lastTimeRef.current || currentTime);
      lastTimeRef.current = currentTime;

      if (runSpeed >= 100) {
        // --- MAX SPEED MODE ---
        // Run a massive batch of instructions immediately. 
        // 50,000 is a safe number that will execute instantly without lagging the browser.
        for (let i = 0; i < 50_000; i++) {
          cpu.step();
          // TODO later: Add a check here to break the loop if the program hits an exit syscall
        }
      } else if (runSpeed > 0) {
        // --- THROTTLED MODE (e.g., 12.5, 25, 50 IPS) ---
        // How many milliseconds should 1 instruction take?
        const msPerInstruction = 1000 / runSpeed;
        
        accumulatorRef.current += deltaTime;

        // If enough time has passed, execute the instruction(s)
        let stepsTaken = 0;
        while (accumulatorRef.current >= msPerInstruction) {
          cpu.step();
          accumulatorRef.current -= msPerInstruction;
          stepsTaken++;
        }
      }

      // After stepping the CPU (whether 1 time or 50,000 times), update React
      syncUI();

      // Ask the browser to call this loop again on the next frame
      requestRef.current = requestAnimationFrame(loop);
    };

    // Start the loop
    lastTimeRef.current = performance.now();
    requestRef.current = requestAnimationFrame(loop);

    // Cleanup function when the component unmounts or isRunning becomes false
    return () => {
      if (requestRef.current) cancelAnimationFrame(requestRef.current);
    };
  }, [isRunning, runSpeed, cpu, syncUI]); 
}
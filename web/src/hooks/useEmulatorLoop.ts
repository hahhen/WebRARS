import { useEffect, useRef } from 'react';
import { useEmulatorStore } from '../lib/store'; // Adjust path as needed

export function useEmulatorLoop() {
  const { isRunning, setIsRunning, runSpeed, syncUI, cpu } = useEmulatorStore();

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
      if (cpu.is_halted) {
        setIsRunning(false);
        syncUI();
        return;
      }

      // Calculate how many milliseconds passed since the last frame
      const deltaTime = currentTime - (lastTimeRef.current || currentTime);
      lastTimeRef.current = currentTime;

      try {
        if (runSpeed >= 100) {
          // --- MAX SPEED MODE ---
          // Use a time budget (8ms) per animation frame to prevent blocking the UI thread
          const startFrameTime = performance.now();
          while (performance.now() - startFrameTime < 8) {
            for (let i = 0; i < 500; i++) {
              if (cpu.is_halted) {
                setIsRunning(false);
                break;
              }
              cpu.step();
            }
            if (cpu.is_halted) break;
          }
        } else if (runSpeed > 0) {
          // --- THROTTLED MODE (e.g., 12.5, 25, 50 IPS) ---
          const msPerInstruction = 1000 / runSpeed;
          accumulatorRef.current += deltaTime;

          while (accumulatorRef.current >= msPerInstruction) {
            if (cpu.is_halted) {
              setIsRunning(false);
              break;
            }
            cpu.step();
            accumulatorRef.current -= msPerInstruction;
          }
        }
      } catch (err) {
        console.error("Emulator runtime error:", err);
        setIsRunning(false);
      }

      // After stepping the CPU, update React
      syncUI();

      if (!cpu.is_halted) {
        // Ask the browser to call this loop again on the next frame
        requestRef.current = requestAnimationFrame(loop);
      } else {
        setIsRunning(false);
      }
    };

    // Start the loop
    lastTimeRef.current = performance.now();
    requestRef.current = requestAnimationFrame(loop);

    // Cleanup function when the component unmounts or isRunning becomes false
    return () => {
      if (requestRef.current) cancelAnimationFrame(requestRef.current);
    };
  }, [isRunning, setIsRunning, runSpeed, cpu, syncUI]);
}
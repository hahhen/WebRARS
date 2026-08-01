import { StrictMode } from "react"
import { createRoot } from "react-dom/client"
import init, { RiscvCpu } from 'rars-core'
import "./index.css"
import App from "./App.tsx"
import { ThemeProvider } from "@/components/theme-provider.tsx"
import { useEmulatorStore } from "@/lib/store"

init().then(() => {
  const { setCpu, syncUI } = useEmulatorStore.getState()
  setCpu(new RiscvCpu())
  syncUI()
  createRoot(document.getElementById("root")!).render(
    <StrictMode>
      <ThemeProvider>
        <App />
      </ThemeProvider>
    </StrictMode>
  )
})
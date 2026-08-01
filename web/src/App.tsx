import Header from "@/components/layout/header/Header.tsx";
import MainLayout from "@/components/layout/main/MainLayout.tsx";
import { useEmulatorLoop } from "./hooks/useEmulatorLoop";

export function App() {
  useEmulatorLoop();
  return (
    <main className="flex flex-col h-screen w-screen overflow-hidden">
      <Header />
      <MainLayout />
    </main>
  )
}

export default App

import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs"
import EditorComponent from "@/components/interactive/Editor"
import Console from "@/components/interactive/Console"
import Navbar from "@/components/interactive/Navbar"
import {
  ResizableHandle,
  ResizablePanel,
  ResizablePanelGroup,
} from "@/components/ui/resizable"
import { useEmulatorStore } from "@/lib/store";
import TextSegment from "@/components/interactive/TextSegment"
import { Button } from "@/components/ui/button"
import {
  Sheet,
  SheetClose,
  SheetContent,
  SheetDescription,
  SheetFooter,
  SheetHeader,
  SheetTitle,
  SheetTrigger,
} from "@/components/ui/sheet"
import { ChevronLeft, ChevronRight } from "lucide-react"
import LeftPane from "./LeftPane"
import RightPane from "./RightPane"

function ExplorerSheet() {
  return (
    <Sheet>
      <SheetTrigger asChild>
        <Button aria-label="Explorer" className="md:hidden" variant="secondary"><ChevronLeft />Explorer</Button>
      </SheetTrigger>
      <SheetContent showCloseButton={false} side="left">
        <LeftPane />
      </SheetContent>
    </Sheet>
  )
}

function RegistersSheet() {
  return (
    <Sheet>
      <SheetTrigger asChild>
        <Button aria-label="Registers" className="md:hidden" variant="secondary">Registers<ChevronRight /></Button>
      </SheetTrigger>
      <SheetContent showCloseButton={false} side="right">
        <RightPane />
      </SheetContent>
    </Sheet>
  )
}

export default function MiddlePane() {
  const mode = useEmulatorStore((state) => state.mode);
  const setMode = useEmulatorStore((state) => state.setMode);
  return (
    <div className="flex-1 flex flex-col min-w-0 min-h-0 bg-background">
      <ResizablePanelGroup orientation="vertical" className="flex-1">
        <ResizablePanel defaultSize={"70%"}>
          <Tabs value={mode} defaultValue="edit" className="flex h-full flex-col">
            <div className="flex w-full justify-between px-2 items-center">
              <ExplorerSheet />
              <TabsList className="m-2 inline-flex w-fit items-center rounded-xl border border-border bg-linear-to-b from-background to-secondary p-1 shadow-inner">
                <TabsTrigger
                  value="edit"
                  onClick={() => setMode('edit')}
                  className="rounded-md border border-transparent px-6 py-2 text-sm font-bold transition-all data-[state=active]:border-[#9cc8e6] data-[state=active]:bg-linear-to-b data-[state=active]:from-[#c9e8ff] data-[state=active]:to-[#95d3ff] data-[state=active]:shadow-sm dark:data-[state=active]:border-[#29658d] dark:data-[state=active]:from-[#3789c0] dark:data-[state=active]:to-[#5fa4d6]"
                >
                  Edit
                </TabsTrigger>
                <TabsTrigger
                  value="execute"
                  onClick={() => setMode('execute')}
                  className="rounded-md border border-transparent px-6 py-2 text-sm font-bold transition-all data-[state=active]:border-[#9cc8e6] data-[state=active]:bg-linear-to-b data-[state=active]:from-[#c9e8ff] data-[state=active]:to-[#95d3ff] data-[state=active]:shadow-sm dark:data-[state=active]:border-[#29658d] dark:data-[state=active]:from-[#3789c0] dark:data-[state=active]:to-[#5fa4d6]"
                >
                  Execute
                </TabsTrigger>
              </TabsList>
              <RegistersSheet />
            </div>
            <TabsContent
              value="edit"
              className="flex flex-1 flex-col overflow-hidden"
            >
              <Navbar />
              <EditorComponent />
            </TabsContent>
            <TabsContent value="execute" className="flex flex-1 flex-col overflow-hidden">
              <ResizablePanelGroup orientation="vertical" className="flex-1">
                <ResizablePanel defaultSize={"50%"}>
                  <TextSegment />
                </ResizablePanel>
              </ResizablePanelGroup>
            </TabsContent>
          </Tabs>
        </ResizablePanel>
        <ResizableHandle />
        <ResizablePanel defaultSize={"30%"}>
          <Console />
        </ResizablePanel>
      </ResizablePanelGroup>
    </div >
  )
}
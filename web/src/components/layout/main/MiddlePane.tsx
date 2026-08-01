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

export default function MiddlePane() {
  const { mode, setMode } = useEmulatorStore();
  return (
    <div className="flex-1 flex flex-col min-w-0 min-h-0 bg-background">
      <ResizablePanelGroup orientation="vertical" className="flex-1">
        <ResizablePanel defaultSize={"70%"}>
          <Tabs value={mode} defaultValue="edit" className="flex h-full flex-col">
            <TabsList className="m-2 inline-flex w-fit items-center rounded-xl border border-[#d4d4d4] bg-gradient-to-b from-[#f5f5f5] to-[#e6e6e6] p-1 shadow-inner">
              <TabsTrigger
                value="edit"
                onClick={() => setMode('edit')}
                className="rounded-md border border-transparent px-6 py-1 text-sm font-bold text-[#4a4a4a] transition-all data-[state=active]:border-[#9cc8e6] data-[state=active]:bg-gradient-to-b data-[state=active]:from-[#c9e8ff] data-[state=active]:to-[#95d3ff] data-[state=active]:text-[#333333] data-[state=active]:shadow-sm"
              >
                Edit
              </TabsTrigger>
              <TabsTrigger
                value="execute"
                onClick={() => setMode('execute')}
                className="rounded-md border border-transparent px-6 py-1 text-sm font-bold text-[#4a4a4a] transition-all data-[state=active]:border-[#9cc8e6] data-[state=active]:bg-gradient-to-b data-[state=active]:from-[#c9e8ff] data-[state=active]:to-[#95d3ff] data-[state=active]:text-[#333333] data-[state=active]:shadow-sm"
              >
                Execute
              </TabsTrigger>
            </TabsList>
            <TabsContent
              value="edit"
              className="flex flex-1 flex-col overflow-hidden"
            >
              <Navbar />
              <EditorComponent />
            </TabsContent>
            <TabsContent value="execute" className="flex flex-1 flex-col overflow-hidden">
              <TextSegment />
            </TabsContent>
          </Tabs>
        </ResizablePanel>
        <ResizableHandle />
        <ResizablePanel defaultSize={"30%"}>
          <Console />
        </ResizablePanel>
      </ResizablePanelGroup>
    </div>
  )
}
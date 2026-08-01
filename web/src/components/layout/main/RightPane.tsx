import Registers from "@/components/interactive/Registers"
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs"

export default function RightPane() {
  return (
    <div className="w-full border-l border-border bg-background flex flex-col shrink-0">
      <Tabs defaultValue="registers" className="flex h-full flex-col">
        <div className="w-full p-2 flex justify-center">
          <TabsList className="inline-flex items-center rounded-xl w-full border max-w-96 border-[#d4d4d4] bg-linear-to-b from-[#f5f5f5] to-[#e6e6e6] p-1 shadow-inner">
            <TabsTrigger className="rounded-md border border-transparent py-1 text-sm font-bold text-[#4a4a4a] transition-all data-[state=active]:border-[#9cc8e6] data-[state=active]:bg-gradient-to-b data-[state=active]:from-[#c9e8ff] data-[state=active]:to-[#95d3ff] data-[state=active]:text-[#333333] data-[state=active]:shadow-sm" value="registers">Registers</TabsTrigger>
            {/* <TabsTrigger className="rounded-md border border-transparent py-1 text-sm font-bold text-[#4a4a4a] transition-all data-[state=active]:border-[#9cc8e6] data-[state=active]:bg-gradient-to-b data-[state=active]:from-[#c9e8ff] data-[state=active]:to-[#95d3ff] data-[state=active]:text-[#333333] data-[state=active]:shadow-sm" value="floating-point">Floating Point</TabsTrigger>
            <TabsTrigger className="rounded-md border border-transparent py-1 text-sm font-bold text-[#4a4a4a] transition-all data-[state=active]:border-[#9cc8e6] data-[state=active]:bg-gradient-to-b data-[state=active]:from-[#c9e8ff] data-[state=active]:to-[#95d3ff] data-[state=active]:text-[#333333] data-[state=active]:shadow-sm" value="control-status">Control and Status</TabsTrigger> */}
          </TabsList>
        </div>
        <TabsContent value="registers" className="flex flex-1 flex-col overflow-hidden min-h-0">
          <Registers />
        </TabsContent>
      </Tabs>
    </div>
  )
}
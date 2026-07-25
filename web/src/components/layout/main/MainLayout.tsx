import LeftPane from "@/components/layout/main/LeftPane"
import MiddlePane from "@/components/layout/main/MiddlePane"
import RightPane from "@/components/layout/main/RightPane"
import { ResizableHandle, ResizablePanel, ResizablePanelGroup } from "@/components/ui/resizable"

export default function MainLayout() {
    return (
        <div className="flex flex-1 overflow-hidden">
            <ResizablePanelGroup orientation="horizontal" className="flex-1">
                <ResizablePanel defaultSize={"15%"} className="flex">
                    <LeftPane />
                </ResizablePanel>
                <ResizableHandle />
                <ResizablePanel defaultSize={"65%"} className="flex">
                    <MiddlePane />
                </ResizablePanel>
                <ResizableHandle />
                <ResizablePanel defaultSize={"20%"} className="flex">
                    <RightPane />
                </ResizablePanel>
            </ResizablePanelGroup>
        </div>
    )
}
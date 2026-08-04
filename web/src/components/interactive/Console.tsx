import { useEmulatorStore } from "@/lib/store"
import { useEffect, useRef } from "react";

export default function Console() {
    const consoleOutput = useEmulatorStore((state) => state.consoleOutput);
    const bottomRef = useRef<HTMLDivElement>(null);
    useEffect(() => {
        bottomRef.current?.scrollIntoView({ behavior: 'smooth' });
    }, [consoleOutput]);
    return (
        <div className="h-full flex flex-col border-t border-border bg-background">
            {/* Console Navbar/Tabs */}
            <div className="flex bg-muted border-b border-border text-xs font-semibold">
                <div className="px-4 py-1 bg-background font-bold border-r border-border">
                    Messages
                </div>
                <div className="px-4 py-1  hover:bg-muted cursor-pointer">
                    Run I/O
                </div>
            </div>
            {/* Console Output */}
            <div className="flex-1 p-2 overflow-y-auto bg-background text-xs font-mono whitespace-pre-wrap">
                {consoleOutput}
                <div ref={bottomRef} />
            </div>
        </div>
    )
}
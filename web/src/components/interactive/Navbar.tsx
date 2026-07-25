import { X } from "lucide-react";
import { useEmulatorStore } from "@/lib/store";
import { cn } from "@/lib/utils";

export default function Navbar() {
    const files = useEmulatorStore((state) => state.files);
    const openFileIds = useEmulatorStore((state) => state.openFileIds);
    const activeFileId = useEmulatorStore((state) => state.activeFileId);
    const openFile = useEmulatorStore((state) => state.openFile);
    const closeFile = useEmulatorStore((state) => state.closeFile);

    // Keep the layout height stable if no files are open
    if (openFileIds.length === 0) {
        return <div className="flex h-[33px] bg-muted border-b border-border"></div>;
    }

    return (
        <div className="flex bg-muted border-b border-border overflow-x-auto no-scrollbar">
            {openFileIds.map((id) => {
                const file = files.find(f => f.id === id);
                if (!file) return null;
                
                const isActive = id === activeFileId;

                return (
                    <div 
                        key={id}
                        onClick={() => openFile(id)}
                        className={cn(
                            "group flex items-center gap-2 px-3 py-1.5 text-xs border-r border-border cursor-pointer select-none whitespace-nowrap min-w-fit transition-colors",
                            isActive 
                                ? "bg-background text-foreground font-bold border-t-2 border-t-blue-500" 
                                : "bg-muted text-muted-foreground hover:bg-background/50 border-t-2 border-t-transparent font-medium"
                        )}
                    >
                        {file.name}
                        <div 
                            className={cn(
                                "p-0.5 rounded-md transition-colors",
                                isActive ? "opacity-100 hover:bg-muted" : "opacity-0 group-hover:opacity-100 hover:bg-background"
                            )}
                            onClick={(e) => {
                                e.stopPropagation(); // Prevent the tab from becoming active when closing it
                                closeFile(id);
                            }}
                        >
                            <X className="h-3 w-3" />
                        </div>
                    </div>
                );
            })}
        </div>
    );
}
export default function Console() {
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
            <div className="flex-1 p-2 overflow-y-auto bg-background text-xs font-mono">
                <p>Assemble: assembling C:\Users\Pichau\Downloads\riscv1.asm</p>
                <br />
                <p className="text-red-600">Error in C:\Users\Pichau\Downloads\riscv1.asm line 2 column 7: ""Heyy"" is not a valid integer constant or label</p>
                <p className="text-red-600">Error in C:\Users\Pichau\Downloads\riscv1.asm line 3 column 10: ""Hiii"" is not a valid integer constant or label</p>
                <p>Assemble: operation completed with errors.</p>
            </div>
        </div>
    )
}
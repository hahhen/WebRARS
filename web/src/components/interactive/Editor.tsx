import Editor from '@monaco-editor/react';
import { handleEditorWillMount } from '@/lib/editor';
import { useEmulatorStore } from '@/lib/store';
import { useTheme } from "@/components/theme-provider";

export default function EditorComponent() {
    const files = useEmulatorStore((state) => state.files);
    const activeFileId = useEmulatorStore((state) => state.activeFileId);
    const updateFileContent = useEmulatorStore((state) => state.updateFileContent);
    const { theme } = useTheme();

    // Find the currently active file object
    const activeFile = files.find(f => f.id === activeFileId);

    // Render a placeholder if no file is selected
    if (!activeFile) {
        return (
            <div className="flex h-full items-center justify-center text-muted-foreground text-sm">
                Select a file from the explorer to start editing
            </div>
        );
    }

    return (
        <div className="h-full overflow-hidden">
            <Editor
                height="100%"
                language="riscv"
                theme={theme === "dark" ? "vs-dark" : "light"} 
                value={activeFile.content || ""}
                beforeMount={handleEditorWillMount}
                onChange={(value) => updateFileContent(activeFile.id, value || "")}
                options={{
                    minimap: { enabled: false },
                    fontSize: 15,
                    fontFamily: "'JetBrains Mono', 'Courier New', monospace",
                    lineNumbers: "on",
                    roundedSelection: false,
                    scrollBeyondLastLine: false,
                    readOnly: false,
                    glyphMargin: true,
                    fixedOverflowWidgets: true,
                }}
            />
        </div>
    );
}
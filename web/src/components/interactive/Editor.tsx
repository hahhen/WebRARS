import Editor from '@monaco-editor/react';
import { handleEditorWillMount } from '@/lib/editor';
import { useEmulatorStore } from '@/lib/store';
import { useTheme } from "@/components/theme-provider";

const EDITOR_OPTIONS = {
    minimap: { enabled: false },
    fontSize: 15,
    fontFamily: "'JetBrains Mono', 'Courier New', monospace",
    lineNumbers: "on" as const,
    roundedSelection: false,
    scrollBeyondLastLine: false,
    readOnly: false,
    glyphMargin: true,
    fixedOverflowWidgets: true,
};

export default function EditorComponent() {
    const activeFileId = useEmulatorStore((state) => state.activeFileId);
    const activeFileContent = useEmulatorStore((state) => state.files.find(f => f.id === activeFileId)?.content);
    const updateFileContent = useEmulatorStore((state) => state.updateFileContent);
    const { resolvedTheme } = useTheme();

    if (!activeFileId) {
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
                theme={resolvedTheme === "dark" ? "vs-dark" : "light"} 
                value={activeFileContent || ""}
                beforeMount={handleEditorWillMount}
                onChange={(value) => updateFileContent(activeFileId, value || "")}
                options={EDITOR_OPTIONS}
            />
        </div>
    );
}
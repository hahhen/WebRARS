import { useEmulatorStore } from "@/lib/store";
import FileTreeNode from "@/components/interactive/FileTreeNode";
import { Button } from "@/components/ui/button";
import { File, Folder } from "lucide-react";

export default function LeftPane() {
  const files = useEmulatorStore((state) => state.files);
  const rootFiles = files.filter((f) => f.parentId === null);
  // Note: You will need to add these actions to your Zustand store!
  const createFile = useEmulatorStore((state) => state.createFile);
  return (
    <div className="w-full border-r bg-muted flex flex-col shrink-0 h-full">
      <div className="flex justify-between items-center m-2">
        <span className="text-xs italic">Explorer</span>
        <div className="flex gap-1">
          <Button variant="outline" size="icon" onClick={() => createFile(`New_File_${Date.now()}`, false, null)}>
            <File className="h-4 w-4" />
          </Button>
          <Button variant="outline" size="icon" onClick={() => createFile(`New_Folder_${Date.now()}`, true, null)}>
            <Folder  className="h-4 w-4" />
          </Button>
        </div>
      </div>
             
      <div className="flex-1 overflow-y-auto text-sm p-1">
        {rootFiles.map((node) => (
          <FileTreeNode key={node.id} node={node} allFiles={files} />
        ))}
      </div>
    </div>
  )
}
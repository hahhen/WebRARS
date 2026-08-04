import { useState, useRef } from "react";
import { ChevronDown, ChevronRight, File, Folder } from "lucide-react";
import { useEmulatorStore, type FileNode } from "@/lib/store";
import { cn } from "@/lib/utils";
import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuSeparator,
  ContextMenuTrigger,
} from "@/components/ui/context-menu";

export default function FileTreeNode({ node, allFiles }: { node: FileNode; allFiles: FileNode[] }) {
  const [isOpen, setIsOpen] = useState(false);
  const [isDragOver, setIsDragOver] = useState(false);

  const activeFileId = useEmulatorStore((state) => state.activeFileId);
  const createFile = useEmulatorStore((state) => state.createFile);
  const deleteFile = useEmulatorStore((state) => state.deleteFile);
  const renameFile = useEmulatorStore((state) => state.renameFile);
  const moveFile = useEmulatorStore((state) => state.moveFile);
  const openFile = useEmulatorStore((state) => state.openFile);

  const children = allFiles.filter((f) => f.parentId === node.id);

  // --- Actions ---
  const handleCreate = (isFolder: boolean) => {
    const name = window.prompt(`Enter ${isFolder ? "folder" : "file"} name:`);
    if (name) {
      createFile(name, isFolder, node.id);
      setIsOpen(true);
    }
  };

  const handleRename = () => {
    const newName = window.prompt("Enter new name:", node.name);
    if (newName && newName !== node.name) renameFile(node.id, newName);
  };

  const handleDelete = () => {
    if (window.confirm(`Are you sure you want to delete "${node.name}"?`)) {
      deleteFile(node.id);
    }
  };

  const dragCounter = useRef(0);

  // --- Drag and Drop Handlers ---
  const handleDragStart = (e: React.DragEvent) => {
    e.stopPropagation();
    e.dataTransfer.setData("nodeId", node.id);
    e.dataTransfer.setData("text/plain", node.id);
    e.dataTransfer.effectAllowed = "move";
  };

  const handleDragEnter = (e: React.DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
    if (!node.isFolder) return;
    dragCounter.current += 1;
    if (dragCounter.current === 1) {
      setIsDragOver(true);
    }
  };

  const handleDragOver = (e: React.DragEvent) => {
    e.preventDefault(); // Must prevent default to allow dropping
    e.stopPropagation();
    if (e.dataTransfer) {
      e.dataTransfer.dropEffect = "move";
    }
  };

  const handleDragLeave = (e: React.DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
    if (!node.isFolder) return;
    dragCounter.current -= 1;
    if (dragCounter.current <= 0) {
      dragCounter.current = 0;
      setIsDragOver(false);
    }
  };

  const handleDrop = (e: React.DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
    dragCounter.current = 0;
    setIsDragOver(false);

    if (node.isFolder) {
      const draggedId = e.dataTransfer.getData("nodeId") || e.dataTransfer.getData("text/plain");
      if (draggedId && draggedId !== node.id) {
        moveFile(draggedId, node.id);
        setIsOpen(true); // Open folder automatically to reveal dropped item
      }
    }
  };

  if (node.isFolder) {
    return (
      <div className="select-none">
        <ContextMenu>
          <ContextMenuTrigger>
            <div
              draggable
              onDragStart={handleDragStart}
              onDragEnter={handleDragEnter}
              onDragOver={handleDragOver}
              onDragLeave={handleDragLeave}
              onDrop={handleDrop}
              className={cn(
                "flex items-center px-1 py-1 mt-1 cursor-pointer rounded-sm transition-colors",
                isDragOver ? "bg-blue-100 ring-1 ring-blue-400 dark:bg-blue-900/50" : "hover:bg-gray-200 dark:hover:bg-gray-800"
              )}
              onClick={() => setIsOpen(!isOpen)}
            >
              {isOpen ? <ChevronDown className="h-3 w-3 mr-1" /> : <ChevronRight className="h-3 w-3 mr-1" />}
              <span className="text-sm">{node.name}</span>
            </div>
          </ContextMenuTrigger>
          <ContextMenuContent className="w-48">
            <ContextMenuItem onClick={() => handleCreate(false)}>New File</ContextMenuItem>
            <ContextMenuItem onClick={() => handleCreate(true)}>New Folder</ContextMenuItem>
            <ContextMenuSeparator />
            <ContextMenuItem onClick={handleRename}>Rename</ContextMenuItem>
            <ContextMenuItem onClick={handleDelete} className="text-red-600 focus:bg-red-100 focus:text-red-700 dark:focus:bg-red-900/30">Delete</ContextMenuItem>
          </ContextMenuContent>
        </ContextMenu>

        {isOpen && (
          <div className="pl-3 border-l ml-2 border-border">
            {children.map((child) => (
              <FileTreeNode key={child.id} node={child} allFiles={allFiles} />
            ))}
          </div>
        )}
      </div>
    );
  }

  return (
    <ContextMenu>
      <ContextMenuTrigger>
        <div
          draggable
          onDragStart={handleDragStart}
          // Files don't accept drops, but we still prevent event bubbling so we don't accidentally drop on the parent container
          onDragOver={(e) => e.stopPropagation()}
          onDrop={(e) => e.stopPropagation()}
          className={cn(
            "flex items-center pl-4 pr-1 py-1 mt-0.5 cursor-pointer text-sm rounded-sm",
            activeFileId === node.id
              ? "bg-blue-100 text-blue-900 dark:bg-blue-900/30 dark:text-blue-200"
              : "hover:bg-gray-200 dark:hover:bg-gray-800"
          )}
          onClick={() => openFile(node.id)}
        >
          <File className="h-3 w-3 mr-1 text-gray-500" />
          {node.name}
        </div>
      </ContextMenuTrigger>
      <ContextMenuContent className="w-48">
        <ContextMenuItem onClick={handleRename}>Rename</ContextMenuItem>
        <ContextMenuSeparator />
        <ContextMenuItem onClick={handleDelete} className="text-red-600 focus:bg-red-100 focus:text-red-700 dark:focus:bg-red-900/30">Delete</ContextMenuItem>
      </ContextMenuContent>
    </ContextMenu>
  );
}
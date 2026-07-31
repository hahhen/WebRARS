import { create } from 'zustand';
import { RiscvCpu, assemble as rarsAssemble } from 'rars-core';

export type FileNode = {
    id: string;
    name: string;
    isFolder: boolean;
    parentId: string | null; // null means it's in the root
    content?: string; // Only files have content
};

interface EmulatorState {
    // 1. The Wasm CPU Instance
    cpu: RiscvCpu | null;
    setCpu: (cpu: RiscvCpu) => void;

    // 2. Extracted UI State (Only updated ~60 times a second)
    registers: number[];
    pc: number;

    // 3. Control State
    isRunning: boolean;
    runSpeed: number; // e.g., 0 = max speed, 1-1000 = instructions per sec

    files: FileNode[];
    activeFileId: string | null;
    machineCode: Uint32Array | null;

    openFileIds: string[];
    openFile: (id: string) => void;
    closeFile: (id: string) => void;



    // 4. Actions
    setIsRunning: (isRunning: boolean) => void;
    setRunSpeed: (speed: number) => void;
    syncUI: () => void;
    stepOnce: () => void;
    assemble: () => void;
    createFile: (name: string, isFolder: boolean, parentId: string | null) => void;
    deleteFile: (id: string) => void;
    renameFile: (id: string, newName: string) => void;
    updateFileContent: (id: string, content: string) => void;
    moveFile: (id: string, newParentId: string | null) => void;
}

export const useEmulatorStore = create<EmulatorState>((set, get) => ({
    cpu: null,
    setCpu: (cpu) => set({ cpu }),

    registers: new Array(32).fill(0),
    pc: 0,

    machineCode: null,

    isRunning: false,
    runSpeed: 100,
    sourceCode: "",

    files: [{ id: '1', name: 'main.asm', isFolder: false, parentId: null, content: '# Write your RISC-V code here\naddi x1, x0, 5\n' }],
    activeFileId: '1',

    createFile: (name, isFolder, parentId) => set((state) => ({
        files: [...state.files, {
            id: crypto.randomUUID(),
            name,
            isFolder,
            parentId,
            content: isFolder ? undefined : ""
        }]
    })),
    deleteFile: (id) => set((state) => {
        // Basic deletion (doesn't recursively delete children yet)
        const newFiles = state.files.filter(f => f.id !== id && f.parentId !== id);
        const newActiveId = state.activeFileId === id ? null : state.activeFileId;
        return { files: newFiles, activeFileId: newActiveId };
    }),
    renameFile: (id, newName) => set((state) => ({
        files: state.files.map(f => f.id === id ? { ...f, name: newName } : f)
    })),
    updateFileContent: (id, content) => set((state) => ({
        files: state.files.map(f => f.id === id ? { ...f, content } : f)
    })),
    setIsRunning: (isRunning) => set({ isRunning }),
    setRunSpeed: (runSpeed) => set({ runSpeed }),

    moveFile: (id, newParentId) => set((state) => {
        // Optional: Prevent a folder from being moved into itself
        if (id === newParentId) return state;

        return {
            files: state.files.map(f => f.id === id ? { ...f, parentId: newParentId } : f)
        };
    }),

    openFileIds: ['1'], // Assuming '1' is the ID of your mock main.asm file
    openFile: (id) => set((state) => {
        // If it's already open, just make it active
        if (state.openFileIds.includes(id)) {
            return { activeFileId: id };
        }
        // Otherwise, add it to the open files array and make it active
        return {
            openFileIds: [...state.openFileIds, id],
            activeFileId: id
        };
    }),
    closeFile: (id) => set((state) => {
        const newOpenFiles = state.openFileIds.filter(fid => fid !== id);
        let newActiveId = state.activeFileId;

        // If we are closing the currently active file, switch to the next available tab
        if (state.activeFileId === id) {
            newActiveId = newOpenFiles.length > 0 ? newOpenFiles[newOpenFiles.length - 1] : null;
        }

        return { openFileIds: newOpenFiles, activeFileId: newActiveId };
    }),

    // This is the magic function. It pulls the LATEST state from Wasm 
    // into React. We only call this when we want the UI to visually update.
    syncUI: () => {
        const { cpu } = get();
        if (!cpu) return;

        const currentRegisters = [];
        for (let i = 0; i < 32; i++) {
            currentRegisters.push(cpu.get_register(i));
        }

        set({
            registers: currentRegisters,
            // Assuming you add a get_pc() method to your Rust code!
            pc: cpu.get_pc()
        });
    },

    // Manual step (for your future step button)
    stepOnce: () => {
        const { cpu, syncUI } = get();
        if (cpu) {
            cpu.step();
            syncUI();
        }
    },

    assemble: () => {
        const { cpu, files, activeFileId, syncUI } = get();

        if (!cpu || !activeFileId) return;

        const activeFile = files.find(f => f.id === activeFileId);
        if (!activeFile || activeFile.isFolder) return;

        try {
            // Call the Rust WebAssembly function we just created
            // activeFile.content could be undefined, so fallback to empty string
            const program = rarsAssemble(activeFile.content || "");
            const machineCode = program.code;
            const data = program.data;
            set({ machineCode: machineCode });

            cpu.load_program(machineCode, data);

            // Sync the UI so the Registers and PC reset to 0 visually
            syncUI();

            // In the future, we will pipe this to your Console component
            console.log("Assemble: operation completed successfully.");
        } catch (error) {
            // Rust 'Err' returns show up as caught errors in JavaScript
            console.error(error);
        }
    },
}));
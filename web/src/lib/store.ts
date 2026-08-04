import { create } from 'zustand';
import { RiscvCpu, assemble as rarsAssemble, InstructionCode } from 'rars-core';

export type FileNode = {
    id: string;
    name: string;
    isFolder: boolean;
    parentId: string | null; // null means it's in the root
    content?: string; // Only files have content
};

interface EmulatorState {
    cpu: RiscvCpu | null;
    setCpu: (cpu: RiscvCpu) => void;

    registers: number[];
    pc: number;

    consoleOutput: String;
    clearConsole: (console: String) => void;

    isRunning: boolean;
    setIsRunning: (isRunning: boolean) => void;

    runSpeed: number;
    setRunSpeed: (speed: number) => void;

    files: FileNode[];
    activeFileId: string | null;
    instructionCode: InstructionCode[] | [];

    mode: "edit" | "execute";
    setMode: (mode: "edit" | "execute") => void;

    openFileIds: string[];
    openFile: (id: string) => void;
    closeFile: (id: string) => void;
    createFile: (name: string, isFolder: boolean, parentId: string | null) => void;
    deleteFile: (id: string) => void;
    renameFile: (id: string, newName: string) => void;
    updateFileContent: (id: string, content: string) => void;
    moveFile: (id: string, newParentId: string | null) => void;


    syncUI: () => void;
    stepOnce: () => void;
    assemble: () => void;
}

export const useEmulatorStore = create<EmulatorState>((set, get) => ({
    cpu: null,
    setCpu: (cpu) => set({ cpu }),

    registers: new Array(32).fill(0),
    pc: 0,

    consoleOutput: "",
    clearConsole: () => set({ consoleOutput: "" }),

    instructionCode: [],

    isRunning: false,
    runSpeed: 100,
    sourceCode: "",

    mode: "edit",
    setMode: (mode) => set({ mode }),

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
        const { cpu, registers, pc, consoleOutput } = get();
        if (!cpu) return;

        const newPc = cpu.get_pc();
        let registersChanged = false;

        for (let i = 0; i < 32; i++) {
            if (registers[i] !== cpu.get_register(i)) {
                registersChanged = true;
                break;
            }
        }

        if (registersChanged || pc !== newPc) {
            const currentRegisters = registersChanged
                ? Array.from({ length: 32 }, (_, i) => cpu.get_register(i))
                : registers;

            set({
                registers: currentRegisters,
                pc: newPc
            });
        }

        // Sync console output
        const newOutput = cpu.flush_stdout();
        if (newOutput) {
            set({ consoleOutput: consoleOutput + newOutput });
        }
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
        let { cpu, files, activeFileId, syncUI, setIsRunning } = get();
        setIsRunning(false);
        if (!cpu) {
            cpu = new RiscvCpu();
            set({ cpu });
        }
        if (!activeFileId) return;

        const activeFile = files.find(f => f.id === activeFileId);
        if (!activeFile || activeFile.isFolder) return;

        try {
            // Call the Rust WebAssembly function we just created
            // activeFile.content could be undefined, so fallback to empty string
            const program = rarsAssemble(activeFile.content || "");

            cpu.load_program(program);

            set({ instructionCode: program.code });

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
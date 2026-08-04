/* tslint:disable */
/* eslint-disable */

export class AssembledProgram {
    private constructor();
    free(): void;
    [Symbol.dispose](): void;
    readonly code: InstructionCode[];
    readonly data: Uint8Array;
}

export enum InputMode {
    None = 0,
    Integer = 1,
    Character = 2,
    String = 3,
}

export class InstructionCode {
    private constructor();
    free(): void;
    [Symbol.dispose](): void;
    readonly address: number;
    readonly basic_dec: string;
    readonly basic_hex: string;
    readonly breakpoint: boolean;
    readonly instruction: number;
}

export class RiscvCpu {
    free(): void;
    [Symbol.dispose](): void;
    clear_stdout(): void;
    flush_stdout(): string;
    get_pc(): number;
    get_register(index: number): number;
    load_program(program: AssembledProgram): void;
    constructor();
    provide_char_input(char_code: number): void;
    provide_integer_input(data: number): void;
    provide_string_input(input_str: string): void;
    step(): number;
    heap_pointer: number;
    input_mode: InputMode;
    is_halted: boolean;
    program_size: number;
}

export function assemble(source: string): AssembledProgram;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_assembledprogram_free: (a: number, b: number) => void;
    readonly __wbg_instructioncode_free: (a: number, b: number) => void;
    readonly assemble: (a: number, b: number) => [number, number, number];
    readonly assembledprogram_code: (a: number) => [number, number];
    readonly assembledprogram_data: (a: number) => [number, number];
    readonly instructioncode_address: (a: number) => number;
    readonly instructioncode_basic_dec: (a: number) => [number, number];
    readonly instructioncode_basic_hex: (a: number) => [number, number];
    readonly instructioncode_breakpoint: (a: number) => number;
    readonly instructioncode_instruction: (a: number) => number;
    readonly __wbg_get_riscvcpu_heap_pointer: (a: number) => number;
    readonly __wbg_get_riscvcpu_input_mode: (a: number) => number;
    readonly __wbg_get_riscvcpu_is_halted: (a: number) => number;
    readonly __wbg_get_riscvcpu_program_size: (a: number) => number;
    readonly __wbg_riscvcpu_free: (a: number, b: number) => void;
    readonly __wbg_set_riscvcpu_heap_pointer: (a: number, b: number) => void;
    readonly __wbg_set_riscvcpu_input_mode: (a: number, b: number) => void;
    readonly __wbg_set_riscvcpu_is_halted: (a: number, b: number) => void;
    readonly __wbg_set_riscvcpu_program_size: (a: number, b: number) => void;
    readonly riscvcpu_clear_stdout: (a: number) => void;
    readonly riscvcpu_flush_stdout: (a: number) => [number, number];
    readonly riscvcpu_get_pc: (a: number) => number;
    readonly riscvcpu_get_register: (a: number, b: number) => number;
    readonly riscvcpu_load_program: (a: number, b: number) => void;
    readonly riscvcpu_new: () => number;
    readonly riscvcpu_provide_char_input: (a: number, b: number) => void;
    readonly riscvcpu_provide_integer_input: (a: number, b: number) => void;
    readonly riscvcpu_provide_string_input: (a: number, b: number, c: number) => void;
    readonly riscvcpu_step: (a: number) => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __externref_drop_slice: (a: number, b: number) => void;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;

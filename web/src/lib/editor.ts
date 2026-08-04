import { type Monaco } from '@monaco-editor/react';

const riscvDocs: Record<string, string> = {
    // ==========================================
    // 1. BASE INTEGER INSTRUCTIONS (RV32I)
    // ==========================================
    // Arithmetic
    'add': '**Add**\n\n`add rd, rs1, rs2`\n\nAdds `rs1` and `rs2` (rd = rs1 + rs2).',
    'addi': '**Add Immediate**\n\n`addi rd, rs1, imm`\n\nAdds a sign-extended 12-bit immediate to `rs1` (rd = rs1 + imm).',
    'sub': '**Subtract**\n\n`sub rd, rs1, rs2`\n\nSubtracts `rs2` from `rs1` (rd = rs1 - rs2).',
    'lui': '**Load Upper Immediate**\n\n`lui rd, imm`\n\nLoads a 20-bit immediate into the upper 20 bits of `rd`, setting the lower 12 bits to zero.',
    'auipc': '**Add Upper Immediate to PC**\n\n`auipc rd, imm`\n\nAdds a 20-bit upper immediate to the current Program Counter (PC) and stores the result in `rd`.',

    // Logical
    'and': '**Bitwise AND**\n\n`and rd, rs1, rs2`\n\nPerforms a bitwise AND between `rs1` and `rs2`.',
    'andi': '**Bitwise AND Immediate**\n\n`andi rd, rs1, imm`\n\nPerforms a bitwise AND between `rs1` and a sign-extended 12-bit immediate.',
    'or': '**Bitwise OR**\n\n`or rd, rs1, rs2`\n\nPerforms a bitwise OR between `rs1` and `rs2`.',
    'ori': '**Bitwise OR Immediate**\n\n`ori rd, rs1, imm`\n\nPerforms a bitwise OR between `rs1` and a sign-extended 12-bit immediate.',
    'xor': '**Bitwise XOR**\n\n`xor rd, rs1, rs2`\n\nPerforms a bitwise exclusive OR between `rs1` and `rs2`.',
    'xori': '**Bitwise XOR Immediate**\n\n`xori rd, rs1, imm`\n\nPerforms a bitwise XOR between `rs1` and a sign-extended 12-bit immediate.',

    // Shifts
    'sll': '**Shift Left Logical**\n\n`sll rd, rs1, rs2`\n\nShifts `rs1` left by the number of bits in the lower 5 bits of `rs2`. Zeros are shifted in.',
    'slli': '**Shift Left Logical Immediate**\n\n`slli rd, rs1, shamt`\n\nShifts `rs1` left by an immediate shift amount (0-31).',
    'srl': '**Shift Right Logical**\n\n`srl rd, rs1, rs2`\n\nShifts `rs1` right by the number of bits in `rs2`. Zeros are shifted in.',
    'srli': '**Shift Right Logical Immediate**\n\n`srli rd, rs1, shamt`\n\nShifts `rs1` right by an immediate shift amount. Zeros are shifted in.',
    'sra': '**Shift Right Arithmetic**\n\n`sra rd, rs1, rs2`\n\nShifts `rs1` right by `rs2` bits. The sign bit is shifted in (preserves negative numbers).',
    'srai': '**Shift Right Arithmetic Immediate**\n\n`srai rd, rs1, shamt`\n\nShifts `rs1` right by an immediate shift amount. The sign bit is shifted in.',

    // Compare
    'slt': '**Set Less Than**\n\n`slt rd, rs1, rs2`\n\nSets `rd` to 1 if `rs1` is less than `rs2` (signed), else sets to 0.',
    'slti': '**Set Less Than Immediate**\n\n`slti rd, rs1, imm`\n\nSets `rd` to 1 if `rs1` is less than `imm` (signed).',
    'sltu': '**Set Less Than Unsigned**\n\n`sltu rd, rs1, rs2`\n\nSets `rd` to 1 if `rs1` is less than `rs2` (unsigned).',
    'sltiu': '**Set Less Than Immediate Unsigned**\n\n`sltiu rd, rs1, imm`\n\nSets `rd` to 1 if `rs1` is less than `imm` (unsigned).',

    // Memory (Load/Store)
    'lb': '**Load Byte**\n\n`lb rd, offset(rs1)`\n\nLoads an 8-bit value from memory and sign-extends it to 32 bits in `rd`.',
    'lh': '**Load Halfword**\n\n`lh rd, offset(rs1)`\n\nLoads a 16-bit value from memory and sign-extends it to 32 bits in `rd`.',
    'lw': '**Load Word**\n\n`lw rd, offset(rs1)`\n\nLoads a 32-bit value from memory into `rd`.',
    'lbu': '**Load Byte Unsigned**\n\n`lbu rd, offset(rs1)`\n\nLoads an 8-bit value from memory and zero-extends it to 32 bits in `rd`.',
    'lhu': '**Load Halfword Unsigned**\n\n`lhu rd, offset(rs1)`\n\nLoads a 16-bit value from memory and zero-extends it to 32 bits in `rd`.',
    'sb': '**Store Byte**\n\n`sb rs2, offset(rs1)`\n\nStores the lowest 8 bits of `rs2` into memory.',
    'sh': '**Store Halfword**\n\n`sh rs2, offset(rs1)`\n\nStores the lowest 16 bits of `rs2` into memory.',
    'sw': '**Store Word**\n\n`sw rs2, offset(rs1)`\n\nStores the full 32 bits of `rs2` into memory.',

    // Control Flow (Branches and Jumps)
    'beq': '**Branch if Equal**\n\n`beq rs1, rs2, label`\n\nBranches to `label` if `rs1 == rs2`.',
    'bne': '**Branch if Not Equal**\n\n`bne rs1, rs2, label`\n\nBranches to `label` if `rs1 != rs2`.',
    'blt': '**Branch if Less Than**\n\n`blt rs1, rs2, label`\n\nBranches to `label` if `rs1 < rs2` (signed).',
    'bge': '**Branch if Greater or Equal**\n\n`bge rs1, rs2, label`\n\nBranches to `label` if `rs1 >= rs2` (signed).',
    'bltu': '**Branch if Less Than Unsigned**\n\n`bltu rs1, rs2, label`\n\nBranches to `label` if `rs1 < rs2` (unsigned).',
    'bgeu': '**Branch if Greater or Equal Unsigned**\n\n`bgeu rs1, rs2, label`\n\nBranches to `label` if `rs1 >= rs2` (unsigned).',
    'jal': '**Jump and Link**\n\n`jal rd, label`\n\nJumps to `label` and saves the return address (PC + 4) in `rd`.',
    'jalr': '**Jump and Link Register**\n\n`jalr rd, offset(rs1)`\n\nJumps to `rs1 + offset` and saves the return address (PC + 4) in `rd`.',

    // Environment
    'ecall': '**Environment Call**\n\n`ecall`\n\nMakes a request to the supporting execution environment (e.g., system calls for print/exit).',
    'ebreak': '**Environment Break**\n\n`ebreak`\n\nTransfers control to a debugger.',

    // ==========================================
    // 2. COMMON PSEUDO-INSTRUCTIONS
    // ==========================================
    'nop': '**No Operation**\n\n`nop`\n\nDoes nothing. Expands to `addi x0, x0, 0`.',
    'li': '**Load Immediate**\n\n`li rd, imm`\n\nLoads a 32-bit constant into `rd`. Expands to a combination of `lui` and `addi`.',
    'la': '**Load Address**\n\n`la rd, symbol`\n\nLoads the memory address of a symbol into `rd`. Expands to `auipc` and `addi`.',
    'mv': '**Move**\n\n`mv rd, rs`\n\nCopies the value of `rs` into `rd`. Expands to `addi rd, rs, 0`.',
    'not': '**Not**\n\n`not rd, rs`\n\nInverts all bits of `rs`. Expands to `xori rd, rs, -1`.',
    'neg': '**Negate**\n\n`neg rd, rs`\n\nTwo\'s complement negation of `rs`. Expands to `sub rd, x0, rs`.',
    'j': '**Jump**\n\n`j label`\n\nUnconditional jump to `label`. Expands to `jal x0, label`.',
    'call': '**Call Function**\n\n`call label`\n\nCalls a far function. Expands to `auipc x1, ...` and `jalr x1, ...`.',
    'ret': '**Return**\n\n`ret`\n\nReturns from a function. Expands to `jalr x0, 0(x1)`.',
    'jr': '**Jump Register**\n\n`jr rs`\n\nUnconditional jump to target address in `rs`. Expands to `jalr x0, 0(rs)`.',
    'ble': '**Branch if Less Than or Equal**\n\n`ble rs1, rs2, label`\n\nBranches to `label` if `rs1 <= rs2` (signed). Expands to `bge rs2, rs1, label`.',
    'bgt': '**Branch if Greater Than**\n\n`bgt rs1, rs2, label`\n\nBranches to `label` if `rs1 > rs2` (signed). Expands to `blt rs2, rs1, label`.',
    'bgtu': '**Branch if Greater Than Unsigned**\n\n`bgtu rs1, rs2, label`\n\nBranches to `label` if `rs1 > rs2` (unsigned). Expands to `bltu rs2, rs1, label`.',
    'beqz': '**Branch if Zero**\n\n`beqz rs, label`\n\nExpands to `beq rs, x0, label`.',
    'bnez': '**Branch if Not Zero**\n\n`bnez rs, label`\n\nExpands to `bne rs, x0, label`.',

    // ==========================================
    // 3. REGISTERS (ABI NAMES)
    // ==========================================
    'zero': '**Zero Register (x0)**\n\nHardwired to 0. Writes are ignored.',
    'ra': '**Return Address (x1)**\n\nHolds the return address for function calls.',
    'sp': '**Stack Pointer (x2)**\n\nPoints to the current top of the stack (grows downwards).',
    'gp': '**Global Pointer (x3)**\n\nPoints to global data area for faster access.',
    'tp': '**Thread Pointer (x4)**\n\nPoints to thread-local storage.',
    't0': '**Temporary (x5)**\n\nCaller-saved temporary register.',
    't1': '**Temporary (x6)**\n\nCaller-saved temporary register.',
    't2': '**Temporary (x7)**\n\nCaller-saved temporary register.',
    's0': '**Saved Register / Frame Pointer (x8)**\n\nCallee-saved. Often used as a frame pointer (`fp`).',
    'fp': '**Frame Pointer (x8)**\n\nAlias for `s0`. Points to the start of the current stack frame.',
    's1': '**Saved Register (x9)**\n\nCallee-saved register.',
    'a0': '**Argument / Return Value (x10)**\n\nUsed for the first function argument and the function return value.',
    'a1': '**Argument / Return Value (x11)**\n\nUsed for the second function argument and secondary return value.',
    'a2': '**Argument (x12)**\n\nFunction argument 3.',
    'a7': '**Argument / Syscall Number (x17)**\n\nFunction argument 8. Frequently used to hold the syscall number for `ecall`.',

    // ==========================================
    // 4. ASSEMBLER DIRECTIVES
    // ==========================================
    '.text': '**Text Section**\n\nStarts the section containing executable code (instructions).',
    '.data': '**Data Section**\n\nStarts the section containing initialized read-write data.',
    '.rodata': '**Read-Only Data Section**\n\nStarts the section containing read-only initialized data (like constants and strings).',
    '.bss': '**BSS Section**\n\nStarts the section for uninitialized data (zeroed out at startup).',
    '.word': '**Word Data**\n\n`.word value1, value2...`\n\nAllocates 32-bit (4-byte) values in memory.',
    '.half': '**Halfword Data**\n\n`.half value...`\n\nAllocates 16-bit (2-byte) values in memory.',
    '.byte': '**Byte Data**\n\n`.byte value...`\n\nAllocates 8-bit (1-byte) values in memory.',
    '.string': '**String Data**\n\n`.string "text"`\n\nAllocates a null-terminated ASCII string (identical to `.asciz`).',
    '.asciz': '**ASCIIZ String**\n\n`.asciz "text"`\n\nAllocates a null-terminated ASCII string.',
    '.ascii': '**ASCII String**\n\n`.ascii "text"`\n\nAllocates an ASCII string **without** a null terminator.',
    '.space': '**Allocate Space**\n\n`.space size, fill`\n\nAllocates `size` bytes of uninitialized space, optionally filled with `fill`.',
    '.zero': '**Zero Space**\n\n`.zero size`\n\nAllocates `size` bytes initialized to 0.',
    '.align': '**Align Memory**\n\n`.align n`\n\nAligns the next memory allocation to a 2^n byte boundary. (e.g., `.align 2` aligns to 4 bytes).',
    '.globl': '**Global Symbol**\n\n`.globl symbol`\n\nMakes `symbol` visible to the linker (e.g., `.globl main`).',
    '.equ': '**Equate**\n\n`.equ name, value`\n\nDefines a constant `name` with `value`. (e.g., `.equ MAX, 100`)'
};

// Map x0-x31 standard names to their descriptions
for (let i = 0; i < 32; i++) {
    const regName = `x${i}`;
    if (i === 0) riscvDocs[regName] = riscvDocs['zero'];
    else if (i === 1) riscvDocs[regName] = riscvDocs['ra'];
    else if (i === 2) riscvDocs[regName] = riscvDocs['sp'];
    else if (i === 3) riscvDocs[regName] = riscvDocs['gp'];
    else if (i === 4) riscvDocs[regName] = riscvDocs['tp'];
    else if (i === 8) riscvDocs[regName] = riscvDocs['s0'];
    else riscvDocs[regName] = `**Register ${regName}**\n\nGeneral purpose integer register.`;
}

let isRiscvInitialized = false;

export const handleEditorWillMount = (monaco: Monaco) => {
    if (isRiscvInitialized) return;
    isRiscvInitialized = true;

    if (!monaco.languages.getLanguages().some((lang: any) => lang.id === 'riscv')) {
        monaco.languages.register({ id: 'riscv' });
    }

    // 2. Define the syntax highlighting rules (Monarch)
    monaco.languages.setMonarchTokensProvider('riscv', {
        // RISC-V Instructions (Base I + common pseudo-instructions)
        keywords: [
            'add', 'addi', 'sub', 'lui', 'auipc',
            'sll', 'slli', 'srl', 'srli', 'sra', 'srai',
            'and', 'andi', 'or', 'ori', 'xor', 'xori',
            'slt', 'slti', 'sltu', 'sltiu',
            'jal', 'jalr', 'beq', 'bne', 'blt', 'bge', 'bltu', 'bgeu',
            'lb', 'lh', 'lw', 'lbu', 'lhu', 'sb', 'sh', 'sw',
            'ecall', 'ebreak',
            // Pseudo-instructions
            'li', 'mv', 'ret', 'j', 'nop', 'la', 'call', 'jr', 'ble', 'bgt', 'bgtu'
        ],
        // RISC-V Registers (ABI names and x0-x31)
        registers: [
            'zero', 'ra', 'sp', 'gp', 'tp',
            't0', 't1', 't2', 't3', 't4', 't5', 't6',
            's0', 's1', 's2', 's3', 's4', 's5', 's6', 's7', 's8', 's9', 's10', 's11',
            'a0', 'a1', 'a2', 'a3', 'a4', 'a5', 'a6', 'a7',
            ...Array.from({ length: 32 }, (_, i) => `x${i}`)
        ],
        // Assembler directives
        directives: [
            // Sections
            '.text', '.data', '.rodata', '.bss', '.section',
            // Data allocation
            '.string', '.asciz', '.ascii', '.word', '.dword', '.half', '.byte', '.space', '.zero',
            // Alignment
            '.align', '.balign', '.p2align',
            // Symbols and Scope
            '.globl', '.global', '.local', '.equ', '.set', '.type', '.size',
            // Macros and Includes
            '.macro', '.endm', '.include',
            // Options
            '.option', '.file', '.ident'
        ],

        // The main tokenizer
        tokenizer: {
            root: [
                // Comments (RISC-V uses #)
                [/#.*$/, 'comment'],

                // Labels (e.g., main:)
                [/[a-zA-Z_]\w*:/, 'type.identifier'],

                // Directives
                [/\.\w+/, {
                    cases: {
                        '@directives': 'keyword.control',
                        '@default': 'string' // Unknown directives
                    }
                }],

                // Instructions and Registers
                [/[a-zA-Z_]\w*/, {
                    cases: {
                        '@keywords': 'keyword',
                        '@registers': 'variable.predefined',
                        '@default': 'identifier'
                    }
                }],

                // Numbers (Hex and Decimal)
                [/0[xX][0-9a-fA-F]+/, 'number.hex'],
                [/-?\d+/, 'number'],

                // Strings
                [/"([^"\\]|\\.)*$/, 'string.invalid'],  // non-terminated string
                [/"/, { token: 'string.quote', bracket: '@open', next: '@string' }],
            ],
            string: [
                [/[^\\"]+/, 'string'],
                [/\\./, 'string.escape.invalid'],
                [/"/, { token: 'string.quote', bracket: '@close', next: '@pop' }]
            ],
        }
    });

    // 3. Define language configuration (for auto-closing brackets and commenting)
    monaco.languages.setLanguageConfiguration('riscv', {
        comments: {
            lineComment: '#',
        },
        brackets: [
            ['{', '}'],
            ['[', ']'],
            ['(', ')']
        ]
    });

    monaco.languages.registerHoverProvider('riscv', {
        provideHover: (model: any, position: any) => {
            // 1. Get the word the mouse is currently hovering over
            const word = model.getWordAtPosition(position);
            if (!word) return null;

            // 2. Look it up in our dictionary (ignoring case)
            const explanation = riscvDocs[word.word.toLowerCase()];

            // 3. If found, return a nicely formatted Markdown tooltip
            if (explanation) {
                return {
                    // Highlight the word while hovering
                    range: new monaco.Range(position.lineNumber, word.startColumn, position.lineNumber, word.endColumn),
                    contents: [
                        { value: explanation }
                    ]
                };
            }

            return null; // Return null if we don't have a definition
        }
    });
};

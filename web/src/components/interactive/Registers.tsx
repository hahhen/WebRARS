import { useEmulatorStore } from "@/lib/store";

const REG_NAMES = [
    "zero", "ra", "sp", "gp", "tp", "t0", "t1", "t2",
    "s0", "s1", "a0", "a1", "a2", "a3", "a4", "a5",
    "a6", "a7", "s2", "s3", "s4", "s5", "s6", "s7",
    "s8", "s9", "s10", "s11", "t3", "t4", "t5", "t6"
];

export default function Registers() {
    const registers = useEmulatorStore((state) => state.registers);
    const pc = useEmulatorStore((state) => state.pc);

    const regData = REG_NAMES.map((name, index) => ({
        name,
        number: index,
        value: registers[index] ?? 0
    }));
    return (
        <div className="flex-1 overflow-auto border-t border-border">
            <table className="w-full text-left border-collapse text-xs">
                <thead className="bg-background sticky top-0 shadow-sm">
                    <tr>
                        <th className="border-b border-r border-border px-2 py-1.5 font-semibold text-center">Name</th>
                        <th className="border-b border-r border-border px-2 py-1.5 font-semibold text-center">Number</th>
                        <th className="border-b border-border px-2 py-1.5 font-semibold text-center">Value</th>
                    </tr>
                </thead>
                <tbody>
                    {regData.map((reg) => (
                        <tr
                            key={reg.number}
                            className={`border-b border-border ${reg.number % 2 === 0 ? "bg-muted" : "bg-background"}`}
                        >
                            <td className="border-r border-border font-mono px-2 py-0.5">{reg.name}</td>
                            <td className="border-r border-border px-2 py-0.5 text-right font-mono">{reg.number}</td>
                            <td className="px-2 py-0.5 font-mono text-right">{"0x" + (reg.value >>> 0).toString(16).padStart(8, '0')}</td>
                        </tr>
                    ))}
                    <tr className={`border-b border-border ${regData.length % 2 === 0 ? "bg-muted" : "bg-background"}`}>
                        <td className="border-r border-border font-mono px-2 py-0.5">pc</td>
                        <td className="border-r border-border px-2 py-0.5 text-right font-mono"></td>
                        <td className="px-2 py-0.5 font-mono text-right">{"0x" + (pc >>> 0).toString(16).padStart(8, '0')}</td>
                    </tr>
                </tbody>
            </table>
        </div>
    )
}
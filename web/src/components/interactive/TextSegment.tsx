import { useEmulatorStore } from "@/lib/store";
import {
    Table,
    TableBody,
    TableCell,
    TableHead,
    TableHeader,
    TableRow,
} from "@/components/ui/table";
import { Checkbox } from "@/components/ui/checkbox";
import { AppWindow } from "lucide-react";

export default function TextSegment() {
    const instructionCode = useEmulatorStore((state) => state.instructionCode);
    const pc = useEmulatorStore((state) => state.pc);

    return (
        <div className="flex h-full w-full flex-col bg-background">
            <div className="flex flex-none items-center gap-2 border-y p-1 text-xs font-semibold">
                <AppWindow className="h-4 w-4 ml-1" />
                <span>Text Segment</span>
            </div>
            <div className="flex-1 overflow-auto">
                <Table className="w-full text-xs">
                    <TableHeader>
                        <TableRow className="hover:bg-transparent">
                            <TableHead className="text-center">
                                Breakpoint
                            </TableHead>
                            <TableHead>
                                Address
                            </TableHead>
                            <TableHead>
                                Code
                            </TableHead>
                            <TableHead>
                                Basic
                            </TableHead>
                        </TableRow>
                    </TableHeader>
                    <TableBody>
                        {instructionCode.map((inst, index) => {
                            const addressHex = `0x${inst.address.toString(16).padStart(8, "0")}`;
                            const codeHex = `0x${inst.instruction.toString(16).padStart(8, "0")}`;
                            const isCurrent = pc === inst.address;

                            return (
                                <TableRow
                                    key={index}
                                    className={`border-b-0 hover:bg-accent ${isCurrent
                                        ? "bg-[#fff2a8]"
                                        : ""
                                        }`}
                                >
                                    <TableCell>
                                        <div className="flex h-full w-full items-center justify-center">
                                            <Checkbox
                                                checked={inst.breakpoint}
                                                className="h-3 w-3"
                                            />
                                        </div>
                                    </TableCell>
                                    <TableCell className="font-mono">
                                        {addressHex}
                                    </TableCell>
                                    <TableCell className="font-mono">
                                        {codeHex}
                                    </TableCell>
                                    <TableCell className="font-mono">
                                        {inst.basic_hex}
                                    </TableCell>
                                </TableRow>
                            );
                        })}
                        {instructionCode.length === 0 && (
                            <TableRow>
                                <TableCell
                                    colSpan={4}
                                    className="h-24 text-center text-muted-foreground"
                                >
                                    No instructions loaded. Compile code to see the text segment.
                                </TableCell>
                            </TableRow>
                        )}
                    </TableBody>
                </Table>
            </div>
        </div>
    );
}

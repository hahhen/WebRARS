import {
  Menubar,
  MenubarCheckboxItem,
  MenubarContent,
  MenubarGroup,
  MenubarItem,
  MenubarMenu,
  MenubarSeparator,
  MenubarShortcut,
  MenubarTrigger,
} from "@/components/ui/menubar"

export default function MenubarHeader() {
  return (
    <Menubar>
      {/* Menu: File */}
      <MenubarMenu>
        <MenubarTrigger className="font-bold">File</MenubarTrigger>
        <MenubarContent>
          <MenubarGroup>
            <MenubarItem >New <MenubarShortcut>Ctrl+N</MenubarShortcut></MenubarItem>
            <MenubarItem>Open <MenubarShortcut>Ctrl+O</MenubarShortcut></MenubarItem>
            <MenubarItem>Close <MenubarShortcut>Ctrl+W</MenubarShortcut></MenubarItem>
            <MenubarItem>Close all</MenubarItem>
          </MenubarGroup>
          <MenubarSeparator />
          <MenubarGroup>
            <MenubarItem>Save <MenubarShortcut>Ctrl+S</MenubarShortcut></MenubarItem>
            <MenubarItem>Save as</MenubarItem>
            <MenubarItem>Save all</MenubarItem>
            <MenubarItem disabled>Dump memory <MenubarShortcut>Ctrl+D</MenubarShortcut></MenubarItem>
          </MenubarGroup>
        </MenubarContent>
      </MenubarMenu>

      {/* Menu: Edit */}
      <MenubarMenu>
        <MenubarTrigger className="font-bold">Edit</MenubarTrigger>
        <MenubarContent>
          <MenubarGroup>
            <MenubarItem>Undo <MenubarShortcut>Ctrl+Z</MenubarShortcut></MenubarItem>
            <MenubarItem>Redo <MenubarShortcut>Ctrl+Y</MenubarShortcut></MenubarItem>
          </MenubarGroup>
          <MenubarSeparator />
          <MenubarGroup>
            <MenubarItem>Cut <MenubarShortcut>Ctrl+X</MenubarShortcut></MenubarItem>
            <MenubarItem>Copy <MenubarShortcut>Ctrl+C</MenubarShortcut></MenubarItem>
            <MenubarItem>Paste <MenubarShortcut>Ctrl+V</MenubarShortcut></MenubarItem>
          </MenubarGroup>
          <MenubarSeparator />
          <MenubarGroup>
            <MenubarItem>Find/Replace<MenubarShortcut>Ctrl+F</MenubarShortcut></MenubarItem>
            <MenubarItem>Select all <MenubarShortcut>Ctrl+A</MenubarShortcut></MenubarItem>
          </MenubarGroup>
        </MenubarContent>
      </MenubarMenu>

      {/* Menu: Run (Baseado no padrão MARS) */}
      <MenubarMenu>
        <MenubarTrigger className="font-bold">Run</MenubarTrigger>
        <MenubarContent>
          <MenubarGroup>
            <MenubarItem>Assemble <MenubarShortcut>F3</MenubarShortcut></MenubarItem>
            <MenubarItem>Go <MenubarShortcut>F5</MenubarShortcut></MenubarItem>
            <MenubarItem>Step <MenubarShortcut>F7</MenubarShortcut></MenubarItem>
            <MenubarItem>Backstep <MenubarShortcut>F8</MenubarShortcut></MenubarItem>
            <MenubarItem>Pause <MenubarShortcut>F9</MenubarShortcut></MenubarItem>
            <MenubarItem>Stop <MenubarShortcut>F11</MenubarShortcut></MenubarItem>
            <MenubarItem>Reset <MenubarShortcut>F12</MenubarShortcut></MenubarItem>
          </MenubarGroup>
          <MenubarSeparator />
          <MenubarGroup>
            <MenubarItem>Clear Run I/O</MenubarItem>
          </MenubarGroup>
        </MenubarContent>
      </MenubarMenu>

      {/* Menu: Settings */}
      <MenubarMenu>
        <MenubarTrigger className="font-bold">Settings</MenubarTrigger>
        <MenubarContent>
          <MenubarGroup>
            <MenubarCheckboxItem checked={false}>Show Labels Window (symbol table)</MenubarCheckboxItem>
            <MenubarCheckboxItem checked={false}>Program arguments provided to program</MenubarCheckboxItem>
            <MenubarCheckboxItem checked={false}>Popup dialog for input syscalls (5,6,7,8,12)</MenubarCheckboxItem>
            <MenubarCheckboxItem checked={true}>Addresses displayed in hexadecimal</MenubarCheckboxItem>
            <MenubarCheckboxItem checked={true}>Values displayed in hexadecimal</MenubarCheckboxItem>
          </MenubarGroup>
          <MenubarSeparator />
          <MenubarGroup>
            <MenubarCheckboxItem checked={false}>Assemble file upon opening</MenubarCheckboxItem>
            <MenubarCheckboxItem checked={false}>Assemble all files in directory</MenubarCheckboxItem>
            <MenubarCheckboxItem checked={false}>Assemble all files currently open</MenubarCheckboxItem>
            <MenubarCheckboxItem checked={false}>Assembler warnings are considered errors</MenubarCheckboxItem>
            <MenubarCheckboxItem checked={false}>Initialize Program Counter to global 'main' if defined</MenubarCheckboxItem>
            <MenubarCheckboxItem checked={false}>Derive current working directory</MenubarCheckboxItem>
          </MenubarGroup>
          <MenubarSeparator />
          <MenubarGroup>
            <MenubarCheckboxItem checked={true}>Permit extended (pseudo) instructions and formats</MenubarCheckboxItem>
            <MenubarCheckboxItem checked={false}>Self-modifying code</MenubarCheckboxItem>
            <MenubarCheckboxItem checked={false}>64 bit</MenubarCheckboxItem>
          </MenubarGroup>
          <MenubarSeparator />
          <MenubarGroup>
            <MenubarItem>Editor...</MenubarItem>
            <MenubarItem>Highlighting...</MenubarItem>
            <MenubarItem>Exception Handler...</MenubarItem>
            <MenubarItem>Memory Configuration...</MenubarItem>
          </MenubarGroup>
        </MenubarContent>
      </MenubarMenu>

      {/* Menu: Tools */}
      <MenubarMenu>
        <MenubarTrigger className="font-bold">Tools</MenubarTrigger>
        <MenubarContent>
          <MenubarGroup>
            <MenubarItem>Digital Lab Sim</MenubarItem>
            <MenubarItem>Instruction Statistics</MenubarItem>
            <MenubarItem>Instruction/Memory Dump</MenubarItem>
            <MenubarItem>Memory Reference Visualization</MenubarItem>
            <MenubarItem>Keyboard and Display MMIO Simulator</MenubarItem>
            <MenubarItem>Instruction Counter</MenubarItem>
            <MenubarItem>Bitmap Display</MenubarItem>
            <MenubarItem>BHT Simulator</MenubarItem>
            <MenubarItem>Floating Point Representation</MenubarItem>
            <MenubarItem>Data Cache Simulator</MenubarItem>
            <MenubarItem>Timer Tool</MenubarItem>
          </MenubarGroup>
        </MenubarContent>
      </MenubarMenu>

      {/* Menu: Help */}
      <MenubarMenu>
        <MenubarTrigger className="font-bold">Help</MenubarTrigger>
        <MenubarContent>
          <MenubarGroup>
            <MenubarItem>Help <MenubarShortcut>F1</MenubarShortcut></MenubarItem>
          </MenubarGroup>
          <MenubarSeparator />
          <MenubarGroup>
            <MenubarItem>About ...</MenubarItem>
          </MenubarGroup>
        </MenubarContent>
      </MenubarMenu>
    </Menubar>
  )
}
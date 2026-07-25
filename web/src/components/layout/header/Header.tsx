
import Menubar from "@/components/layout/header/Menubar";
import Toolbar from "@/components/layout/header/Toolbar";
import RunSpeedSlider from "@/components/layout/header/RunSpeedSlider";
import { Button } from "@/components/ui/button";
import { Moon, Sun } from "lucide-react";
import { useTheme } from "@/components/theme-provider";

const imgMaskGroup = "https://www.figma.com/api/mcp/asset/8a457996-ab10-42d9-b7fc-af1de6f3860d";

export default function Header() {
    const {theme, setTheme} = useTheme()
    return (
        <header className="grid items-start w-full mx-auto">
            {/* Background Image Layer */}
            <div className="col-start-1 row-start-1 w-full -z-10 pointer-events-none">
                <img
                    src={imgMaskGroup}
                    alt="Header background"
                    className="w-full h-auto object-cover"
                />
            </div>

            {/* Content Layer */}
            <div className="col-start-1 row-start-1 flex flex-col z-10 px-2">
                <Menubar />
                <div className="flex items-center justify-between">
                    <div className="flex items-center gap-2">
                        <Toolbar />
                        <RunSpeedSlider />
                    </div>
                    <Button size={"icon"} onClick={() => {
                        setTheme(theme === "dark" ? "light" : "dark");
                    }}>
                        {theme === "dark" ? <Sun /> : <Moon />}
                    </Button>
                </div>
            </div>
        </header>
    )
}
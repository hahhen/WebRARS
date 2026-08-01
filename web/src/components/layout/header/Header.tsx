
import Menubar from "@/components/layout/header/Menubar";
import Toolbar from "@/components/interactive/Toolbar";
import RunSpeedSlider from "@/components/interactive/RunSpeedSlider";
import { Button } from "@/components/ui/button";
import { Moon, Sun } from "lucide-react";
import { useTheme } from "@/components/theme-provider";

export default function Header() {
    const { theme, setTheme } = useTheme()
    return (
        <header className="grid pb-3 items-start w-full mx-auto bg-[url('/header.svg')] bg-cover bg-center bg-no-repeat">
            {/* Content Layer */}
            <div className="col-start-1 row-start-1 flex flex-col z-10 px-2">
                <Menubar />
                <div className="flex items-center justify-between">
                    <div className="flex items-center gap-2">
                        <Toolbar />
                        <RunSpeedSlider />
                    </div>
                    <Button size={"icon"} variant={"secondary"} onClick={() => {
                        setTheme(theme === "dark" ? "light" : "dark");
                    }}>
                        {theme === "dark" ? <Sun /> : <Moon />}
                    </Button>
                </div>
            </div>
        </header>
    )
}

import Menubar from "@/components/layout/header/Menubar";
import Toolbar from "@/components/interactive/Toolbar";
import RunSpeedSlider from "@/components/interactive/RunSpeedSlider";

export default function Header() {
    return (
        <header className="flex flex-col pb-3 px-2 items-center md:items-start w-full bg-[url('/header_light.svg')] dark:bg-[url('/header_dark.svg')] bg-cover bg-center bg-no-repeat">
            {/* Content Layer */}
                <Menubar />
                <div className="flex items-center justify-between">
                    <div className="flex flex-col md:flex-row items-center gap-2">
                        <Toolbar />
                        <RunSpeedSlider />
                    </div>
                </div>
        </header>
    )
}
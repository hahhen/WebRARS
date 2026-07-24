
import Menubar from "@/components/layout/header/Menubar";
import Toolbar from "@/components/layout/header/Toolbar";
import RunSpeedSlider from "@/components/layout/header/RunSpeedSlider";

const imgMaskGroup = "https://www.figma.com/api/mcp/asset/8a457996-ab10-42d9-b7fc-af1de6f3860d";
const imgImage1 = "https://www.figma.com/api/mcp/asset/1a514569-368f-4eec-b044-b243d4fc436c";
const imgRectangle3 = "https://www.figma.com/api/mcp/asset/b8ecf780-b384-42aa-8dde-9069405220a2";

export default function Header() {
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
                <div className="flex gap-4">
                    <Toolbar />
                    <RunSpeedSlider />
                </div>
            </div>
        </header>
    )
}
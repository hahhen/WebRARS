import LeftPane from "@/components/layout/main/LeftPane"
import MiddlePane from "@/components/layout/main/MiddlePane"
import RightPane from "@/components/layout/main/RightPane"

export default function MainLayout() {
    return (
        <div className="flex flex-1 overflow-hidden">
            <LeftPane />
            <MiddlePane />
            <RightPane />
        </div>
    )
}
import { ChevronDown } from "lucide-react"

export default function LeftPane() {
  return (
    <div className="w-48 lg:w-64 border-r bg-[#f8f9fa] flex flex-col flex-shrink-0">
      {/* Background / Explorer Header */}
      <div className="border-b px-2 py-1 text-xs font-semibold text-gray-600 bg-white">
        Explorer
      </div>
      
      {/* Tree / Explorer Content */}
      <div className="flex-1 overflow-y-auto text-sm p-1">
        <div className="font-semibold px-1">Root</div>
        
        <div className="flex items-center px-1 text-gray-700 mt-1 cursor-pointer hover:bg-gray-200">
          <ChevronDown className="h-3 w-3 mr-1" />
          Folder
        </div>
        
        <div className="flex items-center pl-4 text-gray-700 cursor-pointer hover:bg-gray-200">
          <ChevronDown className="h-3 w-3 mr-1" />
          Folder
        </div>
        
        {/* Selected File */}
        <div className="pl-9 pr-1 py-0.5 mt-0.5 bg-gray-300 text-gray-900 text-xs cursor-pointer">
          file1.asm
        </div>
      </div>
    </div>
  )
}
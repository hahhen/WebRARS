export default function RightPane() {
  // Mock data for the registers table
  const registers = [
    { name: "zero", number: "0", value: "0x00000000" },
    { name: "ra", number: "1", value: "0x00000000" },
    { name: "sp", number: "2", value: "0x7fffeffc" },
    { name: "gp", number: "3", value: "0x10008000" },
    { name: "tp", number: "4", value: "0x00000000" },
    { name: "t0", number: "5", value: "0x00000000" },
    { name: "t1", number: "6", value: "0x00000000" },
    { name: "t2", number: "7", value: "0x00000000" },
    { name: "s0/fp", number: "8", value: "0x00000000" },
    { name: "s1", number: "9", value: "0x00000000" },
  ]

  return (
    <div className="w-64 lg:w-80 border-l border-gray-300 bg-[#f8f9fa] flex flex-col flex-shrink-0">
      
      {/* Env Selector */}
      <div className="flex px-1 pt-1 bg-[#e8eaed] gap-0.5 text-xs font-semibold overflow-x-auto">
        <div className="px-3 py-1.5 bg-[#dbebf9] text-[#005599] border border-b-0 border-blue-200 rounded-t-md cursor-pointer whitespace-nowrap">
          Registers
        </div>
        <div className="px-3 py-1.5 text-gray-600 hover:bg-gray-200 rounded-t-md cursor-pointer whitespace-nowrap">
          Floating Point
        </div>
        <div className="px-3 py-1.5 text-gray-600 hover:bg-gray-200 rounded-t-md cursor-pointer whitespace-nowrap">
          Control and Status
        </div>
      </div>

      {/* Table Container */}
      <div className="flex-1 overflow-auto bg-white border-t border-gray-300">
        <table className="w-full text-left border-collapse text-xs">
          <thead className="bg-[#f1f3f4] sticky top-0 shadow-sm">
            <tr>
              <th className="border-b border-r border-gray-300 px-2 py-1.5 font-semibold text-center w-1/3">Name</th>
              <th className="border-b border-r border-gray-300 px-2 py-1.5 font-semibold text-center w-1/3">Number</th>
              <th className="border-b border-gray-300 px-2 py-1.5 font-semibold text-center w-1/3">Value</th>
            </tr>
          </thead>
          <tbody>
            {registers.map((reg, index) => (
              <tr 
                key={index} 
                className={`border-b border-gray-200 ${index % 2 === 0 ? "bg-[#f8f9fa]" : "bg-white"}`}
              >
                <td className="border-r border-gray-200 px-2 py-1">{reg.name}</td>
                <td className="border-r border-gray-200 px-2 py-1 text-center">{reg.number}</td>
                <td className="px-2 py-1 font-mono">{reg.value}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  )
}
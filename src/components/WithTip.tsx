export default function WithTip({
  children,
  description,
}: {
  children: React.ReactNode;
  description: React.ReactNode;
}) {
  return (
    <div className="flex justify-center">
      <div className="group relative inline-block cursor-pointer">
        {children}

        <div className="absolute bottom-full left-1/2 mb-2 w-max -translate-x-1/2 scale-0 rounded bg-gray-800 px-2 py-1 text-white transition-all group-hover:scale-100">
          {description}
          {/* --- 吹き出しの矢印 --- */}
          <div className="absolute top-full left-1/2 -translate-x-1/2 border-4 border-transparent border-t-gray-800" />
        </div>
      </div>
    </div>
  );
}

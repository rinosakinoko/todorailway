import { AlertCircle } from "lucide-react";

export function AlertIcon() {
  return (
    <span className="relative flex items-center justify-center rounded-full bg-red-500/30 p-1 text-sm font-bold text-red-500">
      <AlertCircle size={25} />
      <span className="absolute top-0 left-0 h-full w-full animate-ping rounded-full bg-red-400/30" />
    </span>
  );
}

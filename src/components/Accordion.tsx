import { PropsWithChildren } from "react";

export function Accordion({
  isOpen,
  children,
}: PropsWithChildren<{ isOpen: boolean }>) {
  return (
    <div
      className={`grid transition-all duration-300 ease-in-out ${
        isOpen ? "grid-rows-[1fr] opacity-100" : "grid-rows-[0fr] opacity-0"
      }`}
    >
      <div className="overflow-hidden">{children}</div>
    </div>
  );
}

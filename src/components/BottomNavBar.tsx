export function BottomNavBar({ children }: React.PropsWithChildren<unknown>) {
  return (
    <nav className="[padding-bottom: env(safe-area-inset-bottom)] fixed bottom-0 z-100 w-full rounded-lg px-5 py-3">
      <div className="flex flex-row items-center justify-around rounded-lg border-2 border-gray-600 backdrop-blur-md">
        {children}
      </div>
    </nav>
  );
}

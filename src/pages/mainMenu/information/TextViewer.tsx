import { t } from "i18next";
import React from "react";

export function TextViewer({
  close,
  children,
}: React.PropsWithChildren<{
  close: () => void;
}>) {
  return (
    <section className="p-4">
      <div className="sticky top-0 left-0 z-100 p-4">
        <button
          onClick={close}
          className="mb-4 w-20 rounded-md bg-sky-600 p-2 text-white transition-transform hover:scale-105 active:scale-95"
        >
          {t("back")}
        </button>
      </div>
      <div className="overflow-y-auto rounded-md p-4 text-white">
        {children}
      </div>
    </section>
  );
}

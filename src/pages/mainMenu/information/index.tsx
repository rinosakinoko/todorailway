import { t } from "i18next";
import { InfoTop } from "./Top";
import { useState } from "react";

export function Information() {
  const [page, setPage] = useState<React.ReactNode | null>(null);
  return (
    <article className="max-h-screen p-5 md:p-20">
      <h2 className="sr-only">{t("mainMenu.information.pageTitle")}</h2>
      {page || <InfoTop setPage={setPage} />}
    </article>
  );
}

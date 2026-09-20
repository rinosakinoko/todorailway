import { t } from "i18next";
import licenseTxt from "../../../assets/licenses/npm-credits.txt?raw";

export function FrontLicense({
  goBackToInfoTop,
}: {
  goBackToInfoTop: () => void;
}) {
  return (
    <section className="p-4">
      <button
        onClick={goBackToInfoTop}
        className="mb-4 w-20 rounded-md bg-sky-500/50 p-2 text-white transition-transform hover:scale-105 active:scale-95"
      >
        {t("back")}
      </button>
      <div className="overflow-y-auto rounded-lg bg-gray-700 p-4 text-white">
        <pre className="whitespace-pre-wrap">{licenseTxt}</pre>
      </div>
    </section>
  );
}

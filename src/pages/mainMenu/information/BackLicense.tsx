import { t } from "i18next";
import licenseHtml from "../../../assets/licenses/CREDITS.html?raw";

export function BackLicense({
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
      <div
        className="overflow-y-auto rounded-lg bg-gray-700 p-4 text-white"
        dangerouslySetInnerHTML={{ __html: licenseHtml }}
      />
    </section>
  );
}

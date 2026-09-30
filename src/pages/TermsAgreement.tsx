import { t } from "i18next";
import { useState } from "react";
import { ModalWindow } from "../components/ModalWindow";
import { PrivacyPolicy, TermsOfService } from "./mainMenu/information/Terms";

// これを書き換えるごとに同意が必要になる
const TERMS_VERSION = "2026-09-20";

function useTermsAgreement() {
  // 現状はLocalStorageに保存しているけど、アーキテクチャ的にはSQLiteなり、AppDataなりに保存するほうがきれいだと思ふ
  const [hasAgreed, setHasAgreed] = useState<boolean>(() => {
    return localStorage.getItem("terms_agreed_version") === TERMS_VERSION;
  });

  const acceptTerms = () => {
    localStorage.setItem("terms_agreed_version", TERMS_VERSION);
    setHasAgreed(true);
  };

  return { hasAgreed, acceptTerms };
}

export function TermsAgreement() {
  const { hasAgreed, acceptTerms } = useTermsAgreement();

  const [termsModalOpen, setTermsModalOpen] = useState(false);
  const [privacyModalOpen, setPrivacyModalOpen] = useState(false);

  if (hasAgreed) return null;

  return (
    <>
      <div className="fixed inset-0 z-5000 flex items-center justify-center bg-black/50 p-4">
        <div className="flex flex-col items-center gap-8 rounded-lg bg-gray-800 p-6 text-white">
          <h2 className="text-lg font-bold">{t("termsAgreement.title")}</h2>
          <div className="flex flex-col items-center justify-start">
            <p>{t("termsAgreement.welcome")}</p>
            <p>{t("termsAgreement.termsExplanation")}</p>
          </div>

          <div className="flex flex-col gap-4 text-center underline">
            <button
              onClick={() => setTermsModalOpen(true)}
              className="transition-transform hover:scale-105 active:scale-95"
            >
              <p>{t("termsAgreement.termsOfService")}</p>
            </button>
            <button
              onClick={() => setPrivacyModalOpen(true)}
              className="transition-transform hover:scale-105 active:scale-95"
            >
              <p>{t("termsAgreement.privacyPolicy")}</p>
            </button>
          </div>

          <div className="flex gap-4">
            <button
              onClick={acceptTerms}
              className="rounded-md bg-sky-500/50 px-4 py-2 text-white transition-transform hover:scale-105 active:scale-95"
            >
              {t("termsAgreement.agreeButton")}
            </button>
          </div>
        </div>
      </div>
      {/* todo: 現状mainManuのコンポーネントをひっぱてきているけど、将来的には独立したコンポーネントに分離する予定 */}
      <ModalWindow
        isOpen={termsModalOpen}
        onRequestClose={() => setTermsModalOpen(false)}
      >
        <TermsOfService close={() => setTermsModalOpen(false)} />
      </ModalWindow>
      <ModalWindow
        isOpen={privacyModalOpen}
        onRequestClose={() => setPrivacyModalOpen(false)}
      >
        <PrivacyPolicy close={() => setPrivacyModalOpen(false)} />
      </ModalWindow>
    </>
  );
}

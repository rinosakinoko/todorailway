import { t } from "i18next";
import { ChevronRight, SquareArrowOutUpRight } from "lucide-react";
import React, { useCallback, useMemo } from "react";

import { version, name } from "../../../../package.json";
import { FrontLicense } from "./Licenses";
import { BackLicense } from "./Licenses";
import { PrivacyPolicy, TermsOfService } from "./Terms";

type InfoList = {
  category: string;
  list: InfoItem[];
}[];
type InfoItem = {
  title: string;
  content?: React.ReactNode;
  page?: React.ReactNode;
};
export function InfoTop({
  setPage,
}: {
  setPage: React.Dispatch<React.SetStateAction<React.ReactNode | null>>;
}) {
  const goBackToInfoTop = useCallback(() => {
    setPage(null);
  }, [setPage]);

  const infoList: InfoList = useMemo(
    () => [
      {
        category: t("mainMenu.information.forUser.categoryName"),
        list: [
          {
            title: t("mainMenu.information.forUser.userSurvey"),
            content: (
              <a
                href="https://docs.google.com/forms/d/e/1FAIpQLSf-y9x8M7fSOktHdiXmW1Io5rRQuYnkP0DqdzHJvbtfiw_0ag/viewform?usp=header"
                target="_blank"
                className="flex flex-row items-center gap-1 text-sky-400 hover:text-sky-300"
                rel="noopener noreferrer" // 学習メモ：タブジャッキング対策
              >
                {t("mainMenu.information.forUser.surveyLink")}
                <SquareArrowOutUpRight size={16} />
              </a>
            ),
          },
        ],
      },
      {
        category: t("mainMenu.information.openSourceLicense.categoryName"),
        list: [
          {
            title: t("mainMenu.information.openSourceLicense.frontEnd"),
            page: <FrontLicense close={goBackToInfoTop} />,
          },
          {
            title: t("mainMenu.information.openSourceLicense.backEnd"),
            page: <BackLicense close={goBackToInfoTop} />,
          },
        ],
      },
      {
        category: t("mainMenu.information.appInfo.categoryName"),
        list: [
          {
            title: t("mainMenu.information.appInfo.appName"),
            content: <span>{name}</span>,
          },
          {
            title: t("mainMenu.information.appInfo.appVersion"),
            content: <span>{version}</span>,
          },
          {
            title: t("mainMenu.information.appInfo.appWebsite"),
            content: <span>{t("preparing")}</span>,
          },
          {
            title: t("mainMenu.information.appInfo.appDeveloperBlog"),
            content: (
              <a
                href="https://rinosakinoko.com/"
                target="_blank"
                className="flex flex-row items-center gap-1 text-sky-400 hover:text-sky-300"
                rel="noopener noreferrer" // 学習メモ：タブジャッキング対策
              >
                {t("mainMenu.information.appInfo.rinoselium")}{" "}
                <SquareArrowOutUpRight size={16} />
              </a>
            ),
          },
          {
            title: t("mainMenu.information.appInfo.termsOfService"),
            page: <TermsOfService close={goBackToInfoTop} />,
          },
          {
            title: t("mainMenu.information.appInfo.privacyPolicy"),
            page: <PrivacyPolicy close={goBackToInfoTop} />,
          },
        ],
      },
    ],
    [goBackToInfoTop],
  );
  return (
    <section>
      <h3 className="sr-only">{t("mainMenu.information.infoTop")}</h3>
      <ul className="flex flex-col gap-12">
        {infoList.map((info) => (
          <li
            key={info.category}
            className="flex flex-col gap-3 rounded-lg p-3"
          >
            <h3 className="border-b-2 border-mist-600 py-2 text-2xl font-bold">
              {info.category}
            </h3>
            <ul className="flex flex-col pl-3">
              {info.list.map((item) => (
                <li
                  className={`border-mist-700 not-last:border-b`}
                  key={item.title}
                >
                  <button
                    className={`${item.page ? "transition-colors hover:bg-mist-800" : ""} flex h-full w-full flex-row items-center justify-between p-3 text-left`}
                    onClick={() => {
                      if (item.page) {
                        setPage(item.page);
                      }
                    }}
                  >
                    {item.title}
                    {item.page && <ChevronRight />}
                    {item.content}
                  </button>
                </li>
              ))}
            </ul>
          </li>
        ))}
      </ul>
    </section>
  );
}

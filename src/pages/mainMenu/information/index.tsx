import { t } from "i18next";
import { ChevronRight } from "lucide-react";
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

export function Information() {
  const [page, setPage] = React.useState<React.ReactNode | null>(null);
  return (
    <article className="max-h-screen p-5 md:p-20">
      <h2 className="sr-only">{t("mainMenu.information.pageTitle")}</h2>
      {page || <InfoTop setPage={setPage} />}
    </article>
  );
}

function InfoTop({
  setPage,
}: {
  setPage: React.Dispatch<React.SetStateAction<React.ReactNode | null>>;
}) {
  const goBackToInfoTop = useCallback(() => {
    setPage(null);
  }, []);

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
                className="text-sky-400 hover:text-sky-300"
                rel="noopener noreferrer" // 学習メモ：タブジャッキング対策
              >
                {t("mainMenu.information.forUser.surveyLink")}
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
                className="text-sky-400 hover:text-sky-300"
                rel="noopener noreferrer" // 学習メモ：タブジャッキング対策
              >
                {t("mainMenu.information.appInfo.appDeveloperBlog")}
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
      <ul className="flex flex-col gap-5">
        {infoList.map((info) => (
          <li
            key={info.category}
            className="flex flex-col gap-3 rounded-lg border-2 border-gray-600 p-3"
          >
            <h3 className="font-bold">{info.category}</h3>
            <ul className="flex flex-col px-3">
              {info.list.map((item) => (
                <li
                  className={`border-gray-700 not-last:border-b-2`}
                  key={item.title}
                >
                  <button
                    className={`${item.page ? "hover:bg-gray-700" : ""} flex h-full w-full flex-row items-center justify-between p-3 text-left`}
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

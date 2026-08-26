import { useEffect, useState } from "react";
import { LocalDateTimeStr, localStringIntoObj } from "../../../../utils/time";
import { t } from "i18next";

export function InlineDateTimeEditor({
  defaultLocalISO,
  onConfirm,
  displaySpanStyles,
  inputBoxStyles,
  isError,
}: {
  defaultLocalISO: LocalDateTimeStr;
  onConfirm: (ISOwithoutTimeZone: LocalDateTimeStr) => void;
  inputBoxStyles?: string;
  displaySpanStyles?: string;
  isError?: boolean;
}) {
  const [isEditing, setIsEditing] = useState(false);
  const [localISO, setLocalISO] = useState(defaultLocalISO);
  useEffect(() => {
    setLocalISO(defaultLocalISO);
  }, [defaultLocalISO]);

  const onChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    setLocalISO(e.currentTarget.value as LocalDateTimeStr);
  };
  const onBlur = (_e: React.FocusEvent<HTMLInputElement>) => {
    if (localISO) {
      onConfirm?.(localISO);
    }
    setIsEditing(false);
  };

  return (
    <>
      {isEditing ? (
        <input
          type="datetime-local"
          defaultValue={localISO}
          onChange={onChange}
          onBlur={onBlur}
          onFocus={(e) => e.currentTarget.showPicker()}
          className={`${inputBoxStyles} ${isError ? "rounded-2xs rounded-md border-2 border-red-600/50 p-1 shadow-md shadow-red-600/30" : ""}`}
          autoFocus
        />
      ) : (
        <span onClick={() => setIsEditing(true)} className={displaySpanStyles}>
          {t("dateTime", localStringIntoObj(localISO))}
        </span>
      )}
    </>
  );
}

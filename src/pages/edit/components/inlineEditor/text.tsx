import { useEffect, useState } from "react";

import { PencilLine } from "lucide-react";

export function InlineTextEditor({
  onConfirm,
  placeholder,
  placeholderStyle,
  className,
  defaultValue,
  isError,
}: {
  onConfirm: (text: string) => void;
  placeholder?: string;
  placeholderStyle?: string;
  className?: string;
  defaultValue?: string;
  isError?: boolean;
}) {
  //  テキストの内容を管理するState
  const [text, setText] = useState(defaultValue ?? "");
  // defaultValueが変化したら、textもその値に更新する
  // useStateだけだと、defaultValueが変化してもtextは更新されないので、useEffectを使って更新する
  useEffect(() => {
    setText(defaultValue ?? "");
  }, [defaultValue]);

  const [prevText, setPrevText] = useState("");
  //  編集モード（true）と通常モード（false）を切り替えるState
  const [isEditing, setIsEditing] = useState(false);

  const startEditing = () => {
    setPrevText(text);
    setIsEditing(true);
  };

  const handleChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    setText(e.currentTarget.value);
  };

  // Enterキーが押された時の処理
  const handleKeyDown = (e: React.KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "Enter" && !e.nativeEvent.isComposing) {
      // フォーカスを外す（これによりonBlurイベントが発火します）
      e.currentTarget.blur();
    }
  };

  // フォーカスが外れた（確定した）時の処理
  const handleBlur = (_e: React.FocusEvent<HTMLInputElement>) => {
    if (text === "") {
      setText(prevText); // 空文字の場合は元の値に戻す
    } else {
      onConfirm?.(text);
    }
    setIsEditing(false); // 通常モードに戻す
  };

  return (
    <>
      {isEditing ? (
        // ─── 編集モード（テキストボックスを表示） ───
        <input
          type="text"
          value={text}
          onFocus={(e) => e.currentTarget.select()}
          onChange={handleChange}
          onKeyDown={handleKeyDown}
          onBlur={handleBlur}
          className={`${className} border-none outline-none focus:bg-white/20`}
          autoFocus // クリックされた瞬間、自動でテキストボックスにフォーカスを当てる
        />
      ) : (
        // ─── 通常モード（通常のテキスト要素を表示） ───
        <span
          onClick={startEditing}
          className={`${className} flex flex-row items-center gap-1.5 ${isError ? "rounded-2xs border-b border-red-500 p-1" : ""}`}
        >
          {text || (
            <span className={`${placeholderStyle ?? "text-gray-600/60"} `}>
              {placeholder}
            </span>
          )}

          <PencilLine className="text-white/50" size={15} />
        </span>
      )}
    </>
  );
}

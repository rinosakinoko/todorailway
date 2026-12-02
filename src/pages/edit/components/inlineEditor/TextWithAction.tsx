import { useState } from "react";

export function TextInputWithAction({
  onConfirm,
  placeholder,
  className,
  defaultValue,
}: {
  onConfirm: (text: string) => void;
  placeholder?: string;
  className?: string;
  defaultValue?: string;
}) {
  //  テキストの内容を管理するState
  const [text, setText] = useState(defaultValue || "");

  const handleConfirm = (value: string) => {
    if (value.trim() !== "") {
      onConfirm?.(text);
    }
    setText(""); // 入力欄を空にする
  };

  // Enterキーが押された時の処理
  const handleKeyDown = (e: React.KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "Enter" && !e.nativeEvent.isComposing) {
      handleConfirm(e.currentTarget.value);
    }
  };

  // フォーカスが外れた（確定した）時の処理
  const handleBlur = (e: React.FocusEvent<HTMLInputElement>) => {
    handleConfirm(e.currentTarget.value);
  };

  return (
    <>
      <input
        type="text"
        value={text}
        onFocus={(e) => e.currentTarget.select()}
        onChange={(e) => setText(e.target.value)}
        onKeyDown={handleKeyDown}
        onBlur={handleBlur}
        className={`${className} w-full border-none outline-none`}
        placeholder={placeholder || ""}
      />
    </>
  );
}

import { useEffect, useState } from "react";

export function InlineTextEditor({
  onConfirm,
  placeholder,
  className,
  value,
  id,
}: {
  onConfirm: (_text: string) => void;
  placeholder?: string;
  className?: string;
  value?: string;
  id?: string;
}) {
  //  テキストの内容を管理するState
  const [text, setText] = useState(value ?? "");
  // defaultValueが変化したら、textもその値に更新する
  // useStateだけだと、defaultValueが変化してもtextは更新されないので、useEffectを使って更新する
  useEffect(() => {
    setText(value ?? "");
  }, [value]);

  const [prevText, setPrevText] = useState("");

  const handleChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    setText(e.currentTarget.value);
  };

  const handleConfirm = () => {
    if (text === "") {
      setText(prevText); // 空文字の場合は元の値に戻す
    } else {
      setPrevText(text);
      onConfirm(text);
    }
  };

  // Enterキーが押された時の処理
  const handleKeyDown = (e: React.KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "Enter" && !e.nativeEvent.isComposing) {
      e.currentTarget.blur();
    }
  };

  // フォーカスが外れた（確定した）時の処理
  const handleBlur = (_e: React.FocusEvent<HTMLInputElement>) => {
    handleConfirm();
  };

  return (
    <input
      type="text"
      value={text}
      onChange={handleChange}
      onKeyDown={handleKeyDown}
      onBlur={handleBlur}
      id={id}
      className={`${className}`}
      placeholder={placeholder}
    />
  );
}

export type ButtonColor = "white" | "red" | "sky" | "yellow";

function deriveConfirmButtonStyle(color: ButtonColor) {
  let style = "";
  switch (color) {
    case "red":
      style = " border-red-700 bg-red-700/50";
      return style;
    case "sky":
      style = " border-sky-600 bg-sky-600/50";
      return style;
    case "yellow":
      style = " border-yellow-500 bg-yellow-500/50";
      return style;
    case "white":
      style = " border-gray-400";
      return style;
    default:
      return style;
  }
}

const buttonBaseStyle =
  "w-1/2 rounded-lg p-2 font-bold text-gray-300 shadow-md transition-transform ";

export function FrameButton({
  onClick,
  children,
  color,
  omitFrame,
}: React.PropsWithChildren<{
  onClick: () => void;
  color: ButtonColor;
  omitFrame?: boolean;
}>) {
  const colorStyle = deriveConfirmButtonStyle(color);
  return (
    <button
      className={`${buttonBaseStyle} ${colorStyle} ${omitFrame ? "" : "border-2"} hover:scale-105 active:scale-90`}
      onClick={onClick}
    >
      {children}
    </button>
  );
}

export function FrameConfirmButton({
  onClick,
  children,
  color,
  omitFrame,
}: React.PropsWithChildren<{
  onClick: () => void;
  color: ButtonColor;
  omitFrame?: boolean;
}>) {
  const colorStyle = deriveConfirmButtonStyle(color);
  return (
    <button
      className={`${buttonBaseStyle} ${colorStyle} ${omitFrame ? "" : "border-2"} hover:translate-y-1 hover:rotate-2 active:scale-90`}
      onClick={onClick}
    >
      {children}
    </button>
  );
}

export function frameButtonStyle(color: ButtonColor, omitFrame?: boolean) {
  const colorStyle = deriveConfirmButtonStyle(color);
  return `${buttonBaseStyle} ${colorStyle} ${omitFrame ? "" : "border-2"} hover:scale-105 active:scale-90`;
}

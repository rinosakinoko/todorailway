export default function GlassCard({
  children,
  radius,
  className,
  isTopEdge = false,
  hasShadow = true,
}: {
  children: React.ReactNode;
  className?: string;
  radius?: number | string;
  isTopEdge?: boolean;
  hasShadow?: boolean;
}) {
  // 数値が渡された場合は自動で 'px' を付与する処理
  const radiusValue = typeof radius === "number" ? `${radius}px` : radius;

  // インラインスタイルでCSS変数を定義
  const inlineStyle = radiusValue ? { "--glass-radius": radiusValue } : {};

  // クラス名の動的組み立て
  const classNames = [
    "glass",
    isTopEdge ? "glass-top-edge" : "",
    !hasShadow ? "glass-non-shadow" : "",
    className || "",
  ]
    .filter(Boolean)
    .join(" ");

  return (
    <div className={classNames} style={inlineStyle as React.CSSProperties}>
      {children}
    </div>
  );
}

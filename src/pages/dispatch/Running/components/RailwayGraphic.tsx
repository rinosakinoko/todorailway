export function RailwayGraphic({
  shouldStopAnimation,
}: {
  shouldStopAnimation?: boolean;
}) {
  return (
    <div className="railway-graphic-container">
      <div className="railway-stage">
        {[...Array(3)].map((_, i) => (
          <div
            key={i}
            className={`railway ${shouldStopAnimation ? "" : "with-railway-animation"}`}
          />
        ))}
      </div>
    </div>
  );
}

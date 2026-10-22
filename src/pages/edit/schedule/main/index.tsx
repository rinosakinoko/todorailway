import React from "react";
import { DrawerControls } from "../../../../components/PageWithDrawer";
import { TrainPathOrSpaceTimeList } from "./TrainPathOrSpaceTime";

const ScheduleMainSection = React.memo(function ScheduleMainSection({
  drawerControls,
}: {
  drawerControls: DrawerControls;
}) {
  return (
    <section className="flex w-full max-w-300 flex-col items-start justify-center gap-4 md:flex-row">
      <TrainPathOrSpaceTimeList drawerControls={drawerControls} />
    </section>
  );
});

export default ScheduleMainSection;

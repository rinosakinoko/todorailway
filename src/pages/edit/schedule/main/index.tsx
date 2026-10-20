import React from "react";
import { DrawerControls } from "../../../../components/PageWithDrawer";
import { SortableList } from "../../components";
import { TrainPathOrSpaceTimeList } from "./trainPathOrSpaceTime";

const ScheduleMainSection = React.memo(
  ({ drawerControls }: { drawerControls: DrawerControls }) => {
    return (
      <section className="flex w-full max-w-300 flex-col items-start justify-center gap-4 md:flex-row">
        <TrainPathOrSpaceTimeList />
      </section>
    );
  },
);

export default ScheduleMainSection;

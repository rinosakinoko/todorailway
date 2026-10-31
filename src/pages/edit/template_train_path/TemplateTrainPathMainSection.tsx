import React from "react";
import { DrawerControls } from "../../../components/PageWithDrawer";
import { TemplateTrainPath } from "./TemplateTrainPath";

export const TemplateTrainPathMainSection = React.memo(
  function TemplateTrainPathMainSection({
    drawerControls,
  }: {
    drawerControls: DrawerControls;
  }) {
    return (
      <section className="w-full">
        <TemplateTrainPath drawerControls={drawerControls} />
      </section>
    );
  },
);

import { apiClient } from "./client";
import { RawSchedule } from "../../bindings/raw";

export const Dispatcher = {
  fetchScheduleForToday: (now: string) => {
    return apiClient.execute<RawSchedule>("fetch_schedule_for_today", { now });
  },
};

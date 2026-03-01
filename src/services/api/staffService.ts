// import { apiClient } from "./client";
// import { RawSchedule } from "../../bindings/raw";
// import { errorToResult, Result } from "../../errors";

// export const Dispatcher = {
//   fetchScheduleForToday: async (now: string): Promise<Result<RawSchedule>> => {
//     try {
//       const data = await apiClient.execute<RawSchedule>(
//         "fetch_schedule_for_today",
//         {
//           now,
//         },
//       );
//       return { status: "success", data };
//     } catch (e) {
//       return errorToResult(e);
//     }
//   },
// };

import { apiClient } from "./client";

export interface Staff {
  id: string;
  name: string;
  // ...その他の型定義
}

export const staffService = {
  // 全スタフを取得する
  getAllStaffs: () => apiClient.execute<Staff[]>("get_all_staffs"),

  // 新しいスタフを保存する
  saveStaff: (staff: Staff) => apiClient.execute<void>("save_staff", { staff }),
};

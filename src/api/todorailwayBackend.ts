import { invoke } from "@tauri-apps/api/core";
import { RawSchedule, RawTimelineElement, RawTrainPath } from "../bindings/raw";

// シングルトンパターンを採用しています。
export class TodorailwayHandler {
  private static instance: TodorailwayHandler;
  private _backend: TodorailwayBackend = new TauriBackend();

  private constructor() {
    this._backend = new TauriBackend();
    // web版の実装ができたら、環境に応じて切り替える
    // const isTauri = !!(window as any).__TAURI_INTERNALS__;
    // this.backend = isTauri ? new TauriBackend() : new WebBackend();
  }

  public static getInstance(): TodorailwayHandler {
    if (!TodorailwayHandler.instance) {
      TodorailwayHandler.instance = new TodorailwayHandler();
    }
    return TodorailwayHandler.instance;
  }
  public get backend() {
    return this._backend;
  }
}

// バックエンドのこのAPI使いたい！ってのをリストアップする
interface TodorailwayBackend {
  initScheduleForNow: () => Promise<void>;
  killDispatcher: () => Promise<void>;
  activateFirstPath: () => Promise<void>;
  startFirstElement: () => Promise<void>;
  finishCurrentElement: () => Promise<void>;
  proceedToNextElement: () => Promise<void>;
  finishCurrentPath: () => Promise<void>;
  proceedToNextPath: () => Promise<void>;
  getActiveSchedule: () => Promise<RawSchedule | null>;
  getActivePath: () => Promise<RawTrainPath | null>;
  getActiveElement: () => Promise<RawTimelineElement | null>;
}

// TODO: エラーハンドリングをちゃんとする。トースト通知とか検討して。
class TauriBackend implements TodorailwayBackend {
  async initScheduleForNow(): Promise<void> {
    try {
      await invoke<void>("init_schedule_for_now", {
        now: new Date().toISOString(),
      });
      console.log("Schedule initialized for now");
    } catch (e) {
      console.error("Failed to initialize schedule for now", e);
    }
  }

  async killDispatcher(): Promise<void> {
    try {
      await invoke<void>("kill_dispatcher");
      console.log("Dispatcher killed successfully");
    } catch (e) {
      console.error("Failed to kill dispatcher", e);
    }
  }
  async activateFirstPath(): Promise<void> {
    try {
      await invoke<void>("activate_first_path");
    } catch (e) {
      console.error("Failed to activate first path", e);
    }
  }

  async startFirstElement(): Promise<void> {
    try {
      await invoke<void>("start_first_element");
    } catch (e) {
      console.error("Failed to start first element", e);
    }
  }
  async finishCurrentElement(): Promise<void> {
    try {
      await invoke<void>("finish_current_element");
    } catch (e) {
      console.error("Failed to finish current element", e);
    }
  }
  async proceedToNextElement(): Promise<void> {
    try {
      await invoke<void>("proceed_to_next_element");
    } catch (e) {
      console.error("Failed to proceed to next element", e);
    }
  }
  async finishCurrentPath(): Promise<void> {
    try {
      await invoke<void>("finish_current_path");
    } catch (e) {
      console.error("Failed to finish current path", e);
    }
  }

  async proceedToNextPath(): Promise<void> {
    try {
      await invoke<void>("proceed_to_next_path");
    } catch (e) {
      console.error("Failed to proceed to next path", e);
    }
  }

  async getActiveSchedule(): Promise<RawSchedule | null> {
    try {
      return await invoke<RawSchedule>("get_schedule");
    } catch (e) {
      console.warn("Failed to get active schedule", e);
      return null;
    }
  }
  async getActivePath(): Promise<RawTrainPath | null> {
    try {
      return await invoke<RawTrainPath>("get_active_path");
    } catch (e) {
      console.warn("Failed to get active path", e);
      return null;
    }
  }
  async getActiveElement(): Promise<RawTimelineElement | null> {
    try {
      return await invoke<RawTimelineElement>("get_active_element");
    } catch (e) {
      console.warn("Failed to get active element", e);
      return null;
    }
  }
}

// class WebBackend implements TodorailwayBackend {}

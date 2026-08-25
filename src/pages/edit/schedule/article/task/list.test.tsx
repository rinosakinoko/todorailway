import { describe, it, expect, vi, beforeEach } from "vitest";
// @ts-ignore
globalThis.expect = expect;

import { render, screen, fireEvent } from "@testing-library/react";

import "@testing-library/jest-dom/vitest";
import "@testing-library/jest-dom";

import { useScheduleEditInfo } from "../../infoStore";
import TasksList from "./list";

// 1. 依存コンポーネントのシンプルなモック化
// 内部のロジック（isVisibleの条件分岐やコールバック）の通過を確認するため、中身を最低限レンダリングさせます
vi.mock("../../../components", () => ({
  SortableList: ({ children, sortFn }: any) => (
    <div
      data-testid="sortable-list"
      onClick={() => sortFn({ from: 0, to: 1 }, {})}
    >
      {children}
    </div>
  ),
}));

vi.mock("../../../components/sortable", () => ({
  DummyDragHandle: () => <div data-testid="dummy-handle" />,
  useLocalizedSort: (taskList: any[]) => ({
    sortController: {},
    draggingItemSortId: "sort-task-1",
    sortableLocalItems: taskList.map((item, index) => ({
      sortId: `sort-${item.id}`,
      originalIndex: index,
    })),
  }),
  SortableItem: ({ id, hidden, children }: any) => (
    <div data-testid={`sortable-item-${id}`} data-hidden={hidden}>
      {children("drag-handle-mock")}
    </div>
  ),
}));

vi.mock("../../../../../components/GlassCard", () => ({
  default: ({ children }: any) => <div>{children}</div>,
}));

// 子コンポーネント（Task）が正しくオリジナルのインデックスを受け取れているかをテストするためにモック化
vi.mock("./item", () => ({
  default: ({ itemIndex, belongsToElementId }: any) => (
    <div
      data-testid={`task-item-${itemIndex}`}
      data-belongs={belongsToElementId}
    >
      Task {itemIndex}
    </div>
  ),
}));

vi.mock("../../../components/inlineEditor", () => ({
  TextInputWithAction: ({ onConfirm }: any) => (
    <button
      data-testid="add-task-btn"
      onClick={() => onConfirm("New Task Title")}
    >
      Add
    </button>
  ),
}));

vi.mock("i18next", () => ({
  t: (key: string) => key,
}));

// 2. Zustandストアのモック化
vi.mock("../../infoStore", () => ({
  useScheduleEditInfo: vi.fn(),
}));

describe("TasksList Component - 現状挙動の保護テスト", () => {
  const mockMutate = vi.fn();

  // モックデータ定義（0番目と2番目が element-a に所属、1番目は所属なし、インデックス0の境界値チェックを含む）
  const mockTasks = [
    { id: "task-0", elementId: "element-a" },
    { id: "task-1", elementId: "element-b" },
    { id: "task-2", elementId: "element-a" },
  ];

  beforeEach(() => {
    vi.clearAllMocks();

    // ZustandのuseScheduleEditInfoの戻り値をシミュレート
    (useScheduleEditInfo as any).mockImplementation((selector: any) => {
      const dummyState = {
        view: { tasks: mockTasks },
      };

      // 第2引数（_, m => m）でミューテーション関数を要求された場合の処理
      if (typeof selector !== "function") {
        return mockMutate;
      }

      return selector(dummyState);
    });
  });

  it("【全件表示】belongsOnlyが未指定またはfalseの場合、すべてのタスクが表示されること", () => {
    render(<TasksList />);

    // すべてのSortableItemが非表示（hidden=true）になっていないことを確認
    expect(
      screen
        .getByTestId("sortable-item-sort-task-0")
        .getAttribute("data-hidden"),
    ).toBe("false");
    expect(
      screen
        .getByTestId("sortable-item-sort-task-1")
        .getAttribute("data-hidden"),
    ).toBe("false");
    expect(
      screen
        .getByTestId("sortable-item-sort-task-2")
        .getAttribute("data-hidden"),
    ).toBe("false");

    // コンポーネント内のTaskがレンダリングされていることを確認
    expect(screen.getByTestId("task-item-0")).toBeInTheDocument();
    expect(screen.getByTestId("task-item-1")).toBeInTheDocument();
    expect(screen.getByTestId("task-item-2")).toBeInTheDocument();
  });

  it("【フィルタリング】belongsOnly=trueの場合、belongsToElementIdに一致するタスク（インデックス0と2）のみが表示され、1は非表示になること", () => {
    render(<TasksList belongsToElementId="element-a" belongsOnly={true} />);

    // インデックス0（element-a）: 表示
    expect(
      screen
        .getByTestId("sortable-item-sort-task-0")
        .getAttribute("data-hidden"),
    ).toBe("false");
    expect(screen.getByTestId("task-item-0")).toBeInTheDocument();

    // インデックス1（element-b）: 非表示（hidden=true かつ 空のフラグメント <></> が返る）
    expect(
      screen
        .getByTestId("sortable-item-sort-task-1")
        .getAttribute("data-hidden"),
    ).toBe("true");
    expect(screen.queryByTestId("task-item-1")).not.toBeInTheDocument();

    // インデックス2（element-a）: 表示（0始まりのバグを回避できているかの検証）
    expect(
      screen
        .getByTestId("sortable-item-sort-task-2")
        .getAttribute("data-hidden"),
    ).toBe("false");
    expect(screen.getByTestId("task-item-2")).toBeInTheDocument();
  });

  it("【タスク追加】新規追加時にmutateScheduleが正しい順番・引数で3回呼び出されること（belongsToElementIdあり）", async () => {
    render(<TasksList belongsToElementId="element-a" />);

    const addBtn = screen.getByTestId("add-task-btn");
    fireEvent.click(addBtn);

    // 現状の仕様である「3回連続のミューテーション発火」を検証
    expect(mockMutate).toHaveBeenCalled();
    expect(mockMutate).toHaveBeenCalledTimes(3);

    expect(mockMutate).toHaveBeenNthCalledWith(1, {
      kind: "insertTask",
      index: 0,
    });
    expect(mockMutate).toHaveBeenNthCalledWith(2, {
      kind: "editTask",
      index: 0,
      command: { kind: "setTitle", title: "New Task Title" },
    });
    expect(mockMutate).toHaveBeenNthCalledWith(3, {
      kind: "editTask",
      index: 0,
      command: { kind: "setElement", element_id: "element-a" },
    });
  });

  it("【タスク追加】belongsToElementIdが無い場合、setElementのミューテーションがスキップされ2回だけ呼び出されること", () => {
    render(<TasksList />);

    const addBtn = screen.getByTestId("add-task-btn");
    fireEvent.click(addBtn);

    expect(mockMutate).toHaveBeenCalledTimes(2);
    expect(mockMutate).toHaveBeenNthCalledWith(1, {
      kind: "insertTask",
      index: 0,
    });
    expect(mockMutate).toHaveBeenNthCalledWith(2, {
      kind: "editTask",
      index: 0,
      command: { kind: "setTitle", title: "New Task Title" },
    });
  });

  it("【ソート】リストが並び替えられたときに、sortFn経由でmutateScheduleが呼び出されること", () => {
    render(<TasksList />);

    // モック化したSortableListのクリックイベントを発火させてsortFnを走らせる
    const list = screen.getByTestId("sortable-list");
    fireEvent.click(list);

    expect(mockMutate).toHaveBeenCalledWith(
      {
        kind: "reorderTask",
        from_index: 0,
        to_index: 1,
      },
      {},
    );
  });
});

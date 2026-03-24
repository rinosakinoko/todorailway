Read [](file:///c%3A/Users/rinos/RinosWinProjects/todorailway/src/displays/RunDisplay.tsx)

改善案を提示します。

## 📋 **改善案**

### **その1：バックエンド側の修正**

todorailwayBackend.ts の `listen_pending_task_completed` メソッドで、即座に`unlisten()`を呼ばないようにします：

```typescript
type TodorailwayBackend = {
  action_from_form: (form: ActionForm) => Promise<ActionExecutionStatus>;
  get_operation_info: () => Promise<OperationInfo>;
  listen_pending_task_completed: (
    onCompleted: (info: OperationInfo) => void,
  ) => Promise<() => void>; // unlisten関数を返すように変更
};

class TauriBackend implements TodorailwayBackend {
  // ... 他のメソッド ...

  async listen_pending_task_completed(
    onCompleted: (info: OperationInfo) => void,
  ): Promise<() => void> {
    const unlisten = await listen<ActionExecutionStatus>(
      "pending_task_completed",
      (event) => {
        const result = event.payload;
        if (result.status === "ready") {
          console.log(result);
          onCompleted(result.operation_info);
        } else {
          console.log(result);
        }
      },
    );
    return unlisten; // unlisten関数を返す。即座に呼ばない
  }
}
```

### **その2：フロント側の修正**

RunDisplay.tsx で、リスナーのライフサイクルを適切に管理します：

```typescript
import React, { useEffect, useRef } from "react";
import {
  useMutation,
  UseMutationResult,
  useQuery,
  useQueryClient,
} from "@tanstack/react-query";
import { TodorailwayHandler } from "../api/todorailwayBackend";
import {
  ActionCommandSpec,
  ActionExecutionStatus,
  ActionKind,
} from "../bindings/contracts";

// ... 既存のコード ...

export function RunDisplay() {
  const { isPending, isError, data, error } = useQuery({
    queryKey: ["operationInfo"],
    queryFn: fetchOperationInfo,
  });

  const queryClient = useQueryClient();
  const unlistenRef = useRef<(() => void) | null>(null); // リスナーの参照をキープ

  // コンポーネント卸載時にリスナーをクリーンアップ
  useEffect(() => {
    return () => {
      if (unlistenRef.current) {
        unlistenRef.current();
        unlistenRef.current = null;
      }
    };
  }, []);

  const actionMutation = useMutation({
    mutationFn: handleAction,
    onSuccess: async (actionExecutionStatus) => {
      // 前のリスナーがあれば削除
      if (unlistenRef.current) {
        unlistenRef.current();
        unlistenRef.current = null;
      }

      if (actionExecutionStatus.status === "ready") {
        queryClient.setQueryData(
          ["operationInfo"],
          actionExecutionStatus.operation_info,
        );
        return;
      } else if (actionExecutionStatus.status === "pending") {
        const unlisten =
          await TodorailwayHandler.getInstance().backend.listen_pending_task_completed(
            (info) => {
              queryClient.setQueryData(["operationInfo"], info);
              // イベント受信後、リスナーをクリーンアップ
              if (unlistenRef.current) {
                unlistenRef.current();
                unlistenRef.current = null;
              }
            },
          );
        unlistenRef.current = unlisten; // リスナーを保存
        return;
      }
    },
    onError: (error) => {
      queryClient.invalidateQueries({ queryKey: ["operationInfo"] });
      console.error("Error executing action:", error);
    },
  });

  return (
    <div>
      <h1>Run Display</h1>
      {isPending && <p>Loading...</p>}
      {isError && <p>Error: {error.message}</p>}
      {data && availableActionsToButtons(actionMutation, data.availableActions)}
      {data && <p>{JSON.stringify(data)}</p>}
    </div>
  );
}
```

---

## 🎯 **改善のポイント**

1. **`unlisten()`の即座呼び出しを解除** → リスナーが実際に動作するようになります
2. **`unlisten`関数を返す** → 呼び出し側でリスナーを管理できます
3. **`useRef`でリスナーを追跡** → 前のリスナーを適切にクリーンアップしてから新しいものを設定
4. **イベント受信後に自動削除** → 不要なリスナーの蓄積を防ぎます
5. **アンマウント時に自動クリーンアップ** → メモリリークを防止

これにより、`initFromNow` が `pending` ステータスを返しても、画面が正常に再描画されるようになります。

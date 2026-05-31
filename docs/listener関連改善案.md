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

方針の妥当性を正確に判断するため、まず現在のイベント待機実装とUI更新フローを確認し、どこで責務を持たせるべきかを整理します。

Read [](file:///c%3A/Users/rinos/RinosWinProjects/todorailway/src/api/todorailwayBackend.ts)

Read [](file:///c%3A/Users/rinos/RinosWinProjects/todorailway/src/displays/RunDisplay.tsx)

現状コードを確認したうえで結論としては、方針自体は有効ですが、責務の置き場所を少し変えると安定します。次で「どこまでをどの層で待つべきか」を具体的に整理します。結論から言うと、その方針は賛成です。  
ただし「listen_pending_task_completed の中で完結させる」より、「バックエンドAPI層で アクション実行から ready 到達まで を1つのPromiseとして完結させる」設計の方が安全です。

現状を見ると、RunDisplay.tsx では pending を受けた時点で onSuccess を抜けるため、UI側の処理フローはそこで一度終わります。つまり「処理はまだ終わっていないのに、mutationとしては完了扱い」になりやすいです。  
また todorailwayBackend.ts では型定義が void なのに実装は unlisten を返していて、契約も曖昧です。

是非を整理すると次の通りです。

1. 方針の良い点
1. 非同期の実処理完了までを一連のトランザクションとして扱える
1. UIの loading 状態を「本当に完了するまで」維持できる
1. 呼び出し側の分岐が減り、画面コードが単純になる

1. 注意点
1. listen 系関数に「実行開始」まで混ぜると責務が不明瞭になりやすい
1. リスナー解除漏れで多重登録や重複更新が起きる
1. タイムアウトやエラー時の終了条件を決めないと loading が無限化する
1. 複数アクション並行時に、どのイベントがどのリクエストの完了か識別できないと誤更新する

1. 推奨アーキテクチャ
1. listen_pending_task_completed は「購読専用」に保つ
1. 代わりに API層に「executeActionUntilReady」のような統合メソッドを追加する
1. そのメソッド内で
1. action_from_form 実行
1. ready なら即 return
1. pending ならイベントを await して ready 受信後 return
1. finally で必ず unlisten
1. timeout で reject
1. UIはこの統合メソッドを mutationFn に置くだけにする
1. loading表示は mutation.isPending をそのまま使う

この形だと、あなたの狙いである「通知待ち中はUIをloadingにする」が最も自然に実現できます。  
要するに、方針は良いが、実装場所は listen 関数単体ではなく、API層の統合メソッドに寄せるのが最適です。
